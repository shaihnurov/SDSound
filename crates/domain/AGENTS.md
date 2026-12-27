# Domain layer

Read the [root agreements](../../AGENTS.md) first. This folder contains the portable `sdsound-domain` library. Its `sample_count` function lives in `src/lib.rs`. The paths below describe future work.

## What belongs here

- `src/audio/` owns sample and frame units, gain limits, mixing and other deterministic signal rules. Example files include `gain.rs` and `mixer.rs`.
- `src/session/` owns source identities, valid source states and rules such as retaining the previous gain while muted.
- Keep invariants in constructors and state transitions. Pass samples and timing values in explicitly. The [audio rules](../../docs/architecture/AUDIO.md) apply to the entire callback path.

## Boundary check

Use no other SDSound layer. Keep device handles, clocks read from the OS, queues tied to a runtime, networking, storage and GPUI outside this crate. Unit tests should run on synthetic buffers with no hardware or event loop.
