# SDSound

Read this file first. SDSound aims to mix audio from several devices into one pair of headphones with low latency and modest CPU, memory and battery use. The project is at the design stage. There is no Cargo workspace, release or verified platform support yet.

One device owns the headphones and plays the mix. Other devices send approved audio directly over the local network. Bluetooth is an optional headphone connection. The portable core will be written in Rust.

## Read by task

Open only the guides relevant to the request, then the files they identify. Follow a cross-link when the change crosses that boundary. Do not scan the repository or load every guide.

| Task | Guide |
| --- | --- |
| Public scope, status or licensing | [README.md](README.md) |
| System boundaries, trade-offs or implementation order | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Device picker, consent, controls or error states | [DESIGN.md](DESIGN.md) |
| Rust code, structure, comments or review | [CODING.md](CODING.md) |
| Capture buffers, timing, mixing or callbacks | [AUDIO.md](AUDIO.md) |
| Discovery, sessions, packets or compatibility | [NETWORK.md](NETWORK.md) |
| OS APIs, permissions or routing | [PLATFORMS.md](PLATFORMS.md) |
| Trust, privacy, logs or vulnerability reports | [SECURITY.md](SECURITY.md) |
| Checks, latency, resource use or hardware evidence | [TESTING.md](TESTING.md) |
| GitHub issues, changes and project history | [CONTRIBUTING.md](CONTRIBUTING.md) |

## Preserve these rules

- Sources play concurrently. A slow or lost source cannot stall the others. Never feed the mixed output back into capture.
- Discovery grants no access. Require explicit permission, authenticated peers and encrypted audio. Keep microphones off. Never log audio or secrets.
- Keep audio callbacks bounded and nonblocking. State which device, role and output path a test covered. Distinguish proposals from measured results.

## Working agreements

- Reply to the maintainer in Russian. Write repository content, identifiers, comments and commit messages in English.
- Read relevant files before editing. Keep changes focused. Ask when alternatives have different user-visible, compatibility or security consequences.
- Get approval before adding dependencies, including Cargo crates and native libraries. Never commit, push, publish or perform destructive Git or file operations without an explicit request.
- For documentation, check links and examples. Run [Rust checks](TESTING.md#rust-checks) only when a manifest exists. Finish with what changed and what remains unverified.
