# repo dev routing, 2026-12-14

## Verdict
Source is correct; the installed native binary is stale (cause c). No planner change needed.

- Rust `plan_native_entrypoint` (`repo-cli/🚪️entrypoint/🦀️.rs`): `dev` is in generated `WORKSPACE_COMMANDS` (registry command `dev`, not a build verb, not a native tree root) -> kind `workspace`. Fixture vectors `dev-help`, `german-workspace-help`, `language-before-workspace-help` already assert it.
- Installed generation d4343e5f (Dec 13 06:30) predates the registry (Dec 13 15:35) and the capacity format 9. Every call logs "installed repo does not match the checkout's contract or schema version" and starts a background reinstall. The stale native `try_run` returns None and hands off to the bootstrap seed `~/.local/share/semio/launcher/bin/repo`.
- The seed (`🚀️launcher/📥️install/🦀️.rs` `route`) deliberately knows only `dev mcp stdio os` as `Workspace`; everything else is `Build`, so `dev ...` went to the build door: `Unknown command "dev"`. `repo ./📜️script.ts dev ...` works because the seed sends `.ts` arguments to the script runtime. Also `repo verify --help` gave a native "Unknown command" from the stale tree.
- Fix = reinstall the native binary (`repo run repo-mcp:install`). No seed route change: README/vectors define the seed as the narrow launcher.

## Source fixes (to unblock the install build, all peer half-finished edits)
1. `🤝️shared-worktree/🔁️replica/🔄️native/🦀️.rs`: added `pub fn sealed(store, digest) -> bool` (daemon called it; missing -> E0425).
2. `🏃️daemon/🔬️selfcheck/🦀️.rs`, `🏃️daemon/🧪️tests/📡️.rs`, `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/▶️run/🦀️.rs`: added `sealed_only: false` to `Options` literals (E0063).
3. `🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs`: `mark_rebaseline` made `pub` (E0624 from replica-join-verbs seed-join).
4. Vector `dev-playground-sourcing` added to `⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/🔣️.json` (native kind workspace, arguments preserved).

## Install attempts (logs in `$T/🗑️generated/routing-*.log`, `/Users/ueli/t/routing/try1.log`)
- Attempts 1-3 failed: promotion unstable (live tree churn), then E0425, then E0624 (fixed above).
- Last attempt got past compile errors but died: "Insufficient physical compiler initial headroom: 182.5 MiB free of the 4.0 GiB needed after 1808 s" (compiler image `.cache/b/r/m` is 19G of 18G max, held by concurrent compiles; host disk 23 GiB free).
- A later `repo cache gc --dry-run` could not start: peer's `🛠️dev/📸️cut/🔗️dependencies/🟦️.ts:11` blocks promotion of the live tree.

## State
- `~/.local/bin/repo` untouched (70229296 bytes, full command). Generation still d4343e5f; capacity format 9 and `repo dev` routing NOT yet fixed on this machine.
- Entrypoint tests were not run: `repo test-file`/`test-rust` cannot start (stale promoted snapshot, native cargo refused by the rustc shim).
- Killed only my own PID 69552 (bare `repo dev` I started by accident).

## Open
Rerun `repo run repo-mcp:install` once the compiler image has free space (peers' compiles finish or `repo cache gc` can run) and the `🛠️dev/📸️cut/🔗️dependencies/🟦️.ts` break is fixed. Then verify `SEMIO_LANGUAGE=en repo dev --help`, `repo capacity status`, and `ls -l ~/.local/bin/repo`.
