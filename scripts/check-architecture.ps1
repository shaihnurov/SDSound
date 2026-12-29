#Requires -Version 7.0

<#
.SYNOPSIS
Checks declared and resolved direct Cargo dependencies against ADR 0002.
.DESCRIPTION
Reads one locked dependency graph for all features and targets. Every direct
local dependency of a workspace member must be a registered layer, including
packages selected through Cargo patches. Cargo may download dependencies.
Returns 0 on success and 1 on invalid metadata, a rule violation or a failed check.
.PARAMETER SelfTest
Run the same validator on synthetic metadata without invoking Cargo.
.EXAMPLE
pwsh -NoProfile -File ./scripts/check-architecture.ps1
.EXAMPLE
pwsh -NoProfile -File ./scripts/check-architecture.ps1 -SelfTest
#>
[CmdletBinding()]
param([switch] $SelfTest)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$workspaceRoot = [IO.Path]::GetDirectoryName($PSScriptRoot)
$pathComparer = if ($IsWindows) { [StringComparer]::OrdinalIgnoreCase } else { [StringComparer]::Ordinal }

# Package identities are case-sensitive even on Windows. Only Domain is required today.
$rules = [hashtable]::new(@{
    'sdsound-domain' = @{
        Manifest = 'crates/domain/Cargo.toml'
        Allowed = @()
    }
    'sdsound-application' = @{
        Manifest = 'crates/application/Cargo.toml'
        Allowed = @('sdsound-domain')
    }
    'sdsound-infrastructure' = @{
        Manifest = 'crates/infrastructure/Cargo.toml'
        Allowed = @('sdsound-application', 'sdsound-domain')
    }
    'sdsound-presentation' = @{
        Manifest = 'crates/presentation/Cargo.toml'
        Allowed = @('sdsound-application')
    }
    'sdsound-desktop' = @{
        Manifest = 'apps/desktop/Cargo.toml'
        Allowed = @('sdsound-application', 'sdsound-infrastructure', 'sdsound-presentation')
    }
}, [StringComparer]::Ordinal)

function Get-CargoMetadata {
    Push-Location -LiteralPath $workspaceRoot
    try {
        # Older PowerShell 7 versions treat redirected stderr as errors, even on success.
        $ErrorActionPreference = 'Continue'
        $PSNativeCommandUseErrorActionPreference = $false
        $result = cargo +1.101.0 metadata --format-version 1 --all-features --locked 2>&1
        $ErrorActionPreference = 'Stop'
        if ($LASTEXITCODE -ne 0) {
            # Cargo diagnostics can contain private registry or Git URLs.
            $reason = 'Check dependency resolution and the lockfile with --locked.'
            if ("$result" -match 'cannot (create|update) the lock file') {
                $reason = "Cargo cannot $($Matches[1]) the lock file with --locked."
            }
            throw "cargo metadata failed with exit code $LASTEXITCODE. $reason"
        }
        if ($result -is [array]) {
            return $result.Where({ $_ -is [string] }) -join [Environment]::NewLine
        }
        return $result
    }
    finally {
        Pop-Location
    }
}

function Test-MetadataString($Value) {
    return $Value -is [string] -and -not [string]::IsNullOrWhiteSpace($Value)
}

function Get-NormalizedPath($Path, $Context) {
    if (-not (Test-MetadataString $Path) -or -not [IO.Path]::IsPathFullyQualified($Path)) {
        throw "$Context requires an absolute path. Got '$Path'."
    }
    try {
        return [IO.Path]::GetFullPath($Path)
    }
    catch {
        throw "$Context has an invalid path '$Path'."
    }
}

function Test-ExternalSource($Value) {
    return $Value -is [string] -and $Value -cmatch '^(registry|sparse|git)\+\S+\z'
}

function Test-DependencyKind($Entry) {
    return $Entry -is [hashtable] -and $Entry.ContainsKey('kind') -and $Entry.ContainsKey('target') -and
        ($null -eq $Entry.kind -or ($Entry.kind -is [string] -and $Entry.kind -cin 'dev', 'build')) -and
        ($null -eq $Entry.target -or (Test-MetadataString $Entry.target))
}

function Assert-DependencyDirection($Source, $Name, $Edge) {
    if ($Name -cnotin $rules[$Source].Allowed) {
        throw "$Edge is forbidden by ADR 0002. Check the allowed direct dependencies for $Source."
    }
}

