# Contributing to SDSound

## Propose a change

Check [existing issues](https://github.com/shaihnurov/SDSound/issues) for the use case first. For a new feature or compatibility change, describe the listening scenario, affected devices, privacy implications and the evidence that would show it works. Discuss dependencies and native platform requirements before adding them.

For bugs, include the commit, OS version, device roles, output route, network type, steps and expected and actual behavior. Use generated test signals. Omit identifying data and recordings. Follow the [private reporting process](SECURITY.md#reporting-a-vulnerability) for vulnerabilities.

## Keep a useful history

1. Start a focused branch from `main` in your fork. Pick a descriptive name such as `audio/handle-source-loss`.
2. Read the applicable guide in the [task index](../AGENTS.md#read-by-task) and the instructions in the affected layer. Follow the [Rust conventions](../docs/development/CODING.md) for code. Update the relevant guide alongside a changed decision. Refresh the [knowledge graph](../docs/development/GRAPHIFY.md#refresh-the-graph) when the documented relationships change.
3. Keep each commit reviewable and write its subject in English, for example `Fix stale playback after a source reconnects`. Explain the reason and relevant trade-off in the body.
4. Open a pull request against `main`. Link the issue if one exists. Summarize the behavior change, [checks performed](../docs/development/TESTING.md), platforms tested and gaps. Include comparable before and after measurements for performance claims.

Use the [commit history](https://github.com/shaihnurov/SDSound/commits/main/) to trace changes and linked issues or pull requests to recover the rationale. Update the current design in place so a new reader can find it without replaying the history.

## Verify a change

[Continuous integration](../docs/development/TESTING.md#continuous-integration) checks the pull request merge revision and pushes to `main` on Ubuntu 24.04. Run ARCH, CORE and MSRV locally from the workspace root with PowerShell 7 and the [two Rust toolchains](../docs/development/TESTING.md#rust-checks).

```sh
pwsh -NoProfile -File ./scripts/check-architecture.ps1
pwsh -NoProfile -File ./scripts/check-architecture.ps1 -SelfTest
pwsh -NoProfile -File ./scripts/tests/check-architecture.integration.ps1
cargo +1.101.0 tree --workspace --locked --edges features
cargo +1.101.0 tree --workspace --locked --duplicates

cargo +1.101.0 fmt --all --check
cargo +1.101.0 check --workspace --all-targets --locked
cargo +1.101.0 build --workspace --locked
cargo +1.101.0 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.101.0 test --workspace --locked
cargo +1.101.0 doc --workspace --no-deps --document-private-items --locked

cargo +1.85.0 check -p sdsound-domain --all-targets --locked
cargo +1.85.0 test -p sdsound-domain --locked
```

For an architecture failure, use the reported source, package name, kind and target to compare the declaration with the resolved package in [Cargo metadata](../docs/development/TESTING.md#layer-checks). Check for Cargo overrides, verify local membership and manifest location, and compare the dependency direction with [ADR 0002](../docs/architecture/decisions/0002-workspace-and-layer-boundaries.md). Correct the declaration or override, or move the responsibility to the owning layer. Run [release checks](../docs/development/TESTING.md#release-checks) separately.

## Licensing

Submit contributions under the project's dual license, [MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE) at the recipient's option. Flag any third-party material and its license for review.
