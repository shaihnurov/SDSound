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

Start with the LAN design. It lets us test mixing independently of headset firmware and keep audio on the user's own network. The choice is provisional until the [hardware tests](../development/TESTING.md#hardware-trial) establish latency, routing privacy and resource use.

## Platform capabilities

[ADR 0003](decisions/0003-platform-capability-boundaries.md) separates receiving, capture scope, sender isolation and confirmed receiver output. Application checks the prerequisites for each operation using state reported by Infrastructure. Presentation must explain restrictions and distinguish private sharing from explicitly approved mirroring. A receiver can work without permission to capture playback.

Use the [capability matrix](PLATFORMS.md#capability-matrix) for platform evidence and the [hardware scenarios](PLATFORMS.md#hardware-validation) to verify each route. Windows is the first integration target. API availability alone establishes no support claim.

## Dependency rules

Use Clean Architecture. In the [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html), give each layer its own package so Cargo can enforce dependency boundaries. Only `sdsound-domain` exists so far. The other layer directories contain instructions only. Add manifests, entry points and feature modules during implementation as each package gets a real responsibility.

See [ADR 0001](decisions/0001-rust-toolchain-and-msrv.md) for the development toolchain and portable core MSRV. [ADR 0002](decisions/0002-workspace-and-layer-boundaries.md) explains the workspace layout, dependency direction and manual dependency injection at desktop startup.

| Layer and local guide | Responsibility | Allowed direct SDSound dependencies |
| --- | --- | --- |
| [Domain](../../crates/domain/AGENTS.md) | Audio math, mixing, source invariants and state transitions | None |
| [Application](../../crates/application/AGENTS.md) | Listening and sharing use cases, consent, orchestration, port traits and portable state | Domain |
| [Infrastructure](../../crates/infrastructure/AGENTS.md) | OS audio, discovery, transport, identity and storage adapters | Application, domain |
| [Presentation](../../crates/presentation/AGENTS.md) | GPUI screens, components, view state and themes | Application |
| [Desktop executable](../../apps/desktop/AGENTS.md) | Platform startup, wiring, window lifetime and shutdown | Application, infrastructure, presentation |

Arrows show compile-time dependencies. A runtime event can travel in the opposite direction through an application port.

```mermaid
flowchart LR
    Desktop["apps/desktop"] --> UI["crates/presentation"]
    Desktop --> Infra["crates/infrastructure"]
    Desktop --> App["crates/application"]
    UI --> App
    Infra --> App
    Infra --> Domain["crates/domain"]
    App --> Domain
```

Keep infrastructure and presentation independent. If a use case needs a new external capability, define the smallest useful port in application, implement it in infrastructure and wire it at startup. A new domain rule should be testable without GPUI, a network or an audio device.

### Architecture enforcement

[ADR 0002](decisions/0002-workspace-and-layer-boundaries.md) defines the permitted relationships. The [architecture checker](../../scripts/check-architecture.ps1) matches Cargo workspace member IDs to packages and verifies each member's name and manifest location. It checks every direct declaration, including development, build, optional and target-specific dependencies, even when the current build leaves them inactive.

The checker also follows each member's resolved direct dependencies by exact Cargo package ID. A [Cargo patch](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#the-patch-section) in the workspace manifest or `.cargo/config.toml` can select a local package even when the declaration still names a registry or Git source.

Every direct local dependency must match a registered SDSound member by name and normalized manifest location and follow the direction in the table above. This applies to explicit `path` declarations and to resolved packages with a `null` source. A rename, workspace exclusion or path outside the repository grants no exception.

The rule covers direct dependencies of workspace members. For example, if Domain depends on an external package and only that package depends on a local helper, the helper is a transitive dependency of Domain and falls outside this check. Registry and Git dependencies require separate approval and cannot substitute for an SDSound layer.

The [ARCH checks](../development/TESTING.md#layer-checks) enforce package boundaries. They cannot establish whether a module belongs in its layer, a member inherits the workspace lints, or desktop startup wires the correct adapters. Review those decisions alongside the code.

## File placement

Choose the layer by responsibility, then the feature within it. These are example future paths. Create directories only when they have content.

| Change | Example path |
| --- | --- |
| Bound the gain of one source | `crates/domain/src/audio/gain.rs` |
| Apply a mute request to an active source | `crates/application/src/listening/set_source_mute.rs` |
| Define the capability to select an output | `crates/application/src/ports/audio_output.rs` |
| Open an OS capture device | `crates/infrastructure/src/platform/windows/capture.rs` |
| Encode a media packet | `crates/infrastructure/src/network/packet.rs` |
| Render a reusable source control | `crates/presentation/src/components/source_row.rs` |
| Define font roles for both themes | `crates/presentation/src/theme/typography.rs` |
| Connect concrete adapters to use cases | `apps/desktop/src/bootstrap.rs` |

Keep unit tests beside the implementation and package-level integration tests under that package's `tests/`. Put tests that assemble the entire desktop stack in `apps/desktop/tests/`. See the [coding conventions](../development/CODING.md) for module layout.

## Example change across layers

When a listener mutes the laptop, the source row sends its identifier and desired mute state to application. The use case checks that this source belongs to the active session. Domain retains the previous gain and sets that source's effective gain to zero. The audio path applies the change at a block boundary. Presentation displays the confirmed state. The stream stays connected and other inputs keep playing.

## Runtime audio path

Audio moves from capture into a bounded queue, through a network worker and into a separate playback buffer per source. The output clock drives the mixer. Keep discovery, authentication, UI updates and cleanup away from the audio callbacks.

See the [implementation plan](../development/PLAN.md) for milestones and evidence required before shipping.
