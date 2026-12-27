# Architecture decision

## One receiver on the local network

Run SDSound on the listening device and each remote source. Use one direct, encrypted connection per source. Only the receiver connects to the headphones. A laptop and a phone can send audio at the same time while the PC continues playing local audio.

The receiver mixes remote streams into one output. Let the OS mix that output with native local playback in shared mode. This keeps local sound independent of network latency and avoids capturing it twice. The receiver must stay awake and on the same reachable network as its sources.

## Why start here

| Option | Consequence for simultaneous listening |
| --- | --- |
| Headphone multipoint | Some headsets [switch between paired devices](https://support.google.com/googlepixelbuds/answer/12319417?hl=en-UK). Pairing alone gives no guarantee that three streams can play together. |
| Bluetooth receiver on the PC | [Windows can receive Bluetooth audio](https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/enable-remote-audio-playback). Concurrent inputs and access to individual streams would need verification on every host and adapter. |
| Direct LAN with QUIC | One authenticated connection carries reliable commands and [time-sensitive datagrams](https://www.rfc-editor.org/rfc/rfc9221.html). We control buffering per source. This requires local connectivity, UDP and permission to capture on each sender. |
| WebRTC | [WebRTC transports](https://www.rfc-editor.org/rfc/rfc8835.html) are worth revisiting for browsers or communication across networks. Neither is required for the first native LAN prototype. |

Start with the LAN design. It lets us test mixing independently of headset firmware and keep audio on the user's own network. The choice is provisional until the [hardware tests](TESTING.md#hardware-trial) establish latency, routing privacy and resource use.

## Boundaries

These are responsibilities for Rust modules. Start with the smallest buildable package. Create separate crates only when a real build or reuse boundary emerges.

| Component | Owns | Dependency rule |
| --- | --- | --- |
| Audio core | Frame math, clock correction, source gain, mixing and bounded buffers | Takes samples and timing inputs. No OS, network or UI handles. |
| Session | Selected peers, consent, capability negotiation and teardown | Controls the audio core through explicit commands. Depends on small interfaces for devices, trust and transport. |
| Adapters | OS capture and output, discovery, network I/O and credential storage | Implement those interfaces and translate platform events into portable states. |
| Application | Startup, dependency wiring, user actions and status | Owns adapter lifetimes. Displays session state without handling audio buffers. |

Audio moves from capture into a bounded queue, through a network worker and into a separate playback buffer per source. The output clock drives the mixer. Keep discovery, authentication, UI updates and cleanup away from the audio callbacks.

## First implementation sequence

1. Mix two synthetic sources in memory using a simulated output clock. Verify gain, silence, clipping protection, timing drift and independent removal.
2. Connect two local processes using authenticated sessions and synthetic data. Reject an unknown peer and stale packets before moving to hardware.
3. Prove capture on one desktop and playback on another with wired headphones. Verify what stays audible at the sender. Test mobile capture permissions early, before promising phone support.
4. Add the second remote device and a local signal. Measure the complete path, repeat with Bluetooth headphones and compare the results.

Keep system-wide drivers, microphone forwarding, cloud relays and background auto-start outside this first experiment. Revisit them only for a documented use case.
