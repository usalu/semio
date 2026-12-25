# 🧭️ Flow coordination, 23 Dec 2026, from 20:45

Binding for every agent and child session. Read this, then `flow-extension-contract.md` (extensions) or `flow-canvas-design.md` (canvas).

## State
- Every Flow feature of `goal-gap-audit.md` rows 1 to 20 is written. TypeScript suites are green (1,204 pass).
- Rust: check round 37 compiled 790 crates. The core flow crates (engine, operators, drawing, mesh, geometry, host source, node facts, vcs, artifact nodes) passed. Red: `semio-os-infinite-world-scene`, because `🗺️surface/🏔️terrain/🎨️display` from another machine has not arrived yet (replica queue).
- No Rust test has run. No component was described for host channel 27, so the plugin catalogue is empty and nothing has run live.

## Path to done
1. Check green: plugin (`rust-plugin-loop.sh`, running), then host packages, then extensions.
2. Rust tests green.
3. Describe `flow` and nine `flow-extension-*`, regenerate the catalogue.
4. Live acceptance (`flow-acceptance.ts`, `canvas-layout-check.ts`), English and German, light and dark, pictures looked at.

## Rules
- The coordinator owns the core and plugin builds and their fixes in shared framework crates. Do not start `repo dev`, a browser or a component build unless your brief says so.
- Extension sessions compile and test only their own package with `rust-local-test.sh ext-<name> …` (see the contract), one at a time. Waiting in the queue is normal. Never restart a waiting run.
- TypeScript: `sh ts-tests.sh <log-name> <file>…`.
- The repository is one shared worktree: no git command that changes anything, no branches, no worktrees. Read a file right before editing it.
- A denied action stays denied: do not reach it another way, report it.
- Report what ran and what did not. "Written, not compiled" is a valid result; "done" needs a run.
- Notes go to one markdown file in this folder; logs to `🗑️generated/`.

## Sharing the machine (21:40)
A separate Forms effort with four sessions now runs on this Mac. Its sessions, servers and runs are not ours: never stop them. To save memory, the `semio` MCP servers of the Flow sessions were ended on purpose; do not start them again.

## Site build first (24 Dec, 08:10)
The user wants a deployable build of flow.semio-tech.com. Until the coordinator says otherwise, no Flow session or agent starts a Rust build or test: even waiting runs slip in with small requests and hold the memory it needs.
