# Desktop composition root

Read the [root agreements](../../AGENTS.md) first. This folder reserves the desktop executable. It is the only place that assembles concrete adapters, use cases and the GPUI interface.

## What belongs here

- `src/main.rs` starts the GPUI platform, launches the application and reports startup failures.
- `src/bootstrap.rs` wires [infrastructure](../../crates/infrastructure/AGENTS.md) into [application](../../crates/application/AGENTS.md) and supplies it to [presentation](../../crates/presentation/AGENTS.md).
- Coordinate shutdown in reverse ownership order. Stop sessions and callbacks before releasing the resources they use.

## Boundary check

Keep window content and themes in presentation, permission decisions in application and platform APIs in infrastructure. No other package may depend on the executable. Verify clean startup, partial startup failure and closing the last window.
