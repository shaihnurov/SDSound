# Audio pipeline

## Capture and playback

- Capture only the scope approved on the sender. Distinguish an isolated route from a copy that remains audible locally. Never capture the receiver's combined output. For the first prototype a device has one role per session.
- A frame contains one sample for each channel at one instant. Carry the sample rate, channel layout, frame count and format together. Validate sizes before reading samples.
- Accept the native device format. A worker converts it to the [negotiated media format](NETWORK.md#first-media-profile). Never assume a device callback contains exactly one packet.
- On the receiver, prepare each stream for the output device's rate and channel layout. Use floating-point samples internally for mixing. Replace non-finite input samples with silence before summing. Apply per-source gain with short ramps, sum with headroom and limit peaks before final conversion.
- Mix only remote sources in SDSound. Leave local playback on the OS path. Verify that opening the output preserves other apps' playback.

## Callback rules

The callback must finish within the time represented by its buffer. At 48 kHz, 240 frames allow 5 ms. Budget against the actual frame count on every invocation.

- Allocate and warm up buffers before starting. Use bounded, nonblocking transfers of preallocated blocks. Fix a maximum number of active inputs before starting the mix.
- Keep allocation, deallocation, blocking locks, waiting, async work, file or network I/O, formatting and logging off the callback path. Watch for hidden work in `Drop`, including releasing the last `Arc`.
- Limit work to the requested frames and active inputs. On underrun, fill only the missing region with silence. Always initialize the full output. Publish counters for a worker to read later.
- When capture storage fills, record a discontinuity and drop a block without waiting. Have the consumer discard expired blocks before transmission. Never let a backlog grow into a delayed replay.

See the [real-time callback guidance](https://portaudio.com/docs/v19-doxydocs/writing_a_callback.html) for the scheduling risks.

## Timing across devices

Use the receiver's output clock as the reference. Each source has its own sample clock, sequence history, jitter buffer and resampler.

1. Use source frame positions to place blocks on that stream's timeline. Map the first position to a local playback deadline. Never subtract wall clocks from different devices.
2. Start experiments with 10 ms of buffered audio per source. Increase the target gradually for jitter, cap it at 30 ms for the first trial and reduce it after stability returns. Record the actual target alongside latency.
3. Correct sustained clock drift with small, bounded resampling adjustments based on filtered buffer occupancy. Avoid following individual arrival times.
4. Drop duplicates and late blocks. On a gap, fade that input to silence and recover smoothly. On a large discontinuity, reset only that stream and refill with fresh audio.

On stop, invalidate queued blocks first. Stop device callbacks, wait for in-flight work to finish off the audio thread, then release buffers and handles.
