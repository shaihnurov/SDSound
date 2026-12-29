# Desktop design and listening flows

Use [GPUI](https://gpui.rs/docs/) for the desktop application. The product should feel like selecting nearby devices. Keep transport settings out of the normal flow. Use the same terms for a PC, laptop and phone. Mobile interface feasibility is a separate [platform decision](../architecture/PLATFORMS.md#mobile).

## Minimal interface

- Start with a single quiet window. Show the selected output and a clear primary action above a compact list of sources. Use whitespace, alignment and subtle separators to group information.
- Keep listening and sharing easy to distinguish. Keep diagnostics in a secondary view.
- Throughout an active share, the sharing indicator must stay visible and the destination must remain identifiable. **Stop sharing** must stay visible and immediately accessible by keyboard and pointer without opening a menu.
- These requirements apply even in narrow windows, with long device names and at larger system font sizes. Secondary controls may wrap, collapse or move to a secondary view.
- Give each row a stable reading order. Place the device name and text status together, then the volume control, value and mute action. Keep secondary actions available by keyboard. Let long names truncate with access to the full name.
- In an empty state, explain the next action. Do not invent devices, activity meters or latency values.

## Typography

Combine two font families with distinct jobs. Use the system sans serif for navigation, headings, device names and controls. Use a monospaced family for percentages, timing and short technical identifiers so changing values stay aligned.

| Role | Proposed desktop scale | Treatment |
| --- | --- | --- |
| Screen heading | 20 logical px | Semibold sans serif |
| Device and control labels | 14 logical px | Medium sans serif |
| Secondary status | 13 logical px | Regular sans serif |
| Numeric readings | 13 logical px | Regular monospace with fixed-width digits |

Start with installed fonts. Candidate pairs are Segoe UI and Cascadia Mono on Windows, the system UI font and Menlo on macOS, and the system sans serif and monospace defaults on Linux. Fall back to an available local family for missing fonts or glyphs. Respect display scaling and test Latin and Cyrillic device names. Review redistribution rights before bundling fonts.

## Light and dark themes

Support **Light** and **Dark** throughout the app. The proposed **System** default follows OS appearance until the user chooses an override. Remember the choice locally. Switching themes must preserve focus, source selection, mute state and volume without restarting audio.

Define colors by role in [presentation](../../crates/presentation/AGENTS.md). Use one accent and reserve the danger color for failures and destructive actions. These starting values are proposals for the first visual review.

| Role | Light | Dark |
| --- | --- | --- |
| Window | `#F8F9FB` | `#11151B` |
| Raised surface | `#FFFFFF` | `#1B222B` |
| Primary text | `#19222D` | `#F1F4F7` |
| Secondary text | `#526174` | `#B1BDCB` |
| Accent and focus | `#096858` | `#63D6BA` |
| Error | `#AF2C39` | `#FF919A` |
| Control outline | `#788797` | `#77899D` |

Aim for at least 4.5:1 for [normal text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) and 3:1 for [essential control boundaries and focus indicators](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html) against adjacent colors. Use the window color for labels on a solid accent. Check every rendered state, including hover, focus, muted and disconnected.

## GPUI performance

Let GPUI views render small snapshots of application state. Keep audio callbacks independent of the UI event loop. Batch level readings, update visible meters at a bounded rate and stop refreshing them when hidden. Avoid polling a static window. Measure idle CPU, memory, frame times and response to input while audio is running before making performance claims.

## First session

1. **Listen here.** Show the active output by name and let the listener confirm the headphones. Offer **Add devices**. If the route is unavailable, explain how to choose an output.
2. **Share audio.** On each source, let the user choose the narrowest supported scope, such as one app. Show whether sound will also play locally. Make the source discoverable for a limited time without starting capture.
3. **Add devices.** List available sources with temporary names. Support multiple selection. Show a direct local address option if discovery fails. A familiar display name never skips verification.
4. **Pair.** Show which device is requesting access. Verify the pair on both screens. Keep remembering a device separate from permission to share audio.
5. **Start sharing.** Confirm the destination, scope and local playback behavior on the source. Request required OS permissions in context. Show a persistent sharing indicator and **Stop sharing** while active.

## During playback

- Give each remote source its own row with status, level, volume, mute and disconnect. Keep native local volume under OS control.
- **Mute** silences that input at the receiver. Its stream remains active. **Stop sharing** ends capture and transmission. **Forget device** also removes local trust and blocks automatic reconnection.
- Preserve the controls and audio of healthy sources when another source fails. Avoid repeated notifications for individual late packets.
- Use keyboard-accessible controls, visible focus, screen-reader labels and text for every status. Color and level meters are supplementary.

## Failure states

| Event | Visible behavior and recovery |
| --- | --- |
| No devices found | Suggest opening **Share audio** on the same LAN. Offer retry and manual entry. Explain that some networks isolate clients. |
| Permission denied or revoked | Stop the affected operation. Explain which permission is missing and where the user can change it. |
| Local speakers may also play | Require an explicit **Play on both devices** choice or cancel. Never imply that loopback silences the sender. |
| Identity changed | Block the connection, show the change and require verification again. |
| Source interrupted | Silence that input, discard stale sound and display its state. Let the user reconnect within current permissions. |
| Headphones lost or output changed | Pause remote playback, stop sharing sessions and clear queued audio. Require confirmation of the output before resuming. |
| System capture unavailable | Explain the restriction. Offer an available narrower scope or **Listen here**. Never substitute microphone capture. |
