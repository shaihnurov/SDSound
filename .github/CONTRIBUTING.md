# Contributing to SDSound

## Propose a change

Check [existing issues](https://github.com/shaihnurov/SDSound/issues) for the use case first. For a new feature or compatibility change, describe the listening scenario, affected devices, privacy implications and the evidence that would show it works. Discuss dependencies and native platform requirements before adding them.

For bugs, include the commit, OS version, device roles, output route, network type, steps and expected and actual behavior. Use generated test signals. Omit identifying data and recordings. Follow the [private reporting process](SECURITY.md#reporting-a-vulnerability) for vulnerabilities.

## Keep a useful history

1. Start a focused branch from `main` in your fork. Pick a descriptive name such as `audio/handle-source-loss`.
2. Read the applicable guide in the [task index](../AGENTS.md#read-by-task) and the instructions in the affected layer. Follow the [Rust conventions](../docs/development/CODING.md) for code. Update the relevant guide alongside a changed decision. Refresh the [knowledge graph](../docs/development/GRAPHIFY.md#refresh-the-graph) when the documented relationships change.
3. Keep each commit reviewable and write its subject in English, for example `Fix stale playback after a source reconnects`. Explain the reason and relevant trade-off in the body.
4. Open a pull request against `main`. Link the issue if one exists. Summarize the behavior change, [checks performed](../docs/development/TESTING.md), platforms tested and gaps. Include comparable before and after measurements for performance claims.

Use the [commit history](https://github.com/shaihnurov/SDSound/commits/main/) to trace changes and linked issues or pull requests to recover the rationale. Update the current design in place so a new reader can find it without replaying the history.

## Licensing

Submit contributions under the project's dual license, [MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE) at the recipient's option. Flag any third-party material and its license for review.
