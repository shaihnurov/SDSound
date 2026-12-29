# ADR 0003 — Platform Capability Boundaries

## Status

Accepted for the architecture. Platform support remains unverified.

## Context

A device can play an incoming mix even when the OS prohibits sharing another app's audio. A permitted capture can leave the sender's speakers audible. The receiver can also lose its headphones while media is queued. A single platform support flag would hide all three distinctions.

## Decision

Evaluate each capability independently for the current device, OS build, role, source, route and session. Use the [capability matrix](../PLATFORMS.md#capability-matrix) as the evidence record. Evaluate the following questions before starting and whenever conditions change.

| Capability | Question for the active operation |
| --- | --- |
| Reception and playback | Can the receiver render incoming audio alongside local playback? |
| Playback capture | Can the sender obtain eligible playback without reading a microphone or handling screen frames? |
| Capture scope | Can the adapter enforce exactly the approved sources and exclude the SDSound mix? |
| Local playback isolation | Can the sender keep that sound off local outputs while sharing it? |
| Confirmed output routing | Is every actual playback destination still the one the listener approved? |
| OS permissions | Are the grants required by this role still valid? |
| Explicit user consent | Did the users approve this source, receiver, scope, session and playback mode? |
| Local network access | Can the peers communicate in both directions under current network policy? |
| Background operation | Can the operation continue in the current app, lock and power state? |
| Permission revocation | Can the operation detect withdrawal, stop and invalidate pending media? |
| Route change detection | Can the adapter detect a change before sound escapes to an unconfirmed output? |
| Recovery after interruptions | Can it recheck the route, permissions and session before playing fresh audio? |

Receiving requires no capture grant. Sharing requires an authorized capture scope. Private sharing also requires proven local isolation. If sound may remain audible on the sender, offer mirrored playback only after explaining who may hear it and obtaining explicit consent. Never switch modes automatically. Both modes require a confirmed receiver output.

An unavailable or unknown prerequisite disables the affected operation. A restriction narrows what can be offered for approval. Never widen a grant to work around a limit. On withdrawal, end the affected session, cancel pending starts, discard queued media and reject late blocks. Follow the [stop and recovery rules](../PLATFORMS.md#adapter-acceptance).

Keep the [existing dependency direction](../ARCHITECTURE.md#dependency-rules).

- Domain owns audio invariants and mixing independently of operating systems, permissions, devices and UI frameworks.
- Application owns capability-dependent use cases and ports. It decides when listening, sharing and resumption are allowed.
- Infrastructure adapters implement OS audio, permission requests, route observation and lifecycle handling. They report actual state and enforce stops at the device boundary.
- Presentation shows available roles, actual scope, route, limitations and stop actions through Application. Desktop wires the adapters and UI.

## Alternatives considered

One supported flag per OS would rule out useful receivers or overpromise private sharing. Treating successful capture as proof of isolation would expose local sound. Passing platform handles to use cases would couple policy tests to a specific SDK.

## Consequences

Some devices may only receive. Some routes may be unsuitable even for receiving. The same device may need a new decision after an interruption. Neither the portable interfaces nor a choice between direct WASAPI and a Rust audio library is settled here.

## Verification requirements

Review dependencies against ADR 0002. Future use case tests must vary one capability at a time, including revocation during startup, loss of a single source and loss of the shared output. Verify the [hardware scenarios](../PLATFORMS.md#hardware-validation) first on Windows. Record each tested combination and its failures separately before claiming support.

## References

- [ADR 0002 — Workspace and Layer Boundaries](0002-workspace-and-layer-boundaries.md)
- [Platform feasibility and primary sources](../PLATFORMS.md)
- [Pairing and access](../../../.github/SECURITY.md#pairing-and-access)
- [Deterministic cases](../../development/TESTING.md#deterministic-cases)
