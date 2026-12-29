# Rust conventions

## Toolchain and formatting

- Use stable Rust. Start new crates on edition 2024. Respect the edition and minimum Rust version declared in the workspace manifest. Follow the toolchain file when one is present. Propose compatibility changes separately.
- Follow the [Rust Style Guide](https://doc.rust-lang.org/style-guide/). Let `rustfmt` handle wrapping, indentation and trailing commas. Keep each attribute on its own line below the documentation.
- Use English for identifiers, comments, documentation and commit messages. Use `snake_case` for modules, files, functions and bindings, `UpperCamelCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants and statics.
- Name quantities by unit where the type is ambiguous. For example, distinguish `frames`, `samples` and `sample_rate_hz`. Use `Duration` for time intervals.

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
- Check sizes, arithmetic and conversions at input boundaries. Avoid unchecked indexing, `unwrap()`, `expect()` and panics on runtime input. A test may fail loudly. Explain any invariant that makes a production assertion necessary.
- Prefer safe Rust. Isolate unavoidable `unsafe` in a small wrapper, document caller obligations on unsafe APIs and justify each unsafe operation with an adjacent `// SAFETY:` comment. Keep panics from crossing foreign boundaries.

## Concurrency and performance

- Give each resource a clear owner. Make cancellation explicit, stop callbacks before freeing their state and join workers off the audio thread. Handle partial startup and repeated shutdown.
- Bound queues and retries. Specify what happens on saturation, timeout and disconnect. Apply the [audio callback rules](../architecture/AUDIO.md#callback-rules) to every function called from a callback, including destructors.
- Measure a release build before and after an optimization. Keep the simpler solution when the gain is within measurement noise. Account for memory, battery and binary size as well as throughput.
- Cover changed behavior and regressions with deterministic tests. Fix warnings at the source. Scope any necessary lint exception to the affected item and explain it. See [verification](TESTING.md#rust-checks) for commands.