function Assert-Dependency($Source, $Dependency, $MemberDirectories) {
    if ($Dependency -isnot [hashtable] -or -not (Test-MetadataString $Dependency['name'])) {
        throw "$Source has a dependency without a valid package name."
    }

    # Cargo reports the package in name and the local alias in rename.
    $name = $Dependency.name
    $kind = $Dependency['kind'] ?? 'normal'
    $target = $Dependency['target'] ?? 'all targets'
    $edge = "$Source -> $name ($kind, $target)"
    foreach ($field in 'kind', 'target', 'rename', 'optional', 'source') {
        if (-not $Dependency.ContainsKey($field)) {
            throw "$edge is missing dependency field '$field'."
        }
    }
    if (-not (Test-DependencyKind $Dependency) -or
        ($null -ne $Dependency.rename -and -not (Test-MetadataString $Dependency.rename)) -or
        $Dependency.optional -isnot [bool]) {
        throw "$edge has malformed dependency metadata."
    }
    if ($Dependency.rename) {
        $edge += " renamed to '$($Dependency.rename)'"
    }

    if ($null -ne $Dependency.source) {
        if ($null -ne $Dependency['path'] -or -not (Test-ExternalSource $Dependency.source)) {
            throw "$edge has an invalid external source or a conflicting local path."
        }
        # A patch can select a local member. Check reserved names against the resolved edges.
        return
    }

    $path = Get-NormalizedPath $Dependency['path'] "$edge local dependency"
    if (-not $MemberDirectories.ContainsKey($name)) {
        throw "$edge at '$path' must target a registered SDSound workspace member."
    }
    $expected = $MemberDirectories[$name]
    if (-not $pathComparer.Equals([IO.Path]::TrimEndingDirectorySeparator($path), $expected)) {
        throw "$edge has path '$path'. Expected the registered directory '$expected'."
    }
    Assert-DependencyDirection $Source $name $edge
}

function Assert-PatchedDependencies($Member, $Deps, $Packages) {
    foreach ($dependency in $Member.dependencies) {
        $name = $dependency.name
        if ($null -eq $dependency.source -or -not $rules.ContainsKey($name)) {
            continue
        }

        $kind = $dependency.kind ?? 'normal'
        $condition = $dependency.target ?? 'all targets'
        $edge = "$($Member.name) -> $name ($kind, $condition)"
        if ($dependency.rename) {
            $edge += " renamed to '$($dependency.rename)'"
        }
        $found = $false
        foreach ($dep in $Deps) {
            # Every reserved target ID here already passed membership and direction checks.
            $package = $Packages[$dep.pkg]
            if ($package.name -cne $name) {
                continue
            }
            $library = $name
            foreach ($target in $package['targets']) {
                if ($target.kind[0] -cin 'lib', 'rlib', 'dylib', 'cdylib', 'staticlib', 'proc-macro') {
                    $library = $target.name
                    break
                }
            }
            $alias = ($dependency.rename ?? $library).Replace('-', '_')
            $kinds = ($dep['dep_kinds'] ?? @()).Where({
                $_.kind -ceq $dependency.kind -and $_.target -ceq $dependency.target
            })
            if ($alias -cne $dep['name'] -or $kinds.Count -eq 0) {
                continue
            }

            # A single kind/target entry must not also cover a different declaration.
            $declarations = $Member.dependencies.Where({
                $_.name -ceq $name -and $_.kind -ceq $dependency.kind -and $_.target -ceq $dependency.target -and
                ($_.rename ?? $library).Replace('-', '_') -ceq $alias
            })
            if ($found -or $kinds.Count -ne 1 -or $declarations.Count -ne 1) {
                throw "$edge has an ambiguous match in the resolved dependencies."
            }
            $found = $true
        }
        if (-not $found) {
            throw "$edge has no matching resolved dependency on the local workspace member."
        }
    }
}

