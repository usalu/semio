# Workspace Port B: setup, new, build

## Result
`repo setup`, `repo new` and `repo build` are native Rust verbs, removed from the workspace registry and the root TS loader. With `SEMIO_REPO_PROFILE=1`, `build`, `setup prepare`, `new` and `--help` show no `door.runtime` line, so no Bun starts.

## Crates
- `📚️library/🎛️commands/🔧️setup` (`semio-framework-repo-command-setup`, 14 tests).
- `📚️library/🏗️build` (`semio-framework-repo-command-build`, 6 tests).
- `📚️library/🏗️authoring/🎮️command` (`semio-framework-repo-command-new`, 8 tests, oracle fixture generated from the TS).
- Wiring: `⌨️cli/🧭️repo-cli/🚦️verbs/🏗️provision-verbs`, the command tree (`🦀️.rs`, `root.json`) and the cancellation list in `🚀️run-and-projection`.
- The cli lib suite passes (149 passed, 4 ignored).

## Native versus delegated
- Native: all of `setup` except the delegated parts below; `new artifact|standard` and validation; `build` target runs (assets, repo-cli, repo-server) and the empty selection.
- Delegated to the TS owners via `repo <owner script.ts>`, with cancellation: `setup deps|devcontainer|postinstall (install)` and the Windows rust bootstrap with a non-ASCII temp root; `new subset|mutation|crates|leaves`; `build canvas fonts|storybook`.
- The build mode defaults to prototype when unset.
- MCP freshness is ported; the TS `runToolSync` progress piping is replaced by inherited streams.
- The TS sources stay because tests and the owner delegation import them.

## Follow-up references updated
Root `📋️project.json` (`repo setup …`, `repo new mutation`), the dashboard authority test, the bootstrap cli schema enum and hook check, the containers runtime-bootstrap test, native READMEs and bootstrap script comments, and the repo README.
