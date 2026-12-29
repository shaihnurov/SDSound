#Requires -Version 7.0

<#
.SYNOPSIS
Tests the production architecture checker against real Cargo workspaces.
.DESCRIPTION
Runs offline with an isolated Cargo home and synthetic packages. Each case
uses a fresh workspace and a copy of the checker. A failed expectation,
fixture setup or cleanup returns a nonzero exit code.
.EXAMPLE
pwsh -NoProfile -File ./scripts/tests/check-architecture.integration.ps1
#>
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$scripts = [IO.Path]::GetDirectoryName($PSScriptRoot)
$checker = Join-Path $scripts 'check-architecture.ps1'

function New-TestPackage($Directory, $Name, $Dependencies = '', $Version = '0.1.0') {
    $null = [IO.Directory]::CreateDirectory((Join-Path $PWD "$Directory/src"))
    Set-Content -LiteralPath "$Directory/src/lib.rs" -Value 'pub fn probe() {}'
    Set-Content -LiteralPath "$Directory/Cargo.toml" -Value @"
[package]
name = "$Name"
version = "$Version"
edition = "2024"

$Dependencies
"@
}

function Assert-ProbeResolution($Origin, $Source, $Name, $Directory) {
    # Independently confirm the fixture selected the intended direct dependencies.
    $json = cargo +1.101.0 metadata --format-version 1 --all-features --locked
    if ($LASTEXITCODE -ne 0) {
        throw "Fixture metadata failed with exit code $LASTEXITCODE."
    }
    $metadata = ConvertFrom-Json -InputObject ($json -join [Environment]::NewLine)
    $member = $metadata.packages | Where-Object name -CEQ "sdsound-$Source"
    $node = $metadata.resolve.nodes | Where-Object id -CEQ $member.id
    $directories = @($Directory)
    if ($Origin -eq 'Mixed') {
        $directories += 'vendor/helper'
    }
    if ($node.deps.Count -ne $directories.Count) {
        throw "Unexpected number of direct dependencies for $Source."
    }
    foreach ($declaration in $member.dependencies) {
        if ($Origin -ne 'Path' -and $declaration.source -cnotlike 'registry+*') {
            throw "Expected a registry declaration in $Source."
        }
    }
    foreach ($path in $directories) {
        $manifest = (Get-Item -LiteralPath "$path/Cargo.toml").FullName
        $probe = $metadata.packages | Where-Object manifest_path -CEQ $manifest
        if ($probe.name -cne $Name -or $node.deps.pkg -cnotcontains $probe.id -or
            ($metadata.workspace_members -ccontains $probe.id) -ne ($path -eq 'crates/domain')) {
            throw "Cargo did not select the expected $Name at $path for $Source."
        }
        if ($path -eq 'vendor/helper') {
            if ($probe.source -cnotlike 'registry+*') {
                throw 'The offline registry fixture lost its registry source.'
            }
        }
        elseif ($null -ne $probe.source) {
            throw 'Expected the local probe to have a null source.'
        }
    }
}

function Assert-CheckerResult([string[]] $Expected) {
    # Older PowerShell 7 releases treat redirected native stderr as errors.
    $ErrorActionPreference = 'Continue'
    $messages = pwsh -NoProfile -File ./scripts/check-architecture.ps1 2>&1
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    $output = $messages -join [Environment]::NewLine
    $expectedCode = if ($Expected.Count) { 1 } else { 0 }
    $missing = @($Expected | Where-Object { -not $output.Contains($_) })
    if ($code -eq $expectedCode -and $missing.Count -eq 0) {
        return
    }

    # Report the failure category without echoing raw Cargo output or environment values.
    $outcome = if ($code -eq 0) {
        'The checker accepted the workspace.'
    }
    elseif ($output -match 'cargo metadata failed with exit code (-?\d+)') {
        "Cargo metadata failed with exit code $($Matches[1])."
    }
    elseif ($output.Contains('Architecture check failed')) {
        'The checker reported an unexpected validation error.'
    }
    else {
        'The checker failed without a recognized diagnostic.'
    }
    if ($missing.Count) {
        $outcome += " Missing diagnostic text '$($missing -join "', '")'."
    }
    throw "Expected checker exit code $expectedCode, got $code. $outcome"
}