function Assert-ResolvedDependencies($Resolve, $Packages, $Members) {
    if ($Resolve -isnot [hashtable] -or $Resolve['nodes'] -isnot [array]) {
        throw 'Expected a Cargo resolve object with a nodes array.'
    }
    # A virtual workspace has a null resolve.root. The member IDs identify every origin.
    if ($null -ne $Resolve['root'] -and
        (-not (Test-MetadataString $Resolve.root) -or -not $Members.Contains($Resolve.root))) {
        throw 'Expected resolve.root to be null or a workspace member ID.'
    }
    $nodes = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($node in $Resolve.nodes) {
        if ($node -isnot [hashtable] -or -not (Test-MetadataString $node['id']) -or
            -not $Packages.ContainsKey($node.id)) {
            throw 'Invalid or unknown package ID in resolve.nodes.'
        }
        if ($nodes.ContainsKey($node.id)) {
            throw "Duplicate resolution node for '$($Packages[$node.id].name)'."
        }
        $nodes.Add($node.id, $node)
    }

    foreach ($id in $Members) {
        $source = $Packages[$id].name
        $node = $nodes[$id]
        if ($null -eq $node -or $node['deps'] -isnot [array]) {
            throw "Missing resolution node or deps array for '$source'."
        }
        $targets = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($dep in $node.deps) {
            # deps.name may be an alias or library target. Only pkg identifies the package.
            if ($dep -isnot [hashtable] -or -not (Test-MetadataString $dep['pkg']) -or
                -not $Packages.ContainsKey($dep.pkg)) {
                throw "$source has a missing or unknown deps[].pkg ID."
            }
            [void]$targets.Add($dep.pkg)
            $package = $Packages[$dep.pkg]
            $name = $package.name
            $edge = "$source -> $name"
            if (-not $nodes.ContainsKey($dep.pkg)) {
                throw "$edge has no resolution node for the target."
            }
            if ($dep.ContainsKey('dep_kinds') -and $dep.dep_kinds -isnot [array]) {
                throw "$edge has malformed dep_kinds."
            }
            if ($dep['dep_kinds'] -is [array] -and $dep.dep_kinds.Count) {
                $kinds = foreach ($entry in $dep.dep_kinds) {
                    if (-not (Test-DependencyKind $entry)) {
                        throw "$edge has malformed dep_kinds."
                    }
                    '{0}, {1}' -f ($entry.kind ?? 'normal'), ($entry.target ?? 'all targets')
                }
                $edge += " ($($kinds -join ' / '))"
            }
            $manifest = Get-NormalizedPath $package['manifest_path'] "$edge resolved manifest"
            $edge += " resolved to '$manifest'"
            if (-not $package.ContainsKey('source')) {
                throw "$edge is missing the resolved package source."
            }
            if ($null -ne $package.source) {
                if (-not (Test-ExternalSource $package.source) -or $rules.ContainsKey($name)) {
                    throw "$edge has an invalid external source for this package."
                }
                continue
            }
            # Membership binds this exact package ID to its already verified name and manifest.
            if (-not $Members.Contains($dep.pkg)) {
                throw "$edge and must target a registered SDSound workspace member."
            }
            Assert-DependencyDirection $source $name $edge
        }
        # Cargo also reports the same targets without aliases or dependency kinds.
        if ($node.ContainsKey('dependencies') -and ($node.dependencies -isnot [array] -or
            -not $targets.SetEquals([string[]]$node.dependencies))) {
            throw "$source has inconsistent dependencies and deps in its resolution node."
        }
        Assert-PatchedDependencies $Packages[$id] $node.deps $Packages
    }
}

function Assert-Architecture([string] $Json) {
    try {
        # ConvertFrom-Json accepts non-JSON syntax. Check strict JSON first and reject
        # duplicate keys on runtimes that support this option (.NET 10 and newer).
        $options = [System.Text.Json.JsonDocumentOptions]::new()
        if ($options.PSObject.Properties['AllowDuplicateProperties']) {
            $options.AllowDuplicateProperties = $false
        }
        [System.Text.Json.JsonDocument]::Parse($Json, $options).Dispose()
        $metadata = ConvertFrom-Json -InputObject $Json -AsHashtable -NoEnumerate
    }
    catch {
        throw 'Invalid Cargo metadata JSON.'
    }
    if ($metadata -isnot [hashtable] -or $metadata['version'] -isnot [long] -or
        $metadata.version -ne 1 -or $metadata['packages'] -isnot [array] -or
        $metadata['workspace_members'] -isnot [array] -or $metadata.workspace_members.Count -eq 0) {
        throw 'Expected Cargo metadata version 1 with packages and nonempty workspace_members arrays.'
    }
    $root = Get-NormalizedPath $metadata['workspace_root'] 'Cargo workspace_root'
    if (-not $pathComparer.Equals([IO.Path]::TrimEndingDirectorySeparator($root), $workspaceRoot)) {
        throw "Unexpected workspace root '$root'. Expected '$workspaceRoot'."
    }

    # Full metadata can contain multiple versions of the same external package.
    $packages = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($package in $metadata.packages) {
        if ($package -isnot [hashtable] -or -not (Test-MetadataString $package['id']) -or
            -not (Test-MetadataString $package['name'])) {
            throw 'Each Cargo package needs a valid ID and name.'
        }
        if ($packages.ContainsKey($package.id)) {
            throw "Duplicate package ID for '$($package.name)'."
        }
        $packages.Add($package.id, $package)
    }

    $members = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $directories = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($id in $metadata.workspace_members) {
        if (-not (Test-MetadataString $id) -or -not $members.Add($id)) {
            throw 'Invalid or duplicate workspace member ID.'
        }
        $package = $packages[$id]
        if ($null -eq $package) {
            throw 'Missing package metadata for a workspace member ID.'
        }
        $name = $package.name
        if (-not $rules.ContainsKey($name)) {
            throw "Unknown workspace member '$name'. See ADR 0002 for the approved layers."
        }
        if ($directories.ContainsKey($name)) {
            throw "Duplicate workspace package name '$name'."
        }
        if (-not $package.ContainsKey('source') -or $null -ne $package.source -or
            $package['dependencies'] -isnot [array]) {
            throw "$name must be a local package with a dependencies array."
        }
        $manifest = Get-NormalizedPath $package['manifest_path'] "$name manifest"
        $expected = [IO.Path]::GetFullPath($rules[$name].Manifest, $workspaceRoot)
        if (-not $pathComparer.Equals($manifest, $expected)) {
            throw "$name has manifest '$manifest'. ADR 0002 requires '$expected'."
        }
        $directories.Add($name, [IO.Path]::GetDirectoryName($manifest))
    }
    if (-not $directories.ContainsKey('sdsound-domain')) {
        throw 'The workspace must include sdsound-domain.'
    }

    # Inspect declarations, including inactive features and targets on other platforms.
    foreach ($id in $metadata.workspace_members) {
        $package = $packages[$id]
        foreach ($dependency in $package.dependencies) {
            Assert-Dependency $package.name $dependency $directories
        }
    }
    Assert-ResolvedDependencies $metadata['resolve'] $packages $members
}

