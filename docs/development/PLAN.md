# Implementation plan

## Current scope

SDSound is in early implementation. SDS-01 established a minimal Cargo workspace with one dependency-free library, `sdsound-domain`, and its checked `sample_count` function. The UI, audio engine, capture and transport are still planned. No platform support has been verified.

SDS-01A pins the development toolchain, centralizes formatting and lint rules, enables release overflow checks and defines [verification on both Rust versions](TESTING.md#rust-checks). The first two architecture decisions cover the [Rust toolchain and MSRV](../architecture/decisions/0001-rust-toolchain-and-msrv.md) and [workspace and layer boundaries](../architecture/decisions/0002-workspace-and-layer-boundaries.md).

SDS-01B implements [continuous integration](TESTING.md#continuous-integration) and [architecture enforcement](../architecture/ARCHITECTURE.md#architecture-enforcement). The CORE, MSRV and ARCH commands have passed locally. The first GitHub-hosted run remains unverified pending publication.

The first end-to-end goal is to hear two independently controlled remote sources and local playback through one pair of headphones. The receiver owns the output. Each sender controls what it shares. The [architecture](../architecture/ARCHITECTURE.md) defines dependency direction and the [design](../product/DESIGN.md) defines the user experience.

## Milestones

The portable core milestone is in progress. Record results and unresolved limits before advancing claims about support.

| Stage | Work | Evidence of completion |
| --- | --- | --- |
| 1. Portable core | Extend the domain library and add the application package, a simulated output clock and two synthetic inputs. | Independent volume, mute, removal, silence, clipping protection and clock drift pass deterministic tests without devices. Verify the [dependency rules](../architecture/ARCHITECTURE.md#dependency-rules). |
| 2. Desktop interaction | Add the GPUI presentation package and desktop entry point. Exercise listening and sharing flows with clearly identified test inputs. | Both themes and font roles work. Keyboard operation and narrow windows preserve consent, status and stop actions. Muting one input leaves the other unchanged. |
| 3. Platform feasibility | Add infrastructure adapters for one desktop capture path and one output. Investigate mobile capture and permission limits early. | Record receive, sharing and private routing separately per OS. Verify source speaker behavior, headphone removal and permission withdrawal. |
| 4. Private local sessions | Connect two local processes using authenticated sessions and synthetic audio. Verify pairing, source approval, transport negotiation and bounded per-source buffers before using real audio. | Unknown or revoked peers cannot start media. Reject stale or malformed packets. Demonstrate stop, expiry, reconnect and cleanup. |
| 5. Hardware trial | Test a sender and wired receiver, then add a second sender and native local sound. Repeat over Wi-Fi and with Bluetooth headphones. | Publish sanitized measurements for each route using the [hardware trial](TESTING.md#hardware-trial). Report failures, resource growth and privacy limits alongside latency. |

## Decisions that depend on measurements

- Start with the [PCM baseline](../architecture/NETWORK.md#first-media-profile). Evaluate a codec only if network or battery results justify its delay and CPU cost.
- Test each [platform role](../architecture/PLATFORMS.md) independently. If a device cannot isolate playback, disclose mirroring and keep private mode unavailable for that route.
- Revisit the LAN design if it fails the privacy, continuity or latency criteria. Preserve the observed failure and the alternatives evaluated in the decision record.

System-wide drivers, microphone forwarding, cloud relays and background auto-start remain outside this first experiment. Revisit them for a documented use case.
