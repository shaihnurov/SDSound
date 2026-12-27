# GPUI presentation layer

Read the [root agreements](../../AGENTS.md) first. This folder reserves the desktop views and interaction logic. Follow the [design guide](../../docs/product/DESIGN.md).

## What belongs here

- `src/screens/` owns screen composition and transient state such as picker selection, keyboard focus and pending actions. Keep listening and sharing flows separate.
- `src/components/` holds reusable controls such as `source_row.rs` and `volume_control.rs`. Keep a one-screen control beside its screen until another view needs it.
- `src/theme/` owns semantic colors, typography, spacing and light or dark appearance. Keep platform font choices and fallback rules here.

## Boundary check

Use the application interface for commands and state. Keep concrete adapters, credentials, capture, sockets and sample buffers outside GPUI. Repaint on meaningful changes. Check both themes, keyboard navigation, focus visibility and long device names before declaring a screen ready.
