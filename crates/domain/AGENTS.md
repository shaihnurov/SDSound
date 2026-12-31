# Domain layer

Read the [root agreements](../../AGENTS.md) first. This folder contains the portable `sdsound-domain` library. Its [crate root](src/lib.rs) exposes the [audio module](src/audio.rs) and keeps `sample_count` as the shared checked conversion from frames to samples.

## What belongs here

- [`src/audio/format.rs`](src/audio/format.rs) defines [audio formats and units](../../docs/architecture/AUDIO.md#audio-formats-and-units), validates block dimensions and distinguishes source and output positions. Re-export its public types through `src/audio.rs`.
- Future gain limits and mixing rules belong in `src/audio/`. Source identities, valid source states and rules such as retaining the previous gain while muted belong in the planned `src/session/` module.
- Keep invariants in constructors and state transitions. Pass samples and timing values in explicitly. The [audio rules](../../docs/architecture/AUDIO.md#callback-rules) apply to the entire callback path.

## Boundary check

Use no other SDSound layer. Keep device handles, clocks read from the OS, queues tied to a runtime, networking, storage and GPUI outside this crate. Unit tests should run on synthetic buffers with no hardware or event loop.
