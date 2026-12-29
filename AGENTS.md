# SDSound

Read this file first. SDSound aims to mix audio from several devices into one pair of headphones with low latency and modest CPU, memory and battery use. SDSound is in early implementation. The minimal Cargo workspace contains only the `sdsound-domain` library. There is no release or verified platform support yet.

One device owns the headphones and plays the mix. Other devices send approved audio directly over the local network. Bluetooth is an optional headphone connection. Use Rust for the portable core and GPUI for the desktop interface.

## Graphify

- For `/graphify` requests, use the installed Graphify skill. For project questions, run `graphify query "<keywords>"` from the repository root before searching or reading implementation files when `graphify-out/graph.json` exists. Use two or three English terms such as `GPUI presentation`.
- Use `graphify explain "<name>"` for a concept, `graphify path "<from>" "<to>"` for relationships and `graphify section "docs/product/DESIGN.md::Typography"` for a specific heading. Read the indicated sources to verify decisions. Reserve the full report for architecture reviews.
- If the graph is missing, stale or unavailable, say so briefly and use targeted reads. Follow the [Graphify guide](docs/development/GRAPHIFY.md) to build or refresh it. Pass this query-first rule to any agent exploring the project.
- After code changes run `graphify update .` for structural links. After editing or moving guides run `/graphify . --directed --update` in the assistant. Never hand-edit generated output.

## Read by task

Open only the relevant guides and the files they identify. Before changing established architecture, check `docs/architecture/decisions/` for architecture decision records (ADRs) and read the relevant ones. Do not scan the repository or load every guide.

| Task | Guide |
| --- | --- |
| Public scope, status or licensing | [README.md](README.md) |
| Milestones, scope and acceptance criteria | [PLAN.md](docs/development/PLAN.md) |
| Layer boundaries, dependencies or file placement | [ARCHITECTURE.md](docs/architecture/ARCHITECTURE.md) and [ADR 0002](docs/architecture/decisions/0002-workspace-and-layer-boundaries.md) |
| GPUI, typography, themes, controls or errors | [DESIGN.md](docs/product/DESIGN.md) |
| Rust toolchain, MSRV, structure, comments or review | [CODING.md](docs/development/CODING.md) and [ADR 0001](docs/architecture/decisions/0001-rust-toolchain-and-msrv.md) |
| Capture buffers, timing, mixing or callbacks | [AUDIO.md](docs/architecture/AUDIO.md) |
| Discovery, sessions, packets or compatibility | [NETWORK.md](docs/architecture/NETWORK.md) |
| OS APIs, permissions or routing | [PLATFORMS.md](docs/architecture/PLATFORMS.md) |
| Trust, privacy, logs or vulnerability reports | [SECURITY.md](.github/SECURITY.md) |
| Checks, latency, resource use or hardware evidence | [TESTING.md](docs/development/TESTING.md) |
| GitHub issues, changes and project history | [CONTRIBUTING.md](.github/CONTRIBUTING.md) |

## Clean Architecture

Read the local `AGENTS.md` before editing a layer. Place invariants and mixing in [domain](crates/domain/AGENTS.md), use cases and ports in [application](crates/application/AGENTS.md), external adapters in [infrastructure](crates/infrastructure/AGENTS.md), and GPUI views in [presentation](crates/presentation/AGENTS.md). Only the [desktop entry point](apps/desktop/AGENTS.md) assembles the concrete adapters and UI. Dependencies point inward.

## Preserve these rules

- Sources play concurrently. A slow or lost source cannot stall the others. Never feed the mixed output back into capture.
- Discovery grants no access. Require explicit permission, authenticated peers and encrypted audio. Keep microphones off. Never log audio or secrets.
- Keep audio callbacks bounded and nonblocking. State which device, role and output path a test covered. Distinguish proposals from measured results.

## Working agreements

- Write repository content, identifiers, comments and commit messages in English.
- Read relevant files before editing. Keep changes focused. Ask when alternatives have different user-visible, compatibility or security consequences.
- Get approval before adding dependencies, including Cargo crates and native libraries. Never commit, push, publish or perform destructive Git or file operations without an explicit request.
- For documentation, check links and examples. Run [Rust checks](docs/development/TESTING.md#rust-checks) only when a manifest exists. Finish with what changed and what remains unverified.