function New-TestWorkspace([string[]] $Layers = @('domain')) {
    $packages = foreach ($layer in $Layers) {
        $parent = if ($layer -eq 'desktop') { 'apps' } else { 'crates' }
        @{
            id = "id-$layer"
            name = "sdsound-$layer"
            source = $null
            manifest_path = "$workspaceRoot/$parent/$layer/Cargo.toml"
            dependencies = @()
        }
    }
    return @{
        version = 1
        workspace_root = $workspaceRoot
        workspace_members = @($packages.id)
        packages = @($packages)
        resolve = @{
            root = $null
            nodes = @(foreach ($package in $packages) { @{ id = $package.id; deps = @() } })
        }
    }
}

function Add-TestNonMember($Workspace, $Id, $Name, $Source) {
    $package = @{
        id = $Id
        name = $Name
        source = $Source
        manifest_path = "$workspaceRoot/excluded/$Id/Cargo.toml"
        dependencies = @()
    }
    $Workspace.packages += $package
    $Workspace.resolve.nodes += @{ id = $Id; deps = @() }
    return $package
}

function New-TestDependency($Package) {
    return @{
        name = $Package.name
        path = if ($null -eq $Package.source) { [IO.Path]::GetDirectoryName($Package.manifest_path) }
        source = $Package.source
        kind = $null
        target = $null
        rename = $null
        optional = $false
    }
}

function New-TestEdge($Package, $Declaration) {
    return @{
        name = ($Declaration.rename ?? $Package.name).Replace('-', '_')
        pkg = $Package.id
        dep_kinds = @(@{ kind = $Declaration.kind; target = $Declaration.target })
    }
}

function Assert-TestCase($Label, $Fixture, [string[]] $ExpectedError) {
    $json = if ($Fixture -is [string]) { $Fixture } else { ConvertTo-Json $Fixture -Depth 10 }
    $failure = $null
    try {
        Assert-Architecture $json
    }
    catch {
        $failure = $_.Exception.Message
    }
    if ($ExpectedError) {
        if ($null -eq $failure) {
            throw "Self-test '$Label' expected '$ExpectedError' but validation succeeded."
        }
        foreach ($fragment in $ExpectedError) {
            if (-not $failure.Contains($fragment)) {
                throw "Self-test '$Label' expected '$fragment'. Got '$failure'."
            }
        }
    }
    elseif ($null -ne $failure) {
        throw "Self-test '$Label' failed. $failure"
    }
    Write-Verbose "Passed '$Label'."
}

