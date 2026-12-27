# SDSound

Listen to a PC, a laptop and a phone at the same time through one pair of headphones.

**Design stage.** This repository contains the design and contributor guides for a lightweight, cross-platform Rust application. There is no installable build yet. Platform support and latency targets still need hardware tests.

## How listening will work

1. Connect your headphones to one device, such as your PC. Choose **Listen here** in SDSound.
2. On your laptop and phone, choose **Share audio**. The PC lists available devices on the same local network.
3. Select the devices you want, verify each pairing and approve what to share on each source.
4. Hear the selected streams alongside the PC's own audio. Adjust or mute each remote source independently. Stop sharing from either end.

```text
Laptop ── encrypted audio ──┐
                            ├─► SDSound on PC ───┐
Phone  ── encrypted audio ──┘                    ├─► Headphones
                                PC audio ────────┘
```

The headphones only need one connection. Wired, USB and Bluetooth outputs are candidates. Audio travels directly between devices over Ethernet or Wi-Fi. The design requires neither an account nor a cloud relay.

## What needs proving

- **Simultaneous playback.** Both remote streams must stay audible when the local device plays sound. Disconnecting one source must leave the others running.
- **Privacy.** Some systems can copy playback while the original still plays out loud. SDSound must make this visible and require consent before mirroring. Losing the headphones must stop remote playback.
- **Latency.** The first wired test targets 40 ms or less at the 95th percentile, measured from source to output. Bluetooth and mobile routes need separate measurements.

See the [architecture decision](ARCHITECTURE.md), [platform constraints](PLATFORMS.md) and [test plan](TESTING.md). The [contribution guide](CONTRIBUTING.md) explains how to propose changes and report results. Use the [security policy](SECURITY.md) for private reports.

## License

SDSound is available under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option (`MIT OR Apache-2.0`).
