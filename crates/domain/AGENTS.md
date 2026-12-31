# Domain layer

Read the [root agreements](../../AGENTS.md) first. This folder contains the portable `sdsound-domain` library. Its [crate root](src/lib.rs) exposes the [audio module](src/audio.rs) and [session module](src/session.rs) and keeps `sample_count` as the shared checked conversion from frames to samples.

## What belongs here

- [`src/audio/format.rs`](src/audio/format.rs) defines [audio formats and units](../../docs/architecture/AUDIO.md#audio-formats-and-units), validates block dimensions and distinguishes source and output positions. Re-export its public types through `src/audio.rs`.
- [`src/audio/gain.rs`](src/audio/gain.rs) validates linear gain and calculates [gain transitions](../../docs/architecture/AUDIO.md#gain-transitions) per output frame. Re-export `Gain` and `GainError` through `src/audio.rs`. Keep `GainRamp` crate-visible and future mixer headroom separate from user gain.
- [`src/session/source.rs`](src/session/source.rs) owns each source's identity, configured gain, mute state and independent ramp. Re-export `SourceId` and `SourceState` through `src/session.rs`. [Mute](../../docs/architecture/AUDIO.md#mute-and-volume-changes) preserves the configured gain. Only a changed volume clears mute automatically.
- Keep invariants in constructors and state transitions. Pass samples and timing values in explicitly. The [audio rules](../../docs/architecture/AUDIO.md#callback-rules) apply to the entire callback path.

## Boundary check

Use no other SDSound layer. Leave identifier assignment, uniqueness, session membership and stale-command rejection to the future Application layer. Keep device handles, clocks read from the OS, queues tied to a runtime, networking, storage and GPUI outside this crate. Unit tests should run on synthetic inputs with no hardware or event loop.
