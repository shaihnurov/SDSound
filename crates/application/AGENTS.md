# Application layer

Read the [root agreements](../../AGENTS.md) first. This folder reserves the use cases and interfaces needed to run them.

## What belongs here

- `src/listening/` coordinates selecting an output, adding a source, muting it and disconnecting it. Use a focused module such as `set_source_mute.rs` when the action warrants one.
- `src/sharing/` coordinates starting and stopping approved capture. Check permission and pairing before issuing a start command.
- `src/ports/` defines small traits for capabilities required by use cases, such as audio output, peer discovery and trust storage. Define each contract on the consuming side.

## Boundary check

Depend only on domain within SDSound. Accept adapters through ports. Return portable state and typed failures. Keep GPUI entities, OS error objects, transport libraries and raw credentials out of these interfaces. Exercise permission loss, cancellation and repeated stop with test doubles.
