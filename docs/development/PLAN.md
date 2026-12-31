# Implementation plan

## Current scope

SDSound is in early implementation. SDS-01 established a minimal Cargo workspace with one dependency-free library, `sdsound-domain`, and its checked `sample_count` function. The UI, audio engine, capture and transport are still planned. No platform support has been verified.

SDS-01A pins the development toolchain, centralizes formatting and lint rules, enables release overflow checks and defines [verification on both Rust versions](TESTING.md#rust-checks). The first two architecture decisions cover the [Rust toolchain and MSRV](../architecture/decisions/0001-rust-toolchain-and-msrv.md) and [workspace and layer boundaries](../architecture/decisions/0002-workspace-and-layer-boundaries.md).

SDS-01B completed [continuous integration](TESTING.md#continuous-integration) and [architecture enforcement](../architecture/ARCHITECTURE.md#architecture-enforcement). CORE, MSRV and ARCH passed locally. GitHub-hosted verification succeeded in [run 52503539369](https://github.com/shaihnurov/SDSound/actions/runs/52503539369) and [run 52504122732](https://github.com/shaihnurov/SDSound/actions/runs/52504122732).

SDS-01C records [independent platform capabilities](../architecture/decisions/0003-platform-capability-boundaries.md) and the [platform evidence](../architecture/PLATFORMS.md#capability-matrix) before portable audio interfaces are designed. Windows is the first hardware integration target. Capture scope, sender isolation, output safety and recovery still require [device trials](../architecture/PLATFORMS.md#hardware-validation).

SDS-02 began Phase II, the deterministic portable audio core. The [audio formats and units](../architecture/AUDIO.md#audio-formats-and-units) in `sdsound-domain` distinguish source and output frame positions and check interleaved `f32` block sizes and exact sample lengths.

SDS-03 implemented [source state and gain](../architecture/AUDIO.md#source-state-and-gain) in `sdsound-domain`. Each source has independent volume and mute controls, validated linear gain and deterministic transitions measured in output frames.

SDS-04 completes the Phase II implementation with an [experimental two-source mixer](../architecture/AUDIO.md#experimental-two-source-mixer). [ADR 0004](../architecture/decisions/0004-experimental-mixing-policy.md) records the fixed per-source headroom and final peak protection.

**Phase II checkpoint A** covers the Domain library through the caller's output slice. [Synthetic tests](TESTING.md#two-source-mixer) verify independent controls, partial inputs, strict output validation and deterministic mixing across blocks. Application, session management, engine integration, buffering, clock synchronization, device playback and networking remain planned.

The first end-to-end goal is to hear two independently controlled remote sources and local playback through one pair of headphones. The receiver owns the output. Each sender controls what it shares. The [architecture](../architecture/ARCHITECTURE.md) defines dependency direction and the [design](../product/DESIGN.md) defines the user experience.

## Milestones

The broader portable core milestone is still in progress. Record results and unresolved limits before advancing claims about support.

| Stage | Work | Evidence of completion |
| --- | --- | --- |
| 1. Portable core | Extend the domain library and add the application package, a simulated output clock and two synthetic inputs. | Independent volume, mute, removal, silence, clipping protection and clock drift pass deterministic tests without devices. Verify the [dependency rules](../architecture/ARCHITECTURE.md#dependency-rules). |
| 2. Desktop interaction | Add the GPUI presentation package and desktop entry point. Exercise listening and sharing flows with clearly identified test inputs. | Both themes and font roles work. Keyboard operation and narrow windows preserve consent, status and stop actions. Muting one input leaves the other unchanged. |
| 3. Platform feasibility | Test one Windows capture path and one output through Infrastructure. Recheck mobile restrictions against the target OS and SDK. | Record receiving, sharing and isolation separately. Verify scope, speaker audibility, headphone removal, revocation and recovery. |
| 4. Private local sessions | Connect two local processes using authenticated sessions and synthetic audio. Verify pairing, source approval, transport negotiation and bounded per-source buffers before using real audio. | Unknown or revoked peers cannot start media. Reject stale or malformed packets. Demonstrate stop, expiry, reconnect and cleanup. |
| 5. Hardware trial | Test a sender and wired receiver, then add a second sender and native local sound. Repeat over Wi-Fi and with Bluetooth headphones. | Publish sanitized measurements for each route using the [hardware trial](TESTING.md#hardware-trial). Report failures, resource growth and privacy limits alongside latency. |

## Decisions that depend on measurements

- Start with the [PCM baseline](../architecture/NETWORK.md#first-media-profile). Evaluate a codec only if network or battery results justify its delay and CPU cost.
- Test each [platform role](../architecture/PLATFORMS.md) independently. Without proven isolation, disable private mode. Require disclosure and explicit consent before mirrored playback.
- Revisit the LAN design if it fails the privacy, continuity or latency criteria. Preserve the observed failure and the alternatives evaluated in the decision record.

System-wide drivers, microphone forwarding, cloud relays and background auto-start remain outside this first experiment. Revisit them for a documented use case.