function Invoke-ArchitectureCase {
    param(
        [string] $Name,
        [ValidateSet('domain', 'application', 'presentation')]
        [string] $Source = 'domain',
        [string] $Dependency,
        [ValidateSet('Path', 'Manifest', 'Config', 'Registry', 'Excluded', 'Mixed')]
        [string] $Origin = 'Manifest',
        [switch] $CustomLib,
        [switch] $WindowsBuild,
        [ValidateSet('Current', 'Missing', 'Stale')]
        [string] $Lockfile = 'Current'
    )

    $workspace = New-Item -ItemType Directory -Path (Join-Path $testRoot $Name)
    Push-Location -LiteralPath $workspace.FullName
    try {
        $null = New-Item -ItemType Directory -Path 'scripts', '.cargo'
        Copy-Item -LiteralPath $checker -Destination 'scripts/check-architecture.ps1'
        $members = '"crates/domain"'
        $declarations = ''
        if ($Dependency) {
            $section = if ($WindowsBuild) { "[target.'cfg(windows)'.build-dependencies]" } else { '[dependencies]' }
            $declarations = "$section`n$Dependency"
        }
        if ($Source -ne 'domain') {
            $members += ", `"crates/$Source`""
            New-TestPackage "crates/$Source" "sdsound-$Source" $declarations
            $declarations = if ($CustomLib) { "[lib]`nname = `"audio_core`"" } else { '' }
        }
        New-TestPackage 'crates/domain' 'sdsound-domain' $declarations
        Set-Content -LiteralPath 'Cargo.toml' -Value @"
[workspace]
resolver = "3"
members = [$members]
exclude = ["helper"]
"@
        if ($Dependency) {
            $target = if ($Source -eq 'domain') { 'sds-review-probe' } else { 'sdsound-domain' }
            $directory = 'crates/domain'
            if ($Origin -eq 'Registry') {
                $directory = 'vendor/helper'
            }
            elseif ($Source -eq 'domain' -or $Origin -eq 'Excluded') {
                $directory = 'helper'
                $version = if ($Origin -eq 'Excluded') { '0.2.0' } else { '0.1.0' }
                New-TestPackage $directory $target -Version $version
            }
            $patch = @"
[patch.crates-io]
$target = { path = "$directory" }
"@
            if ($Origin -eq 'Config') {
                Set-Content -LiteralPath '.cargo/config.toml' -Value $patch
            }
            elseif ($Origin -notin 'Registry', 'Path') {
                Add-Content -LiteralPath 'Cargo.toml' -Value $patch
            }
            if ($Origin -in 'Registry', 'Mixed') {
                # A directory source preserves the registry identity without any downloads.
                $version = if ($Origin -eq 'Mixed') { '0.2.0' } else { '0.1.0' }
                New-TestPackage 'vendor/helper' $target -Version $version
                Set-Content -LiteralPath 'vendor/helper/.cargo-checksum.json' -Value '{"files":{},"package":null}'
                Set-Content -LiteralPath '.cargo/config.toml' -Value @'
[source.crates-io]
replace-with = "fixture"
[source.fixture]
directory = "vendor"
'@
            }
        }
        if ($Lockfile -ne 'Missing') {
            cargo +1.101.0 generate-lockfile --offline --quiet
            if ($LASTEXITCODE -ne 0) {
                throw "Lockfile generation failed with exit code $LASTEXITCODE."
            }
        }
        if ($Lockfile -eq 'Stale') {
            New-TestPackage 'crates/domain' 'sdsound-domain' -Version '0.2.0'
        }
        if ($Dependency) {
            Assert-ProbeResolution $Origin $Source $target $directory
        }

        $expected = @()
        if ($Lockfile -ne 'Current') {
            $action = if ($Lockfile -eq 'Missing') { 'create' } else { 'update' }
            $expected = @("cannot $action the lock file", '--locked', 'cargo metadata failed with exit code')
        }
        elseif ($Source -eq 'presentation') {
            $expected = @('sdsound-presentation -> sdsound-domain', 'resolved to', 'is forbidden by ADR 0002')
        }
        elseif ($Source -eq 'application' -and $Origin -in 'Registry', 'Mixed') {
            $expected = @(
                'sdsound-application -> sdsound-domain'
                'resolved to'
                (Join-Path 'vendor/helper' 'Cargo.toml')
                'has an invalid external source for this package'
            )
        }
        elseif ($Dependency -and $directory -eq 'helper') {
            $expected = @(
                "sdsound-$Source -> $target"
                if ($WindowsBuild) { 'build, cfg(windows)' } else { 'normal, all targets' }
                'must target a registered SDSound workspace member'
                if ($Origin -ne 'Path') {
                    'resolved to'
                    (Join-Path 'helper' 'Cargo.toml')
                }
            )
        }
        Assert-CheckerResult $expected
        Write-Output "Passed '$Name'."
    }
    catch {
        throw "Case '$Name' failed. $($_.Exception.Message)"
    }
    finally {
        Pop-Location
    }
}

