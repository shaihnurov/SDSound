# Listening and sharing

The product should feel like selecting nearby devices. Keep transport settings out of the normal flow. Use the same terms for a PC, laptop and phone.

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