function Invoke-ResolutionTests {
    $registry = 'registry+https://example.invalid/index'
    $git = 'git+https://example.invalid/helper'
    foreach ($case in @(
        @{ label = 'Registry patch' }
        @{ label = 'Git override'; source = $git }
        @{ label = 'Renamed patch'; rename = 'audio_alias' }
        @{ label = 'Development patch'; kind = 'dev' }
        @{ label = 'Build patch'; kind = 'build' }
        @{ label = 'Optional patch disabled by default'; optional = $true }
        @{ label = 'Windows optional build patch'; optional = $true; kind = 'build'; target = 'cfg(windows)' }
    )) {
        $workspace = New-TestWorkspace
        $probe = Add-TestNonMember $workspace 'probe' 'sds-review-probe' $null
        $declaration = @{
            name = $probe.name
            source = $case['source'] ?? $registry
            rename = $case['rename']
            kind = $case['kind']
            target = $case['target']
            optional = $case['optional'] ?? $false
        }
        $workspace.packages[0].dependencies = @($declaration)
        $workspace.resolve.nodes[0].deps = @(New-TestEdge $probe $declaration)
        $detail = '{0}, {1}' -f ($declaration.kind ?? 'normal'), ($declaration.target ?? 'all targets')
        Assert-TestCase $case.label $workspace @(
            "sdsound-domain -> sds-review-probe ($detail) resolved to"
            'must target a registered SDSound workspace member'
        )
    }

    $workspace = New-TestWorkspace domain, application, infrastructure
    $domain, $app, $infra = $workspace.packages
    $appNode, $infraNode = $workspace.resolve.nodes[1, 2]
    $external = Add-TestNonMember $workspace 'external' 'sdsound-domain' $registry
    $declaration = New-TestDependency $external
    $app.dependencies = @($declaration)
    $appNode.deps = @(New-TestEdge $external $declaration)
    Assert-TestCase 'External source posing as a layer' $workspace @(
        'sdsound-application -> sdsound-domain (normal, all targets) resolved to'
        'has an invalid external source for this package'
    )

    $missing = 'has no matching resolved dependency'
    $ambiguous = 'has an ambiguous match'
    $appNode.deps = @()
    $infraNode.deps = @(New-TestEdge $domain $declaration)
    Assert-TestCase 'Patch edge belongs to a different member' $workspace $missing
    $infraNode.deps = @()
    $appNode.deps = @(New-TestEdge $domain $declaration)
    Assert-TestCase 'Registered patch' $workspace
    $appNode.deps += New-TestEdge $domain $declaration
    Assert-TestCase 'Ambiguous patch edges' $workspace $ambiguous
    $appNode.deps = @(New-TestEdge $domain $declaration)
    $app.dependencies += New-TestDependency $domain
    Assert-TestCase 'Path and registry declarations sharing one edge' $workspace $ambiguous

    $build = New-TestDependency $external
    $build.kind = 'build'
    $build.target = 'cfg(windows)'
    $build.optional = $true
    $app.dependencies = @($declaration, $build)
    $edge = $appNode.deps[0]
    $edge.dep_kinds += @{ kind = 'build'; target = 'cfg(unix)' }
    Assert-TestCase 'Patch with a different target' $workspace @($missing, 'build, cfg(windows)')
    $edge.dep_kinds += @{ kind = $null; target = 'cfg(windows)' }
    Assert-TestCase 'Patch kind and target must match the same entry' $workspace $missing
    $edge.dep_kinds = @($edge.dep_kinds[0], @{ kind = 'build'; target = 'cfg(windows)' })
    Assert-TestCase 'Registered patch with multiple kinds and targets' $workspace
    $build.rename = 'audio-alias'
    Assert-TestCase 'Same package with an unmatched alias' $workspace @($missing, "renamed to 'audio-alias'")
    $app.dependencies = @($declaration)
    $edge.dep_kinds = @(@{ kind = $null; target = $null })
    $domain.targets = @(@{ kind = @('bin'); name = 'sdsound_domain' }, @{ kind = @('lib'); name = 'math' })
    Assert-TestCase 'Binary name cannot stand in for the library' $workspace $missing
    $edge.name = 'math'
    Assert-TestCase 'Custom library name' $workspace
    $app.dependencies = @($build)
    $appNode.deps = @(New-TestEdge $domain $build)
    Assert-TestCase 'Explicit alias overrides the library name' $workspace
    $edge = $appNode.deps[0]
    $edge.dep_kinds = @()
    Assert-TestCase 'No kind for a reserved declaration' $workspace $missing
    $app.dependencies = @()
    $appNode.deps = @()
    $app.targets = @(@{ kind = @('lib'); name = 'math' })
    $infra.dependencies = @($declaration)
    $infraNode.deps = @(New-TestEdge $app $declaration)
    $infraNode.deps[0].name = 'math'
    Assert-TestCase 'Same library name on a different package' $workspace $missing

    $workspace = New-TestWorkspace
    $first = Add-TestNonMember $workspace 'external' 'helper' $registry
    $second = Add-TestNonMember $workspace 'EXTERNAL' 'helper' $registry
    $first.version = '1.0.0'
    $second.version = '2.0.0'
    $domain = $workspace.packages[0]
    $node = $workspace.resolve.nodes[0]
    foreach ($package in $first, $second) {
        $dependency = New-TestDependency $package
        $dependency.rename = if ($package -eq $first) { 'sdsound-domain' } else { 'other_version' }
        $domain.dependencies += $dependency
        $node.deps += New-TestEdge $package $dependency
    }
    Assert-TestCase 'External versions with case-distinct IDs and a layer alias' $workspace
    $local = Add-TestNonMember $workspace 'local' 'transitive' $null
    $first.dependencies = @(New-TestDependency $local)
    $workspace.resolve.nodes[1].deps = @(New-TestEdge $local $first.dependencies[0])
    Assert-TestCase 'Local package reachable only through an external package' $workspace

    $second.source = $null
    Assert-TestCase 'Second direct edge resolves locally' $workspace 'must target a registered SDSound'
    $second.Remove('source')
    Assert-TestCase 'Missing resolved source' $workspace 'missing the resolved package source'
    $second.source = $registry
    $second.manifest_path = 'relative/Cargo.toml'
    Assert-TestCase 'Relative resolved manifest' $workspace 'resolved manifest requires an absolute path'

    $workspace = New-TestWorkspace domain, application
    $domain, $app = $workspace.packages
    $app.dependencies = @(New-TestDependency $domain)
    $appNode = $workspace.resolve.nodes[1]
    $appNode.dependencies = @($domain.id)
    $appNode.deps = @(New-TestEdge $domain $app.dependencies[0])
    Assert-TestCase 'Consistent direct package IDs' $workspace
    $appNode.deps[0].dep_kinds = @(@{ kind = 'other'; target = $null })
    Assert-TestCase 'Invalid resolved kind' $workspace 'malformed dep_kinds'
    $appNode.deps[0].dep_kinds = @{ kind = 'dev'; target = $null }
    Assert-TestCase 'Non-array dep_kinds' $workspace 'malformed dep_kinds'
    $appNode.deps = @()
    Assert-TestCase 'Omitted direct edge' $workspace 'inconsistent dependencies and deps'
    $appNode.deps = @(New-TestEdge $domain $app.dependencies[0])
    $domain.manifest_path = "$workspaceRoot/other/Cargo.toml"
    Assert-TestCase 'Misplaced resolved member' $workspace 'ADR 0002 requires'
    $domain.manifest_path = "$workspaceRoot/crates/domain/Cargo.toml"
    $appNode.deps[0].pkg = 'ID-DOMAIN'
    Assert-TestCase 'Unknown case-sensitive target ID' $workspace 'unknown deps[].pkg ID'
    $appNode.deps[0].Remove('pkg')
    Assert-TestCase 'Missing target ID' $workspace 'missing or unknown deps[].pkg ID'
    $shadow = Add-TestNonMember $workspace 'shadow' 'sdsound-domain' $null
    $appNode.dependencies = @($shadow.id)
    $appNode.deps = @(New-TestEdge $shadow $app.dependencies[0])
    Assert-TestCase 'Unregistered target with a registered name' $workspace 'must target a registered SDSound'
    $workspace.resolve.nodes = @($workspace.resolve.nodes[0], $appNode)
    Assert-TestCase 'Missing direct target node' $workspace 'no resolution node for the target'
    $workspace = New-TestWorkspace
    $workspace.resolve.root = 'other'
    Assert-TestCase 'Unknown resolution root' $workspace 'Expected resolve.root'
    $workspace.resolve.root = $null
    $workspace.packages += $workspace.packages[0]
    Assert-TestCase 'Duplicate package ID' $workspace 'Duplicate package ID'
    $workspace = New-TestWorkspace
    $workspace.resolve.nodes += $workspace.resolve.nodes[0]
    Assert-TestCase 'Duplicate node ID' $workspace 'Duplicate resolution node'
    $workspace = New-TestWorkspace
    $workspace.resolve.nodes[0].id = 'ID-DOMAIN'
    Assert-TestCase 'Inconsistent node ID' $workspace 'unknown package ID in resolve.nodes'
    $workspace.resolve.nodes[0].id = 'id-domain'
    $workspace.resolve.nodes[0].Remove('deps')
    Assert-TestCase 'Missing deps array' $workspace 'Missing resolution node or deps array'
    $workspace.resolve.nodes = @()
    Assert-TestCase 'Missing member node' $workspace 'Missing resolution node or deps array'
    $workspace.resolve = $null
    Assert-TestCase 'Null resolution' $workspace 'Expected a Cargo resolve object'
    $workspace.Remove('resolve')
    Assert-TestCase 'Missing resolution' $workspace 'Expected a Cargo resolve object'
}

