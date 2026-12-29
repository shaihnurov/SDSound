# Platform feasibility

Every row is a candidate for investigation. Track **receive**, **share** and **private routing** separately for each OS version. A working player proves only the receive path. A working capture API can still leave sound playing through the sender's speakers.

## Desktop

| Platform | Receive and mix | Share audio and check privacy |
| --- | --- | --- |
| Windows | Try shared-mode [WASAPI](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio). Check the negotiated period and output changes. | [Endpoint loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording) copies a shared render mix. Prefer [process loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/) for a selected app where available. Verify process scope and local audibility independently. |
| Linux | Use a PipeWire playback stream routed to the selected output. Test graph changes and session policy. | Investigate a [PipeWire virtual sink](https://docs.pipewire.org/page_module_loopback.html) for the selected app. Check that the sink has no physical speaker link and that route changes restore user settings. |
| macOS | Use Core Audio and observe device and sample-rate changes. | Test [Core Audio taps](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps) with process selection, system audio permission and tap muting. Check availability against the deployment target. |

## Mobile

| Platform | Receive and mix | Share audio and check privacy |
| --- | --- | --- |
| Android | Test low-latency output, audio focus, [headphone removal](https://developer.android.com/media/platform/output) and [local network access](https://developer.android.com/privacy-and-security/local-network-permission). | [AudioPlaybackCapture](https://developer.android.com/media/platform/av-capture) starts at Android 10. It needs `RECORD_AUDIO`, user-approved MediaProjection, the same user profile and eligible playback. Apps can disallow capture. Handle projection revocation immediately. |
| iOS | Test [AVAudioSession route changes](https://developer.apple.com/documentation/avfaudio/responding-to-audio-route-changes), interruptions and [local network permission](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy). | Check [ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-on-ios) availability and picker scope for the exact OS version. Assess [ReplayKit](https://developer.apple.com/documentation/replaykit) on older systems. Require an audio-only path with explicit consent. Treat unrestricted system capture as unproven. |

## Adapter acceptance

- Report available directions, capture scopes, permission state, output identity and whether local playback can be isolated. Show the narrowest available option. A denied or unsupported capability stays unavailable.
- Respect app exclusions and protected content. Request only the permissions the active role needs. Never read a microphone or forward screen frames as part of playback sharing.
- Bind playback to the selected output where possible. Test removal, automatic speaker fallback, sleep, backgrounding and route changes on hardware. If isolation cannot be guaranteed, disclose the limitation and disable the private mode for that route.
- Restore only routing changes SDSound still owns. Preserve changes made by the user during a session. Verify behavior after cancellation, interruption and process exit.
- Record OS and device versions, permissions, capture scope, sender audibility, headphone type and observed results in the [hardware trial](../development/TESTING.md#hardware-trial). Keep unsupported roles visible in the report.
