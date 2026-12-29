# Rust conventions

## Toolchain and formatting

- Use [Rust 1.101.0](../../rust-toolchain.toml) with rustfmt and Clippy for development. Use edition 2024 and keep the portable core compatible with Rust 1.85.0. Propose compatibility changes separately under [ADR 0001](../architecture/decisions/0001-rust-toolchain-and-msrv.md).
- Follow the [Rust Style Guide](https://doc.rust-lang.org/style-guide/). Let [rustfmt](../../rustfmt.toml) handle wrapping, indentation and trailing commas using the 2024 language and style editions, a maximum width of 100 columns and four spaces per indent. Keep each attribute on its own line below the documentation.
- Use English for identifiers, comments, documentation and commit messages. Use `snake_case` for modules, files, functions and bindings, `UpperCamelCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants and statics.
- Name quantities by unit where the type is ambiguous. For example, distinguish `frames`, `samples` and `sample_rate_hz`. Use `Duration` for time intervals.

## Workspace lints

- Inherit the [workspace lints](../../Cargo.toml) with `workspace = true` under `[lints]` in each member manifest. Rust forbids `unsafe_code` and denies `unsafe_op_in_unsafe_fn` and `unused_must_use`. Clippy reads the minimum supported Rust version (MSRV) from the package's `rust-version`.
- Clippy warns on `all` at priority `-1` so individual rules take precedence. It also warns on `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented` and `dbg_macro`. The [required Clippy check](TESTING.md#rust-checks) treats warnings as errors with `-D warnings`.
- The [test exceptions](../../clippy.toml) allow `unwrap()`, `expect()` and `panic!()` in test functions and `#[cfg(test)]` code.
- Clippy's default exceptions for [`unwrap()`](https://doc.rust-lang.org/clippy/lint_configuration.html#allow-unwrap-in-consts) and [`expect()`](https://doc.rust-lang.org/clippy/lint_configuration.html#allow-expect-in-consts) apply to expressions that Rust must evaluate at compile time, such as a `const` initializer. A failed `unwrap()` there is a compilation error. A `const fn` can also be called at runtime.
- In production runtime code, `unwrap_used`, `expect_used` and `panic` still apply. Validate runtime input explicitly and return recoverable errors. Never use panics for control flow in audio callbacks.

## Modules and interfaces

- Choose the [owning layer](../architecture/ARCHITECTURE.md#dependency-rules) before naming a file. Read its local `AGENTS.md`. Group work by capability within that layer. Keep `lib.rs` focused on module declarations and the public API.
- Use `src/audio.rs` with `src/audio/mixer.rs` for a module with children. Avoid parallel `audio.rs` and `audio/mod.rs` roots. Give helpers a home beside the behavior that uses them. Avoid generic `utils`, `helpers` or `common` folders.

- Give a module one responsibility. Keep a type, its implementations, small helpers and unit tests together. Split by behavior when responsibilities diverge.
- Default to private items and fields. Expose the smallest useful interface with `pub(super)`, `pub(crate)` or `pub`. Validate invariants in constructors.
- Prefer functions and concrete types for local logic. Use traits at boundaries with interchangeable implementations, such as a device adapter and its test double. Pass dependencies explicitly.
- Model mutually exclusive states with an enum. Use newtypes when mixing up two identifiers or units would compile and cause a bug. Prefer standard types such as `NonZeroUsize` where they express the constraint.
- Keep OS handles, platform errors and conditional compilation in adapters. The portable core should run in tests without a Bluetooth radio, audio driver or UI.

## English summary comments

Document every hand-written type and member, including private fields, enum variants, constants, associated items, methods and trait implementations. Cover functions, modules and crates too. Describe the behavior specific to each implementation. Use descriptive test names and document reusable test helpers.

Put `// <summary>` and `// </summary>` on separate lines around one concise English [Rust doc comment](https://doc.rust-lang.org/reference/comments.html#doc-comments). Omit the final period in the summary. Use `///` for the item below or `//!` for the enclosing crate or module. The two markers are ordinary comments so the summary text becomes the first paragraph in [rustdoc](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html).

```rust
// <summary>
//! Calculates buffer sizes for interleaved audio
// </summary>

use std::num::NonZeroUsize;

// <summary>
/// Returns the number of samples needed to hold complete audio frames
// </summary>
///
/// Each frame contains one sample per channel. Returns `None` on overflow.
#[must_use]
pub fn sample_count(frames: usize, channels: NonZeroUsize) -> Option<usize> {
    frames.checked_mul(channels.get())
}
```

After the summary, document units, ownership, side effects and thread restrictions where relevant. Include `# Errors`, `# Panics`, `# Safety` and runnable `# Examples` sections when applicable. Use ordinary `//` comments inside functions to explain a constraint or a surprising choice. Keep comments current when behavior changes.

## Ownership and failures

- Borrow slices and strings when ownership stays with the caller. Transfer ownership explicitly. Use `Arc` only for shared ownership and explain necessary copies in hot paths.
- Use `Option` for expected absence and `Result` for recoverable failures. Propagate errors with `?`. Preserve causes and provide enough context for callers to distinguish denial, disconnect and unsupported capability.
- Validate sizes and conversions. Use checked arithmetic at external input boundaries and in real-time audio calculations. Handle overflow explicitly, as in `frames.checked_mul(channels.get())`. Release overflow checks can add runtime cost and panic on overflow. They are a safeguard against bugs. Never rely on a panic to handle invalid input.
- Avoid unchecked indexing, `unwrap()`, `expect()` and panics on runtime input. Explain any invariant that makes a production assertion necessary.
- Domain and the future Application layer must contain only safe Rust. An Infrastructure adapter that needs unsafe FFI requires a [separately reviewed lint policy](../architecture/decisions/0002-workspace-and-layer-boundaries.md). Isolate unsafe operations in small wrappers, document caller obligations and justify each operation with an adjacent `// SAFETY:` comment. Keep panics from crossing foreign boundaries.

## Concurrency and performance

- Give each resource a clear owner. Make cancellation explicit, stop callbacks before freeing their state and join workers off the audio thread. Handle partial startup and repeated shutdown.
- Bound queues and retries. Specify what happens on saturation, timeout and disconnect. Apply the [audio callback rules](../architecture/AUDIO.md#callback-rules) to every function called from a callback, including destructors.
- Measure a release build before and after an optimization. Keep the simpler solution when the gain is within measurement noise. Account for memory, battery and binary size as well as throughput.
- Cover changed behavior and regressions with deterministic tests. Fix warnings at the source. Scope any necessary lint exception to the affected item and explain it. See [verification](TESTING.md#rust-checks) for commands.
