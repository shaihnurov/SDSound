# Infrastructure layer

Read the [root agreements](../../AGENTS.md) first. This folder reserves the implementations of [application ports](../application/AGENTS.md).

## What belongs here

- `src/platform/<os>/` contains OS-specific capture, playback, permissions and device events. For example, a Windows capture adapter belongs in `src/platform/windows/capture.rs`.
- `src/network/` contains discovery, transport and wire encoding. Keep packet layouts and version handling here. Consult the [network design](../../docs/architecture/NETWORK.md).
- `src/security/` contains identity verification and trust storage adapters. Isolate OS-specific credential access in the corresponding platform module. Follow the [security policy](../../.github/SECURITY.md).

## Boundary check

Depend on application and, where needed, domain. Translate external events and errors at this boundary. Keep consent policy in application and visual state in presentation. Verify resource release after failed startup, disconnect and permission revocation on the affected [platform](../../docs/architecture/PLATFORMS.md).