$temp = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).ProviderPath
$leaf = 'sdsound-architecture-' + [guid]::NewGuid().ToString('N')
$testRoot = Join-Path $temp $leaf
$repository = [IO.Path]::GetDirectoryName($scripts) + [IO.Path]::DirectorySeparatorChar
if ($testRoot.StartsWith($repository, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'The temporary workspace must be outside the repository.'
}
$previousHome = $env:CARGO_HOME
$previousOffline = $env:CARGO_NET_OFFLINE
# Create exclusively before entering the cleanup scope. Never reuse an existing directory.
$null = New-Item -ItemType Directory -Path $testRoot
try {
    $env:CARGO_HOME = Join-Path $testRoot 'cargo-home'
    $env:CARGO_NET_OFFLINE = 'true'
    $probe = 'sds-review-probe = "=0.1.0"'
    Invoke-ArchitectureCase 'domain'
    $local = 'sdsound-domain = { path = "../domain" }'
    Invoke-ArchitectureCase 'application-to-domain' -Source application -Origin Path -Dependency $local
    Invoke-ArchitectureCase 'external-registry' -Dependency $probe -Origin Registry
    Invoke-ArchitectureCase 'explicit-path' -Dependency 'sds-review-probe = { path = "../../helper" }' -Origin Path
    Invoke-ArchitectureCase 'manifest-patch' -Dependency $probe
    Invoke-ArchitectureCase 'config-patch' -Dependency $probe -Origin Config
    Invoke-ArchitectureCase 'renamed-patch' -Dependency 'audio_alias = { package = "sds-review-probe", version = "=0.1.0" }'
    Invoke-ArchitectureCase 'optional-windows-patch' -WindowsBuild -Dependency 'sds-review-probe = { version = "=0.1.0", optional = true }'

    $domain = 'sdsound-domain = "=0.1.0"'
    $renamed = 'audio-alias = { package = "sdsound-domain", version = "=0.1.0" }'
    Invoke-ArchitectureCase 'registered-manifest-patch' -Source application -Dependency $domain
    Invoke-ArchitectureCase 'registered-config-patch' -Source application -Dependency $domain -Origin Config
    Invoke-ArchitectureCase 'registered-renamed-patch' -Source application -Dependency $renamed
    Invoke-ArchitectureCase 'registered-custom-lib' -Source application -Dependency $domain -CustomLib
    Invoke-ArchitectureCase 'registered-multiple-kinds' -Source application -Dependency @"
$domain
[dev-dependencies]
$domain
[target.'cfg(windows)'.build-dependencies]
$domain
[target.'cfg(unix)'.dependencies]
$domain
"@
    Invoke-ArchitectureCase 'forbidden-patch' -Source presentation -Dependency $domain
    Invoke-ArchitectureCase 'excluded-domain' -Source application -Origin Excluded -Dependency 'sdsound-domain = "=0.2.0"'
    Invoke-ArchitectureCase 'registry-domain' -Source application -Origin Registry -Dependency $domain
    Invoke-ArchitectureCase 'mixed-domain' -Source application -Origin Mixed -Dependency @"
$domain
foreign-domain = { package = "sdsound-domain", version = "=0.2.0" }
"@
    Invoke-ArchitectureCase 'missing-lockfile' -Lockfile Missing
    Invoke-ArchitectureCase 'stale-lockfile' -Lockfile Stale
}
finally {
    $env:CARGO_HOME = $previousHome
    $env:CARGO_NET_OFFLINE = $previousOffline
    $resolved = (Resolve-Path -LiteralPath $testRoot).ProviderPath
    $item = Get-Item -LiteralPath $resolved
    if ($resolved -cne (Join-Path $temp $leaf) -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Refusing to clean up an unexpected temporary root.'
    }
    Remove-Item -LiteralPath $resolved -Recurse -Force
}
Write-Output 'Architecture integration tests passed.'
exit 0