function Invoke-SelfTest {
    Assert-TestCase 'Domain only in a virtual workspace' (New-TestWorkspace)
    Invoke-ResolutionTests

    # Keep expected edges independent of the production table. Test all 25 ordered pairs.
    $allowed = @(
        'sdsound-application -> sdsound-domain'
        'sdsound-infrastructure -> sdsound-application'
        'sdsound-infrastructure -> sdsound-domain'
        'sdsound-presentation -> sdsound-application'
        'sdsound-desktop -> sdsound-application'
        'sdsound-desktop -> sdsound-infrastructure'
        'sdsound-desktop -> sdsound-presentation'
    )
    $workspace = New-TestWorkspace domain, application, infrastructure, presentation, desktop
    foreach ($from in $workspace.packages) {
        $node = $workspace.resolve.nodes | Where-Object id -CEQ $from.id
        foreach ($to in $workspace.packages) {
            $from.dependencies = @(New-TestDependency $to)
            $node.deps = @(New-TestEdge $to $from.dependencies[0])
            $label = "$($from.name) -> $($to.name)"
            $expected = if ($label -cnotin $allowed) {
                "$label (normal, all targets) is forbidden by ADR 0002"
            }
            Assert-TestCase $label $workspace $expected
            if ($expected) {
                # Exercise the resolved rule independently of the forbidden declaration.
                $from.dependencies = @()
                Assert-TestCase "Resolved $label" $workspace @(
                    "$label (normal, all targets) resolved to"
                    'is forbidden by ADR 0002'
                )
            }
        }
        $from.dependencies = @()
        $node.deps = @()
    }

    $workspace = New-TestWorkspace domain, application
    $domain, $app = $workspace.packages
    $workspace.workspace_members = @($app.id, $domain.id)
    Assert-TestCase 'Partial workspace with reordered IDs and no edges' $workspace
    $dependency = New-TestDependency $domain
    $app.dependencies = @($dependency)
    $dependency.rename = 'audio_math'
    $dependency.path = "$workspaceRoot/crates/application/../domain/."
    $workspace.resolve.nodes[1].deps = @(New-TestEdge $domain $dependency)
    Assert-TestCase 'Renamed member with normalized path' $workspace
    $dependency.kind = 'build'
    $dependency.optional = $true
    $dependency.target = 'cfg(windows)'
    $workspace.resolve.nodes[1].deps = @(New-TestEdge $domain $dependency)
    Assert-TestCase 'Optional Windows build dependency on a registered layer' $workspace
    $dependency.kind = @('dev')
    Assert-TestCase 'Array in place of a dependency kind' $workspace 'malformed dependency metadata'
    $dependency.kind = 'dev'
    $dependency.optional = $false
    $workspace.resolve.nodes[1].deps = @(New-TestEdge $domain $dependency)
    Assert-TestCase 'Development dependency on a registered layer' $workspace
    $dependency.path = "$workspaceRoot/crates/DOMAIN"
    $caseError = if (-not $IsWindows) { 'Expected the registered directory' }
    Assert-TestCase 'Native path case sensitivity' $workspace $caseError
    $dependency.path = "$workspaceRoot\crates\domain"
    Assert-TestCase 'Native directory separators' $workspace $caseError
    $dependency.path = "$workspaceRoot/crates/application"
    Assert-TestCase 'Correct name at another member path' $workspace 'Expected the registered directory'
    $dependency.path = "$workspaceRoot/crates/domain"
    $dependency.name = 'sdsound-Domain'
    Assert-TestCase 'Package name case mismatch' $workspace 'must target a registered SDSound'
    $dependency.name = 'unrelated'
    Assert-TestCase 'Misleading name at a member path' $workspace 'must target a registered SDSound'

    $app.dependencies = @()
    $workspace.resolve.nodes[1].deps = @()
    $dependency = New-TestDependency $app
    $domain.dependencies = @($dependency)
    $dependency.kind = 'dev'
    Assert-TestCase 'Development dependency' $workspace '(dev, all targets) is forbidden by ADR 0002'
    $dependency.kind = 'build'
    Assert-TestCase 'Build dependency' $workspace '(build, all targets) is forbidden by ADR 0002'
    $dependency.kind = $null
    $dependency.optional = $true
    Assert-TestCase 'Disabled optional dependency' $workspace '(normal, all targets) is forbidden by ADR 0002'
    $dependency.target = 'cfg(windows)'
    $dependency.rename = 'helper'
    Assert-TestCase 'Renamed Windows dependency' $workspace "(normal, cfg(windows)) renamed to 'helper' is forbidden"
    $dependency.kind = 'build'
    $dependency.target = 'x86_64-pc-windows-msvc'
    Assert-TestCase 'Target triple' $workspace "(build, x86_64-pc-windows-msvc) renamed to 'helper' is forbidden"

    $workspace = New-TestWorkspace
    $dependency = New-TestDependency $app
    $workspace.packages[0].dependencies = @($dependency)
    Assert-TestCase 'Absent planned member' $workspace 'must target a registered SDSound'
    $dependency.name = 'unrelated'
    $dependency.path = "$workspaceRoot/excluded/helper"
    Assert-TestCase 'Excluded local package' $workspace 'must target a registered SDSound'
    $dependency.path = "$workspaceRoot/../outside"
    Assert-TestCase 'Local package outside the repository' $workspace 'must target a registered SDSound'
    $dependency.kind = 'build'
    $dependency.target = 'cfg(windows)'
    $dependency.rename = 'sdsound-domain'
    $dependency.optional = $true
    Assert-TestCase 'Disguised optional local package' $workspace 'must target a registered SDSound'

    $dependency.source = 'registry+https://example.invalid/index'
    Assert-TestCase 'Conflicting source and path' $workspace 'conflicting local path'
    $dependency.path = $null
    $external = Add-TestNonMember $workspace 'external' $dependency.name $dependency.source
    $workspace.resolve.nodes[0].deps = @(New-TestEdge $external $dependency)
    Assert-TestCase 'Renamed registry package without a local path' $workspace
    $dependency.Remove('path')
    $dependency.rename = $null
    $workspace.resolve.nodes[0].deps = @(New-TestEdge $external $dependency)
    Assert-TestCase 'External registry' $workspace
    $dependency.source = 'sparse+https://example.invalid/index/'
    $external.source = $dependency.source
    Assert-TestCase 'Sparse registry' $workspace
    $dependency.source = 'git+https://example.invalid/helper'
    $external.source = $dependency.source
    Assert-TestCase 'External Git repository' $workspace
    $workspace.packages[0].dependencies += New-TestDependency $domain
    Assert-TestCase 'Forbidden dependency after an external one' $workspace 'is forbidden by ADR 0002'
    $workspace.packages[0].dependencies = @($dependency)
    $dependency.name = 'sdsound-application'
    $dependency.source = $null
    Assert-TestCase 'Missing local path' $workspace 'requires an absolute path'
    $dependency.path = 'crates/application'
    Assert-TestCase 'Relative local path' $workspace 'requires an absolute path'
    $dependency.path = "$workspaceRoot/crates/application"
    $dependency.optional = 'false'
    Assert-TestCase 'Malformed dependency' $workspace 'malformed dependency metadata'
    $dependency.optional = $false
    $dependency.Remove('kind')
    Assert-TestCase 'Missing dependency kind' $workspace "missing dependency field 'kind'"

    Assert-TestCase 'Invalid JSON' '{' 'Invalid Cargo metadata JSON'
    Assert-TestCase 'Trailing comma' '{"version":1,}' 'Invalid Cargo metadata JSON'
    if ([System.Text.Json.JsonDocumentOptions]::new().PSObject.Properties['AllowDuplicateProperties']) {
        Assert-TestCase 'Duplicate JSON keys' '{"version":1,"version":1}' 'Invalid Cargo metadata JSON'
    }
    Assert-TestCase 'Incomplete metadata' '{}' 'Expected Cargo metadata version 1'
    Assert-TestCase 'Array in place of metadata' @((New-TestWorkspace)) 'Expected Cargo metadata version 1'
    Assert-TestCase 'Unknown layer' (New-TestWorkspace domain, other) "Unknown workspace member 'sdsound-other'"
    Assert-TestCase 'Missing Domain' (New-TestWorkspace application) 'must include sdsound-domain'
    $workspace = New-TestWorkspace
    $workspace.workspace_members = @()
    Assert-TestCase 'Empty membership' $workspace 'nonempty workspace_members'
    $workspace.workspace_members = @('id-domain', 'id-domain')
    Assert-TestCase 'Duplicate ID' $workspace 'duplicate workspace member ID'
    $workspace.workspace_members = @('id-domain', 'id-missing')
    Assert-TestCase 'Missing package' $workspace 'Missing package metadata'
    $workspace.workspace_members = @('ID-DOMAIN')
    Assert-TestCase 'Inconsistent membership' $workspace 'Missing package metadata'
    $workspace = New-TestWorkspace domain, application
    $workspace.packages[1].name = 'sdsound-domain'
    Assert-TestCase 'Duplicate package name' $workspace 'Duplicate workspace package name'
    $workspace = New-TestWorkspace
    $workspace.workspace_root = "$workspaceRoot/another"
    Assert-TestCase 'Incorrect workspace' $workspace 'Unexpected workspace root'
    $workspace.workspace_root = $workspaceRoot
    $workspace.packages[0].manifest_path = "$workspaceRoot/crates/other/Cargo.toml"
    Assert-TestCase 'Misplaced manifest' $workspace 'ADR 0002 requires'
    $workspace = New-TestWorkspace
    $workspace.packages[0].Remove('dependencies')
    Assert-TestCase 'Missing declarations' $workspace 'dependencies array'
}

try {
    if ($SelfTest) {
        Invoke-SelfTest
        Write-Output 'Architecture self-tests passed.'
    }
    else {
        Assert-Architecture (Get-CargoMetadata)
        Write-Output 'Workspace members comply with ADR 0002. Declared and resolved direct dependencies passed.'
    }
}
catch {
    [Console]::Error.WriteLine("Architecture check failed. $($_.Exception.Message)")
    exit 1
}
exit 0
