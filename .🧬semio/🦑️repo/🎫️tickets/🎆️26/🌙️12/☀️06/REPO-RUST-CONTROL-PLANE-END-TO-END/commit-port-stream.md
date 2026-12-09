# Commit and micro-commit port to native Rust

Scope: `repo commit` and `repo micro-commit` are domain verbs of the `repo` binary. The Bun/TypeScript entry points are gone.

## Where things live
- Crate `semio-framework-repo-commit` at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/📝️commit` (`📦️packages/🦀️rust`, `[lib] path = ../../🦀️.rs`). One module per domain folder, next to the TypeScript twin of the same folder (the TypeScript twins stay as the oracle and as hook-closure dependencies).
- Git access: trait `GitPort` with the `SystemGit` adapter (`🌳️git`); `Git` adds `index.lock` retry (20 x 300 ms), env sanitizing, cancellation checks (`Cancel`).
- Verbs: `⌨️cli/🧭️repo-cli/🚦️verbs/📝️commit-verbs` (`commit`, `micro_commit`), registered in `🌳️command-tree` and `root.json` (en and de). They take language and cancellation from `Invocation::control()`; `run.progress` lines print on a TTY.
- Texts: shared catalog `📖️texts/🔣️.json` (new keys `run.usage`, `run.cancelled`, `run.progress`, `micro.usage`; `repo ./📜️script.ts ...` wording replaced by `repo commit ...`).

## Removed
- Registry entries `commit` and `micro-commit` (and the registry fixture rows), the `📜️script.ts` routes, `📝️commit/🟦️.ts`, the inventory shim and its `package.json` export, `🪙️micro-commit/🟦️.ts`, `runCommit` in `🔀️run-commit/🟦️.ts`, the TypeScript `🔬️micro-commit-staged-index` test (the fixture and feature stay; Rust replays them), plus the ledger and deadline rows of that test, and the stale `commit` entry in the entrypoint `workspaceCommands` fixture.
- Skills `commit` and `micro-commit` now say `repo commit ...` and `repo micro-commit ...`.

## Behaviour kept (including TypeScript quirks)
- Counter regex needs the variation selectors, JS `\b` word semantics for step words, canonical epoch for the identity, scan cache per HEAD (`compose-metrics-cache.json`, version 5).
- Rows of corpus `*Defects` lists record TypeScript bugs and are not replayed.

## Intentional differences
- `-z` path listing everywhere (paths with newlines or quotes are safe); no `%(rest)` in `cat-file --batch-check`.
- One pass per commit for per-day deltas; attribution is computed once and reused by validation and message build; tracked files are counted in parallel (std threads, cancellable, progress per 2000 files).
- A failing `git tag/commit/push` reports stderr, else stdout, else the fallback text (TypeScript printed an empty line when stderr was empty).
- Exit code 130 on cancellation with the catalog line `run.cancelled`.

## Tests
- `🧪️tests/🧱️corpus` replays the language-agnostic TypeScript corpora of the pure modules (labels, dates, counter, steps, bullets, body, prepare-commands, metric format, deltas, uloc, path rules).
- `🧪️tests/🗄️repo` builds throwaway repositories under the OS temp dir (never this checkout) and replays: attribution and path prefixes corpus, tags, the staged-index fixture, and the end-to-end oracle `🔀️run-commit/🧪️tests/🔣️.json` (bundle message and micro message produced by the TypeScript implementation with a fixed clock via `commit-oracle.ts` in this folder; the Rust output is byte-identical). It also drives `run_commit` check/prepare/log and `run_micro_commit` stage/diff/prepare/reset/install-hooks, including cancellation (exit 130).
- Result: `cargo test -p semio-framework-repo-commit` 10 corpus tests and 7 repository tests pass. One real port bug (missing per-day metric refusal in `commit_bundle_body_error`) was found by the corpus and fixed.
- `semio-framework-repo-cli --lib`: the verbs and command tree compile; 8 failures remain that are not caused by this port (they belong to concurrent work: `workspaceCommands` fixture still lists `os`, `semio`, `cpp`; root.json versus tree order of `os/semio/cpp`; disk admission, atomic write, technology documents, ticket reads, launcher links).

## Follow-ups
- The TypeScript twins (`📤️emit`, `📄️prepared-message`, `🪝️hooks`, metrics, and so on) stay because the workspace-contract tests and setup still import them; they go once those tests replay the same corpora in Rust only.
- `🪝️hooks` crate (`micro_commit_argv`, `bun_candidates`, `run_micro_commit*`) still delegates to bun; it has a Go twin and shared fixtures, so it needs a joint change.
- `resolveHookShell`/`reportHookShell` (Windows `sh.exe` probe) are not ported; setup still uses the TypeScript version.
