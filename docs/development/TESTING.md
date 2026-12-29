# Verification

## Documentation

Check relative links, heading anchors, fenced examples and the rendered tables. Confirm the [task index](../../AGENTS.md#read-by-task) points to the right guide and each layer links back to the root. Recalculate unit conversions and distinguish proposed targets from observations. Follow the [Graphify checks](GRAPHIFY.md#verify-the-index) after refreshing the graph. A Markdown-only change needs no Cargo workspace.

## Layer checks

Compare the diagram, file examples and local instructions against the [dependency table](../architecture/ARCHITECTURE.md#dependency-rules). Inspect the workspace from its root.

```sh
cargo +1.101.0 metadata --format-version 1 --no-deps --locked
cargo +1.101.0 tree --workspace --locked
```

Check each member's declared dependencies in the metadata, including build, test and target-specific dependencies. Match each direct project dependency to the allowed list. Check the owning package of every new file. Currently the only member is `sdsound-domain` and it has no dependencies.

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

Use synthetic impulses, distinct tones, fake devices and a controllable clock. Avoid sleep-based timing assertions. Keep input audio and secrets out of fixtures.

| Case | Expected result |
| --- | --- |
| Two sources plus local playback | Each signal is present once. Muting or removing one remote source preserves the other and local playback. |
| Empty, short or oversized block | All output samples are initialized. Invalid lengths are rejected before allocation. No panic or stale samples. |
| High combined gain, non-finite samples | Output stays finite and within the destination range. Healthy inputs keep playing. |
| Reordering, duplication, loss and drift | Each block plays at most once. Buffer occupancy stays bounded. A stalled sender cannot delay another. |
| Spoofed discovery, changed key or revoked peer | No capture or media before verification and consent. Pending starts and old packets fail after revocation. |
| Permission loss, stop or route change | Capture and playback stop as applicable. Queued audio expires. A new endpoint needs confirmation. |

## Hardware trial

These are proposed acceptance criteria. No measurements have been collected yet. Start with a 40 ms wired budget. Allow 10 ms for capture and packet assembly, 5 ms for transport and scheduling, 10 ms for the initial jitter buffer and 15 ms for mixing and output. Measure the complete path directly as well as each stage.

1. **Baseline.** Use a release build, two Ethernet senders, one receiver and wired headphones. Start with one sender, then add the second and a local signal. Record OS, device and driver versions, sample rates, block sizes, buffer targets and power mode.
2. **Latency.** Use a common measurement clock to capture repeated source markers and the corresponding headphone output. Report sample count, median, p95, p99 and missing markers per source. Aim for p95 at or below 40 ms on the wired path. Label partial measurements by their endpoints. Network round-trip time alone cannot establish playback latency.
3. **Continuity.** Run for 30 minutes on a stable link. Target zero underruns after warm-up and p99 callback duration below half its buffer period. Count deadline misses, late blocks and drops separately. Repeat with Wi-Fi and Bluetooth output, changing one variable at a time.
4. **Recovery.** Inject 1% packet loss, 0–10 ms of added jitter and a one-second outage on one source. Verify bounded queues and continued playback of healthy sources. Unplug headphones and check for sound on speakers at both ends. Test sleep, permission revocation and reconnection without stale playback.
5. **Resources.** Compare idle, one-source and two-source CPU, resident memory, packet rate, bandwidth and battery use where available. Repeat 100 start/stop cycles and a one-hour stream. Check live allocations, tasks, handles and sockets after cooldown. Investigate sustained growth even if the app still sounds correct.

Attach sanitized results to the relevant GitHub issue or pull request. Record the commit and test conditions alongside each number. Compare optimizations on the same setup.
