# Audio pipeline

## Audio formats and units

The [domain audio module](../../crates/domain/src/audio.rs) uses interleaved `f32` samples internally. A **sample** is one value for one channel. A **frame** holds one sample per channel at the same instant. Interleaving places all samples of one frame together before the next frame starts.

[`AudioFormat`](../../crates/domain/src/audio/format.rs) requires a positive sample rate in hertz (frames per second) and a positive channel count. The count gives the number of samples per frame. The channel layout specifies their meaning and order separately. For example, stereo with an agreed left-then-right order stores `L0, R0, L1, R1`. Native device formats and the [proposed network PCM encoding](NETWORK.md#first-media-profile) have their own representations.

### Checked block dimensions

`FrameCount` and `SampleCount` are distinct lengths. Both can represent zero. The [`sample_count` function](../../crates/domain/src/lib.rs) multiplies frames by channels and returns `Some(0)` for zero frames. It returns `None` only if the product exceeds `usize::MAX`.

`AudioFormat::block_dimensions` requires at least one frame. It checks the sample count first, then multiplies by `size_of::<f32>()` with a separate overflow check. Only then does it return `BlockDimensions`. A byte count that fits in `usize` can still exceed Rust's `isize::MAX` allocation limit or available memory. These calculations allocate no sample storage.

Use `BlockDimensions::validate_sample_count` whenever a slice must match a block exactly. A partial final frame gives `FormatError::IncompleteFrame`. Too few or too many whole frames, including an empty slice, give `FormatError::SampleCountMismatch`. The [mixer](#input-and-output-buffers) requires this exact match for output and accepts partial availability on each input.

For example, a 240-frame stereo block at 48,000 Hz has the following dimensions. The format and block size can vary.

| Quantity | Calculation | Result |
| --- | --- | --- |
| Duration | 240 frames ÷ 48,000 frames per second | 5 ms |
| Samples | 240 frames × 2 channels | 480 samples |
| Internal storage | 480 samples × 4 bytes per `f32` | 1,920 bytes |

## Source state and gain

[`Gain`](../../crates/domain/src/audio/gain.rs) is a linear `f32` amplitude multiplier. `Gain::new` accepts the inclusive range from `0.0` (silence) to `1.0` (unity). It rejects negative values, amplification, NaN and both infinities without clamping. The mixer reserves headroom separately from the listener's gain.

Each [`SourceState`](../../crates/domain/src/session/source.rs) has a stable, session-local `SourceId` and starts unmuted at an explicit initial gain. The **configured gain** is the listener's selection. The **effective gain** is the current multiplier. Its target is silence while muted and the configured gain otherwise. Changing or advancing one source leaves all other sources and their transitions untouched.

### Gain transitions

Supply a positive `FrameCount` when creating a source. Each new target starts a linear ramp from the current effective gain over that many output frames. Call `advance_frame` once per output frame and use its result for every channel of that frame. Keep the same state across blocks. Reading `effective_gain` advances nothing.

For a ramp of `N` frames, frame `k` covers the fraction `k / N` of the change, starting at `k = 1`. Integer progress and fixed endpoints avoid cumulative rounding drift. Adjacent frames can round to the same `f32`. Frame `N` returns the exact target and the gain then stays there. A one-frame ramp reaches its target on the next call. An unchanged target preserves progress.

Over four frames, unity to silence gives `0.75, 0.50, 0.25, 0.0`. Silence to unity gives `0.25, 0.50, 0.75, 1.0`. At 48,000 Hz, 240 frames take 5 ms. This duration is an experimental reference. No optimum has been measured.

### Mute and volume changes

- `set_muted(true)` saves the configured gain, marks the source muted immediately and fades toward silence. The stream stays connected.
- `set_muted(false)` restores the saved selection from the current effective gain, even during a fade. A configured gain of zero is distinct from mute and stays silent on unmute.
- `set_gain` with a different value clears mute and ramps directly to the new selection. Resubmitting the configured gain or the current mute state leaves both mute and progress unchanged.

For example, mute a source set to `0.70` and let it reach silence. Selecting `0.30` unmutes it. A four-frame ramp then produces `0.075, 0.15, 0.225, 0.30` without restoring `0.70` first.

Mute controls listening only. Stopping capture or transmission, revoking permission and invalidating a session must never wait for a fade.

## Experimental two-source mixer

[`sdsound_domain::audio::mix`](../../crates/domain/src/audio/mixer.rs) renders one block from zero, one or two sources into the caller's interleaved `f32` slice. The caller supplies a nonempty `BlockDimensions` and aligns the inputs in time, sample rate and channel order. The mixer holds no state between calls. Keep the same `SourceState` for each connected source across blocks.

### Input and output buffers

The mixer validates the output length before reading input or advancing either source. On failure it fills the entire supplied output with silence and returns the [exact length error](#checked-block-dimensions). On success it overwrites every sample, including when both inputs are absent.

| Input slot | Contribution | Gain progression |
| --- | --- | --- |
| `None` | Disconnected, always silent | No state accessed |
| `Some((state, &[]))` | Connected, temporarily silent | One step per output frame |
| Short or partial input | Use all complete frames, then silence in every channel. Ignore a trailing partial frame. | One step per output frame, including missing frames |
| Complete or oversized input | Use exactly the requested frames. Leave the suffix with the caller. | One step per requested frame |

For each connected input, the consumed prefix after success is `min(input.len() / channels, block.frames().0)` complete frames. Multiply by `channels` for the sample offset. For example, a two-frame stereo request uses the first four of six samples. The caller can supply the last two on the next call. The mixer never scans, copies or queues the unused tail.

### Mixing policy

The mixer calls `SourceState::advance_frame()` once per connected source per output frame. Its returned effective gain applies to every channel of that frame. A mute request starts a fade. Checking `is_muted()` to skip audio would cut that fade short. An invalid sample or underrun leaves both gain timelines running.

For each channel, replace only missing samples, NaN and either infinity with zero before arithmetic. Apply [ADR 0004](decisions/0004-experimental-mixing-policy.md) to the resulting samples `a` and `b`.

```text
output = clamp(0.5 * gain_a * a + 0.5 * gain_b * b, -1.0, 1.0)
```

Each source keeps its factor of `0.5` regardless of the other source's presence, volume or data. Finite samples can exceed the nominal range and cancel before peak protection. Each weighted magnitude is at most half of `f32::MAX`. Products and the sum use `f64` so even half a subnormal `f32` can contribute. Only the sum is clamped and converted to `f32`. The result is finite and in `[-1.0, 1.0]` for every input bit pattern.

With both gains at unity, the [synthetic tests](../../crates/domain/tests/mixing.rs) exercise these examples.

| A | B | Output |
| --- | --- | --- |
| 1.0 | 1.0 | 1.0 |
| 1.0 | 0.0 | 0.5 |
| 1.0 | -1.0 | 0.0 |
| 0.8 | 0.4 | Approximately 0.6 |
| 2.0 | -1.0 | 0.5 |
| NaN | 1.0 | 0.5 |

For a single constant input of `1.0` fading from unity to silence over four frames, the outputs are `0.375, 0.25, 0.125, 0.0`. Splitting the request into two blocks of two frames preserves the same sequence.

The safe Rust path takes constant auxiliary space and work proportional to frames × channels. On error, clearing costs only the supplied slice length. It performs no allocation, deallocation, blocking, synchronization, logging, I/O or clock reads. These are properties of the implementation. Callback timing and device behavior remain unmeasured.

## Capture and playback

Engine integration, capture, conversion and playback are planned.

- Capture only the scope approved on the sender. Distinguish an isolated route from a copy that remains audible locally. Never capture the receiver's combined output. For the first prototype a device has one role per session.
- Carry the format, channel layout and frame count together. Validate sizes before reading samples.
- Accept the native device format. A worker converts it to the [negotiated media format](NETWORK.md#first-media-profile). Never assume a device callback contains exactly one packet.
- On the receiver, align each stream to the output clock, rate and channel layout before calling the [mixer](#experimental-two-source-mixer). Convert the resulting samples to the device format afterward.
- Mix only remote sources in SDSound. Leave local playback on the OS path. Verify that opening the output preserves other apps' playback.

## Callback rules

The callback must finish within the time represented by its buffer. At 48 kHz, 240 frames allow 5 ms. Budget against the actual frame count on every invocation.

- Allocate and warm up buffers before starting. Use bounded, nonblocking transfers of preallocated blocks. Fix a maximum number of active inputs before starting the mix.
- Keep allocation, deallocation, blocking locks, waiting, async work, file or network I/O, formatting and logging off the callback path. Watch for hidden work in `Drop`, including releasing the last `Arc`.
- Limit work to the requested frames and active inputs. On underrun, fill only the missing region with silence. Always initialize the full output. Publish counters for a worker to read later.
- When capture storage fills, record a discontinuity and drop a block without waiting. Have the consumer discard expired blocks before transmission. Never let a backlog grow into a delayed replay.

See the [real-time callback guidance](https://portaudio.com/docs/v19-doxydocs/writing_a_callback.html) for the scheduling risks.

## Timing across devices

`SourceFramePosition` indexes frames on one source's timeline. The caller must keep positions from different sources separate. `OutputFramePosition` indexes frames on the receiver's output timeline. Both are zero-based `u64` indices, distinct from each other and from a frame count. Equal indices on two timelines need not refer to the same instant.

Timeline mapping, buffering and clock synchronization are planned. Use the receiver's output clock as the reference. Each source will have its own sample clock, sequence history, jitter buffer and resampler.

1. Use source frame positions to place blocks on that stream's timeline. Map the first position to a local playback deadline. Never subtract wall clocks from different devices.
2. Start experiments with 10 ms of buffered audio per source. Increase the target gradually for jitter, cap it at 30 ms for the first trial and reduce it after stability returns. Record the actual target alongside latency.
3. Correct sustained clock drift with small, bounded resampling adjustments based on filtered buffer occupancy. Avoid following individual arrival times.
4. Drop duplicates and late blocks. On a gap, fade that input to silence and recover smoothly. On a large discontinuity, reset only that stream and refill with fresh audio.

On stop, invalidate queued blocks first. Stop device callbacks, wait for in-flight work to finish off the audio thread, then release buffers and handles.
