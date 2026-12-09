# 🔁 Native `repo replica undo|confirm|status|run`

Step 3 of the replica control-plane ticket. Crates 4/5 and `replica-daemon-rust.md` untouched.

## Built
- New crate `semio-framework-repo-cli-replica-verbs` under `…/⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/` (workspace member in root `Cargo.toml`).
- Wired as the `replica` command (children undo, confirm, status, run) in `🌳️command-tree` (`root.json` en/de summaries, `🦀️.rs`, `Cargo.toml`). All four are raw verbs; `--help`/`-h` and `--language` are handled by the adapter.
- Schema-first: `🧬️schema/🔣️.json` (closed option table per verb, exit codes, run settings, fixture schema); en/de messages in `📖️texts/🔣️.json` plus the shared replica, delete-breaker and undo catalogues. No default language: explicit `--language`, else environment languages, else both.
- `undo`: `replica-undo::undo_deletes`, progress throttled to 250 ms, cancellation -> exit 130, `--json`, `--dry-run`, `--store`. `confirm`: reads the health findings, writes `.cache/f/delete-breaker-confirm.json` (tmp + rename, validated against the breaker `Confirm` schema), `--origin`, `--discard`. `status`: lock, beat, health, converge, `sync.json`, `replica-status.json`, `--json`.
- `run`: **still starts the TypeScript daemon** via `repo tools exec bun -- <worktree supervisor> run …args` (the tool-neutral process runner), exactly as the TS verb does, until the Rust daemon exists. The verb prints a `run.native` notice saying so (en/de). Missing supervisor -> `run.missing`, exit 1. Cancel sends SIGTERM, kills after 30 s grace, exit 130.

## Limits
- Native `status` is a subset: no queue, git, store, latency, refused, origins and no `--deep`; it says so (`status.partial`).
- Offsetless ISO times are read as UTC. The time fixture excludes two `Date.parse` quirks (`T24:00:00Z`, negative numbers) that JS accepts and the Rust parser rejects.
- Other TS replica verbs (seed, join, …) are not routed natively through `repo replica`.

## Tests
- Language-agnostic fixture `🧪️tests/🔣️.json`: 19 cases (command line -> exit code and key output) and 11 time rows. 15 cases run on both engines; 3 status cases and 1 run case are Rust-only.
- Rust `🧪️tests/🦀️.rs` (6 tests); TS `🧪️tests/🟦️.ts` runs the shared cases against `runReplicaCommandV1` and checks times against `Date.parse` as third-party oracle.

## Verified
- `cargo test` of the crate: 6 passed. Bun run of the TS fixture: 17 passed.
- `semio-framework-repo-cli` lib and `repo` bin build. Built binary: `replica --help` en and de, `status` without identity (exit 1, bilingual), `confirm` without health (exit 1), `undo` without origin/window (exit 1, en/de).

## Not verified
- Real spawn and cancellation of `run` (plan and injected spawner only); live progress throttle; `status`/`confirm` against a live worktree with a running daemon; the dashboard/help-projection tests; the native-help TS tests (need `SEMIO_TEST_NATIVE_HELP`).
