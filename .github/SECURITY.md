# Security and privacy

## Reporting a vulnerability

[Report a vulnerability privately on GitHub](https://github.com/shaihnurov/SDSound/security/advisories/new). Include the affected commit or release, platform, impact and minimal steps using synthetic data. Omit real recordings, personal device identifiers, credentials and keys. Keep sensitive details out of public issues and pull requests.

SDSound is in early implementation. There are no supported releases yet. Reports about the design and initial code are welcome.

## Pairing and access

Assume anyone on the local network can advertise a misleading name, observe discovery traffic or send malformed data. A previously approved device can be lost or revoked.

- Pair only after a user action on both devices. Verify each peer's public certificate fingerprint against its own screen, using a QR scan or an in-person comparison. Never put private keys in a QR code. Expire unfinished requests and rate-limit attempts.
- Store private keys in the OS credential store. Pin verified peer identities. Fail closed if a certificate changes, a key is unavailable or trust has been revoked. Require fresh verification before accepting a new identity.
- Require mutual authentication during the [QUIC TLS 1.3 handshake](https://www.rfc-editor.org/rfc/rfc9001.html#section-4.4). Use maintained implementations and their verification APIs. Disable early data because of [replay risk](https://www.rfc-editor.org/rfc/rfc9001.html#section-9.2). Never accept arbitrary certificates, use custom cryptography or fall back to plaintext.
- Authorize a specific source, receiver, capture scope and session. A stored pairing cannot start capture. Only the source user can expand sharing. Show a persistent indicator while sharing is active.
- On withdrawal, end the session, invalidate pending starts and discard queued media. On **Forget device**, also remove saved trust and invalidate resumable sessions for that peer.

## Protect audio and resources

- Keep live audio in bounded memory buffers. No recordings, external relays or telemetry by default. Keep discovery aliases temporary. Encryption still leaves traffic timing and volume observable on the LAN.
- Never send sound to an unconfirmed output. If a route changes, stop remote audio before resuming on any new endpoint. Verify behavior during device loss on each OS. Disclose unavoidable local playback before the source consents.
- Bound messages, active peers, pending handshakes, allocations, retries and decoder work. Validate lengths and version fields before allocating. A malformed stream must not disrupt unrelated sources.
- Keep keys, tokens, pairing material, raw audio, packet bodies, app titles, addresses and stable device identifiers out of [logs](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html), crash attachments and public reports. Prefer aggregate counts and temporary session labels.
- Protecting transport cannot prevent a compromised or authorized endpoint from recording sound. Keep the destination and current capture scope visible to the sender.
