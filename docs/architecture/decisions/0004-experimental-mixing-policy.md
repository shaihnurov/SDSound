# ADR 0004 — Experimental Mixing Policy

## Status

Experimental

## Context

The first portable mixer combines up to two independent sources. A listener changing one source's volume or losing its stream should hear the other at the same level. Two full-scale signals can coincide, and an unavailable frame or invalid sample must never silence healthy audio. The initial experiment needs a predictable result that can be checked without devices or a running audio engine.

## Decision

Use the stateless [Domain mixer](../../../crates/domain/src/audio/mixer.rs) with two optional inputs and caller-owned interleaved `f32` slices. The caller aligns rate, layout and timing. Session membership, identity checks and permission decisions stay outside Domain.

1. Validate the output against the nonempty `BlockDimensions` before reading inputs or advancing states. On a length error, silence the whole supplied slice and return the existing `FormatError`. Otherwise overwrite every sample.
2. Advance each connected source's [linear gain transition](../AUDIO.md#gain-transitions) once per output frame. Use the resulting gain for every channel, including during a mute fade. A disconnected source has no state to advance.
3. Use only complete input frames up to the request. Empty, short or incomplete input contributes silence for every missing frame while its gain keeps advancing. Leave excess samples unread with the caller.
4. Replace NaN and either infinity with zero for that sample alone. For each channel compute `clamp(0.5 * gain_a * a + 0.5 * gain_b * b, -1.0, 1.0)`. Use `f64` intermediates and return `f32`. Preserve finite inputs through summation so opposite contributions can cancel before final peak protection.
5. Keep the path deterministic, safe and nonblocking. Use constant extra space and bound work by output frames × channels, or by the supplied output length on error. Keep allocation, deallocation, queues, locks, I/O, logging and OS calls off this path.

Fixed headroom gives each source half the available peak amplitude. Two in-range signals at unity fit even when their peaks align. No source needs to inspect its peer's level, availability or mute state to determine its own contribution.

## Alternatives considered

| Policy | Trade-off |
| --- | --- |
| Automatic normalization by active source count | Restores full level for a lone source. Connecting, muting or losing its peer can change that level abruptly. |
| Saturating addition at full gain | Keeps a lone source at full amplitude. Coincident peaks clip even for ordinary in-range inputs, and saturating individual contributions would also lose cancellation. |
| Dynamic limiting | Can retain more level between peaks. Attack, release and possible lookahead introduce state, couple source levels and may add delay. |

## Consequences

A single source still has the `0.5` coefficient. Muting, disconnecting or starving one input never boosts its peer. Out-of-range finite signals can still clip at the final sum. This simple policy makes the result reproducible across block boundaries without a level detector or a shared gain envelope.

Revisit the coefficient and peak protection if hardware listening tests expose insufficient level or objectionable clipping, if measured callback cost exceeds the available budget, or before supporting more than two simultaneous sources. No listening quality, latency or performance result is implied.

## Verification requirements

Run the [mixer acceptance cases](../../development/TESTING.md#two-source-mixer) on the development toolchain, in release mode and on the portable MSRV. Verify independent ramps across blocks, channel order, cancellation, finite bounded output, underruns and full output initialization on success and failure. Review the [callback rules](../AUDIO.md#callback-rules) separately from future hardware measurements.

## References

- [Audio mixer and buffer contracts](../AUDIO.md#experimental-two-source-mixer)
- [Public API integration tests](../../../crates/domain/tests/mixing.rs)
- [ADR 0002 — Workspace and Layer Boundaries](0002-workspace-and-layer-boundaries.md)
- [Hardware trial](../../development/TESTING.md#hardware-trial)
