# Graphify for SDSound

Run Graphify from the repository root. Each clone builds its own directed graph in `graphify-out/`. Start a project question with a focused query, then read the matching source. The graph covers both implemented code and planned features.

## Setup

Install the [Graphify CLI](https://github.com/Graphify-Labs/graphify/blob/v8/README.md) once with `uv`. It runs outside the Rust dependency tree.

```sh
uv tool install graphifyy
graphify --version
```

If Codex lacks the skill, run `graphify install --platform codex` in the terminal. The [root instructions](../../AGENTS.md#graphify) already describe when to query the graph.

After a fresh clone, review `.graphifyignore` and the [privacy guidance](#sharing-and-privacy). Ask the assistant to run `/graphify . --directed` for the first build. In Codex, invoke the skill as `$graphify . --directed`. Include Rust symbols, Markdown pages, headings and links. Preserve both directions of reciprocal links and resolve `LICENSE-MIT` and `LICENSE-APACHE` by their exact filenames.

## Verify the index

Run these checks in the terminal after the initial build and after updates.

```sh
graphify query "Portable core"
graphify query "sample_count"
graphify explain "Domain layer"
graphify query "GPUI presentation"
graphify section "docs/development/PLAN.md::Milestones"
graphify section "docs/product/DESIGN.md::Typography"
graphify path "GPUI presentation layer" "Application layer" --undirected
```

Check that `sample_count` leads to `crates/domain/src/lib.rs` and that both sections match their source files. Use `path::Heading` or the full node ID for repeated headings. The default query follows one hop. Add `--depth 2` for a broader search.

The `--undirected` flag affects only that path search. Confirm that `graphify-out/graph.json` still has `"directed": true`. Paths can include documentation references. Check the [dependency table](../architecture/ARCHITECTURE.md#dependency-rules) before introducing an import.

## Refresh the graph

| Situation | Action |
| --- | --- |
| New or changed Rust code | Run `graphify update .` in the terminal for structural extraction. |
| Changed guides, moved files or new decisions | Run `/graphify . --directed --update` in the assistant to refresh document concepts and links. Verify a changed heading and check for obsolete paths. |
| Missing local graph | Follow the [initial build steps](#setup). To regenerate only the HTML view, run `graphify export html`. |
| Missing or ambiguous result | Use a narrower name or a targeted file read. Report stale results and refresh the affected index. |

When both code and documentation change, run the structural update first, then the semantic update. Investigate missing nodes or relationships before considering `--force`. Never edit generated output by hand.

## Sharing and privacy

Commit `.graphifyrc` for query defaults and `.graphifyignore` for input exclusions. Keep the entire `graphify-out/` directory local, including the JSON graph, reports, HTML, logs and cache. Check that `git check-ignore -v -- graphify-out/graph.json` shows the directory rule and `git ls-files -- graphify-out/` prints nothing.

The exclusions cover build products, generated graphs, environment files, private key formats, recordings and packet captures. Keep credentials, traces and device identifiers outside the input corpus. Review new file formats before indexing them.

Queries against the local graph need no model key. Semantic extraction can send documents to a model. Use only approved inputs. Set `GRAPHIFY_QUERY_LOG_DISABLE=1` to disable local query logging if needed.
