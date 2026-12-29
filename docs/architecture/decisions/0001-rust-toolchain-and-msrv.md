# ADR 0001 — Rust Toolchain and MSRV

## Status

Accepted

## Context

Contributors need consistent formatting, diagnostics and build results. The portable core also needs to build with the oldest compiler we support. These versions serve different purposes and can change independently.

## Decision

- Pin development to Rust 1.101.0 in [rust-toolchain.toml](../../../rust-toolchain.toml). Use the minimal rustup profile with rustfmt and Clippy. Use this toolchain for formatting, linting, documentation and release checks.
- Use Rust edition 2024. Set Cargo resolver 3 explicitly in the [virtual workspace](../../../Cargo.toml) so dependency resolution prefers versions compatible with the declared Rust version.
- Set the portable core minimum supported Rust version (MSRV) to 1.85.0, the first stable release with edition 2024. Domain inherits `rust-version` from the workspace. Application will inherit it when added.
- Determine the desktop MSRV during GPUI integration using the requirements of GPUI and the platform adapters. Review any change to the portable core MSRV separately.

## Alternatives considered

A floating `stable` toolchain can give contributors different formatting and lint results depending on when they last updated. Using the development compiler as the minimum would raise the compatibility requirement on every tooling upgrade. Using only the minimum compiler would delay access to newer diagnostics.

## Consequences

The pin makes tool changes reviewable. Contributors need two toolchains to verify compatibility. A successful build on 1.101.0 can still use APIs unavailable on 1.85.0.

## Verification requirements

Run the [Rust checks](../../development/TESTING.md#rust-checks) on the pinned version and explicitly check all targets and run tests for each portable package on 1.85.0. Use the same lockfile for both.

To upgrade, review the candidate release notes and component availability. Update the pin and documented commands together, inspect formatting and lint changes, then repeat development, release and MSRV checks. Record the results and any proposed compatibility change for review.

## References

- [rustup toolchain selection](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file) and [profiles](https://rust-lang.github.io/rustup/concepts/profiles.html)
- [Rust 1.85.0 and Rust 2024](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/)
- [Cargo resolver 3](https://doc.rust-lang.org/edition-guide/rust-2024/cargo-resolver.html) and [package Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html)
- [ADR 0002 — Workspace and Layer Boundaries](0002-workspace-and-layer-boundaries.md)
