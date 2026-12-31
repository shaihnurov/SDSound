# Verification

## Documentation

Check relative links, heading anchors, fenced examples and the rendered tables. Confirm the [task index](../../AGENTS.md#read-by-task) points to the right guide and each layer links back to the root. Recalculate unit conversions and distinguish proposed targets from observations. Follow the [Graphify checks](GRAPHIFY.md#verify-the-index) after refreshing the graph. A Markdown-only change needs no Cargo workspace.

## Continuous integration

The [CI workflow](../../.github/workflows/ci.yml) checks the proposed merge revision of pull requests targeting `main` and each push to `main`. A new run supersedes earlier runs for the same pull request. Pushes and other pull requests have independent runs.

| Group | Checks on one Ubuntu 24.04 runner | Local commands |
| --- | --- | --- |
| ARCH | Validate declared and resolved direct dependencies, run synthetic and Cargo integration tests, and inspect the feature tree and duplicate versions. | [Layer checks](#layer-checks) |
| CORE | Check formatting and all targets, build, run Clippy with warnings denied, run tests and doctests, and build private documentation. | [Development toolchain](#development-toolchain) |
| MSRV | Check all Domain targets and run tests and doctests with Rust 1.85.0. | [Portable core MSRV](#portable-core-msrv) |

The job checks the workspace toolchain selection and both rustc and Cargo versions before these steps. It stops at the first failure or after 15 minutes. Rerun the failing command from the workspace root with the same toolchain. If `--locked` fails, review the manifests and committed lockfile together. [Release checks](#release-checks) run separately on the developer's machine. CI provides no evidence of audio performance or device support.

## Layer checks

Run ARCH from the workspace root with PowerShell 7 and Rust 1.101.0. The [architecture checker](../../scripts/check-architecture.ps1) locates the workspace relative to the script and runs the metadata command below once. Full resolution enables all workspace features and includes every target. Cargo may download uncached dependencies even with `--locked`.

```sh
pwsh -NoProfile -File ./scripts/check-architecture.ps1
pwsh -NoProfile -File ./scripts/check-architecture.ps1 -SelfTest
pwsh -NoProfile -File ./scripts/tests/check-architecture.integration.ps1
cargo +1.101.0 tree --workspace --locked --edges features
cargo +1.101.0 tree --workspace --locked --duplicates
```

`-SelfTest` checks the validator against synthetic metadata without Cargo, network access or filesystem fixtures. It covers the [dependency table](../architecture/ARCHITECTURE.md#dependency-rules), external packages, patches and malformed metadata.

The [Cargo integration tests](../../scripts/tests/check-architecture.integration.ps1) run a copy of the checker offline in temporary workspaces. They verify valid dependencies and reproduce local overrides from both the workspace manifest and Cargo configuration. The tests verify which package Cargo actually selects and confirm that the checker accepts permitted local overrides from registered workspace members and rejects invalid dependencies for the expected reasons. Separate cases check missing and stale lockfiles.

An empty duplicate report (`nothing to print` with exit code 0) is valid. To investigate a failure, inspect [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) and compare the default tree with one that includes optional and platform-specific dependencies.

```sh
cargo +1.101.0 metadata --format-version 1 --all-features --locked
cargo +1.101.0 tree --workspace --locked
cargo +1.101.0 tree --workspace --all-features --target all --locked
```

1. Match the source member's ID in `workspace_members` to `packages[].id`. Find the declaration in `dependencies` by package name, kind and target condition. Check explicit local paths even for inactive declarations.
2. Find the same ID in `resolve.nodes`. Use `deps[].pkg` to look up the selected package by exact ID in `packages`. Check its `name`, `source` and `manifest_path`. The edge's `dep_kinds` lists the kinds and target conditions.
3. If an external declaration resolves locally, inspect `[patch]` in the root manifest and applicable Cargo configuration. Verify that the selected package is a registered member at the approved location and that [ADR 0002](../architecture/decisions/0002-workspace-and-layer-boundaries.md) allows the dependency.

Compare the diagram, file examples and local instructions, and check file ownership and lint inheritance manually. Currently the only member is `sdsound-domain` and it has no dependencies.

## Desktop checks

When the [GPUI interface](../product/DESIGN.md) exists, test both themes, system appearance changes, large text, narrow windows and long device names. Check focus, screen-reader labels and keyboard access through the full flow. Confirm that theme changes leave all audio state untouched. Measure idle and active CPU, memory, frame times and input response with meters visible and hidden.

## Rust checks

Run the applicable checks from the workspace root. Exercise platform-specific code on its target OS. Record skipped checks and reasons. A cross-build alone cannot establish that permission prompts, audio capture or route changes work.

### Development toolchain

Confirm that rustup selects 1.101.0 through [rust-toolchain.toml](../../rust-toolchain.toml) and that unqualified `rustc` and `cargo` report that version. The minimal profile also needs rustfmt and Clippy.

```sh
rustup show active-toolchain
rustc --version
cargo --version
rustc +1.101.0 --version
cargo +1.101.0 --version
cargo +1.101.0 fmt --version
cargo +1.101.0 clippy --version
```

Check formatting without rewriting files. Run Clippy on all targets with warnings treated as errors, including the [workspace lints](CODING.md#workspace-lints). Run unit tests and doctests and build the documentation, including private items. Use `--locked` to catch unexpected lockfile changes.

```sh
cargo +1.101.0 fmt --all --check
cargo +1.101.0 check --workspace --all-targets --locked
cargo +1.101.0 build --workspace --locked
cargo +1.101.0 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.101.0 test --workspace --locked
cargo +1.101.0 doc --workspace --no-deps --document-private-items --locked
```

### Portable core MSRV

Select Rust 1.85.0 explicitly for each portable package. The package's `rust-version` declaration alone cannot detect use of newer APIs. Only Domain exists today. Add Application to these checks when its package exists. The desktop MSRV will be decided separately under [ADR 0001](../architecture/decisions/0001-rust-toolchain-and-msrv.md).

```sh
rustc +1.85.0 --version
cargo +1.85.0 --version
cargo +1.85.0 check -p sdsound-domain --all-targets --locked
cargo +1.85.0 test -p sdsound-domain --locked
```

### Release checks

Build and run the same tests with optimizations and integer overflow checks enabled. When changing the profile, verify that a fresh verbose release build passes `-C overflow-checks=on` to rustc. Check that boundary cases still return the documented results without panicking.

```sh
cargo +1.101.0 build --workspace --release --locked
cargo +1.101.0 test --workspace --release --locked
```

## Deterministic cases

Use synthetic impulses, distinct tones, fake devices and a controllable clock. Avoid sleep-based timing assertions. Keep captured audio and secrets out of fixtures. The following scenarios include future engine, session and transport integration.

| Case | Expected result |
| --- | --- |
| Two sources plus local playback | Each signal is present once. Muting or removing one remote source preserves the other and local playback. |
| Empty, short or oversized output | Invalid lengths return an error and the entire supplied slice contains silence. No panic or stale samples. |
| High combined gain, non-finite samples | Output stays finite and within the destination range. Healthy inputs keep playing. |
| Reordering, duplication, loss and drift | Each block plays at most once. Buffer occupancy stays bounded. A stalled sender cannot delay another. |
| Spoofed discovery, changed key or revoked peer | No capture or media before verification and consent. Pending starts and old packets fail after revocation. |
| Permission loss, stop or route change | Capture and playback stop as applicable. Queued audio expires. A new endpoint needs confirmation. |

### Two-source mixer

Run the [public API integration tests](../../crates/domain/tests/mixing.rs) from the workspace root. They exercise the [experimental mixer](../architecture/AUDIO.md#experimental-two-source-mixer) with synthetic samples in memory. The output path ends at the caller's slice. No device, engine, clock or network is involved.

```sh
cargo +1.101.0 test -p sdsound-domain --locked --test mixing
cargo +1.101.0 test -p sdsound-domain --release --locked --test mixing
cargo +1.85.0 test -p sdsound-domain --locked --test mixing
```

| Case | Expected result |
| --- | --- |
| Zero, one or two sources | Both absent produce silence. Either source alone retains the `0.5` factor. Removing, muting or adjusting its peer leaves its contribution unchanged. |
| Independent transitions | Each source advances once per output frame. A lone unity signal muted over four frames gives `0.375, 0.25, 0.125, 0.0`. Verify unmute, volume changes during mute, repeated commands, retargeting and different ramp lengths. |
| Mono, stereo and multichannel | Each channel keeps its position and uses the same gain as the rest of its frame. Isolated signals stay isolated. |
| Partial input availability | Empty, short and incomplete inputs keep time. Complete frames survive, missing frames contribute silence and the other source continues. An oversized input's suffix remains available for the next call. |
| Numerical limits | Replace individual NaN and infinite samples with silence. Check subnormals, both finite extremes, opposite signs and both peak limits. At unity, `2.0` with `-1.0` gives `0.5`. Output is always finite and bounded by `[-1.0, 1.0]`. |
| Output storage | Overwrite NaN and unrelated values. A partial output frame returns `IncompleteFrame`. The wrong number of whole frames returns `SampleCountMismatch`. Both failures clear the entire slice and preserve both states. |
| Determinism | Repeat the same inputs, swap slots and split blocks at different boundaries. Compare output bits and final effective gains. |

Use exact comparisons for binary fractions and transition endpoints. Bound rounding error explicitly for decimal inputs. Review the [callback constraints](../architecture/AUDIO.md#callback-rules) in code. These tests establish functional behavior only.

## Hardware trial

These are proposed acceptance criteria. No measurements have been collected yet. Start with a 40 ms wired budget. Allow 10 ms for capture and packet assembly, 5 ms for transport and scheduling, 10 ms for the initial jitter buffer and 15 ms for mixing and output. Measure the complete path directly as well as each stage.

1. **Baseline.** Use a release build, two Ethernet senders, one receiver and wired headphones. Start with one sender, then add the second and a local signal. Record OS, device and driver versions, sample rates, block sizes, buffer targets and power mode.
2. **Latency.** Use a common measurement clock to capture repeated source markers and the corresponding headphone output. Report sample count, median, p95, p99 and missing markers per source. Aim for p95 at or below 40 ms on the wired path. Label partial measurements by their endpoints. Network round-trip time alone cannot establish playback latency.
3. **Continuity.** Run for 30 minutes on a stable link. Target zero underruns after warm-up and p99 callback duration below half its buffer period. Count deadline misses, late blocks and drops separately. Repeat with Wi-Fi and Bluetooth output, changing one variable at a time.
4. **Recovery.** Inject 1% packet loss, 0–10 ms of added jitter and a one-second outage on one source. Verify bounded queues and continued playback of healthy sources. Unplug headphones and check for sound on speakers at both ends. Test sleep, permission revocation and reconnection without stale playback.
5. **Resources.** Compare idle, one-source and two-source CPU, resident memory, packet rate, bandwidth and battery use where available. Repeat 100 start/stop cycles and a one-hour stream. Check live allocations, tasks, handles and sockets after cooldown. Investigate sustained growth even if the app still sounds correct.

Attach sanitized results to the relevant GitHub issue or pull request. Record the commit and test conditions alongside each number. Compare optimizations on the same setup.
