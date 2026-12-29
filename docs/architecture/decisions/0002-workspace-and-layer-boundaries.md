# ADR 0002 — Workspace and Layer Boundaries

## Status

Accepted

## Context

Audio rules and use cases need deterministic tests without devices, networking or a UI event loop. Platform APIs and GPUI evolve independently of those rules. Package boundaries make the direction of dependencies visible in Cargo.

## Decision

Use a [virtual Cargo workspace](../../../Cargo.toml) with one package per layer. Add a member only when it has work to do. Today [sdsound-domain](../../../crates/domain/Cargo.toml) is the sole member. It implements checked sample counting and has no dependencies. The other four packages are planned.

Follow Clean Architecture. Compile-time dependencies point inward. The [dependency rules](../ARCHITECTURE.md#dependency-rules) allow seven direct relationships between SDSound packages.

| Layer | Responsibility | May depend directly on |
| --- | --- | --- |
| Domain | Own audio math, mixing rules and invariants independently of devices and frameworks. | None |
| Application | Orchestrate listening and sharing use cases and define ports for external capabilities. | Domain |
| Infrastructure | Implement ports with OS audio, networking, identity and storage adapters. | Application, Domain |
| Presentation | Render GPUI views and translate user actions into use case requests. | Application |
| Desktop | Own startup, composition, window lifetime and shutdown. | Application, Infrastructure, Presentation |

Keep GPUI in Presentation and desktop startup. Desktop is the composition root. Use manual dependency injection there to construct concrete adapters, pass them to use cases through Application ports and connect the UI. Presentation and Infrastructure remain independent.

Members inherit the [workspace lints](../../development/CODING.md#workspace-lints) through `[lints]` with `workspace = true`. Domain and future Application forbid their own unsafe code. An Infrastructure adapter needing unsafe FFI requires a separate lint policy and review before introduction. Keep the portable policy intact.

## Alternatives considered

A single package would simplify initial setup but leave more boundaries to code review. Creating all five packages now would add empty targets and manifests before their interfaces are known. A dependency injection framework would add a dependency for wiring that startup code can express directly.

## Consequences

The portable core can run against test doubles. Each new member requires explicit wiring and dependency review. Cargo enforces declared dependencies, but an incorrect declaration can still compile.

## Verification requirements

Follow the [layer checks](../../development/TESTING.md#layer-checks). Compare direct project dependencies from `cargo metadata` with the table, including build, test and target-specific entries. Check lint inheritance for each new member. Future automated enforcement should use the same metadata and allowed relationships.

## References

- [Cargo workspaces and lint inheritance](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-lints-table)
- [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)
- [ADR 0001 — Rust Toolchain and MSRV](0001-rust-toolchain-and-msrv.md)
