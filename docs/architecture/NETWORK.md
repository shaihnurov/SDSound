# Local sessions and media

This is the initial protocol design. No wire version or implementation has shipped.

## Discovery

When the user opens **Share audio**, advertise a temporary service on the chosen local interface using [DNS-SD](https://www.rfc-editor.org/rfc/rfc6763.html) over [mDNS](https://www.rfc-editor.org/rfc/rfc6762.html). Publish only a temporary alias, endpoint and protocol compatibility information. Stop advertising on timeout, cancellation or acceptance by the sender.

The receiver browses when the picker is open. Deduplicate results, expire stale entries and allow manual local address entry when multicast fails. Both paths use the same [pairing checks](../../.github/SECURITY.md#pairing-and-access). Limit connection attempts to the selected local network. Recheck the route after address or interface changes.

## Connection lifecycle

1. The receiver initiates one [QUIC connection](https://www.rfc-editor.org/rfc/rfc9000.html) to each selected sender. Complete mutual authentication and source approval before capture.
2. Use a reliable control stream for bounded, length-prefixed messages. Agree on a protocol version, media format, maximum block size and fresh stream identifier. Reject incompatible versions and unsupported datagrams with an actionable error.
3. Acknowledge the start before sending media. Bind audio to the authenticated connection and active stream identifier. Discard media from any previous session, including after a format change.
4. Send audio using [QUIC DATAGRAM](https://www.rfc-editor.org/rfc/rfc9221.html). A lost block expires at its playback deadline. Preserve transport congestion control and cap queued media time. Drop stale blocks before they enter the transport.
5. On stop, revoke local access immediately and notify the peer. Put a short, bounded expiry on sharing so that a lost connection cannot keep capture running indefinitely. Cancel retries on user stop. Reconnect only while trust, consent and output are still valid.

## First media profile

Begin with uncompressed stereo PCM at 48 kHz, signed 16-bit little-endian samples, left then right. These are prototype settings. Device callbacks may use different formats.

| Quantity | Calculation | Result per source |
| --- | --- | --- |
| Frames per 5 ms | 48,000 × 0.005 | 240 |
| Audio bytes per block | 240 × 2 channels × 2 bytes | 960 |
| Blocks per second | 1,000 / 5 | 200 |
| Payload rate | 960 × 200 × 8 | 1.536 Mbit/s |

Two senders produce 3.072 Mbit/s before headers, encryption and link overhead. Include a stream identifier, sequence number, first-frame position and frame count in each datagram. Validate all fields and the exact payload length before queuing. Bound the reordering window per stream.

Check the current datagram limit including the application header. Negotiate smaller blocks if needed. Avoid IP fragmentation. If no profile fits, stop that source and explain why.

PCM gives a baseline without codec lookahead. Compare [Opus](https://www.rfc-editor.org/rfc/rfc6716.html) on constrained links if packet loss, bandwidth or battery measurements justify encoding. Measure CPU, delay and quality before changing the default.
