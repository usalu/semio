# 📌 Common Brief for FEM End-to-End Agents (2026-11-29 evening)

Ticket: `26/11/22/GET-FEM-PLUGIN-WORKING-END-TO-END` (folder = this file's folder, call it `$T22`). Already open; do NOT open/close tickets.

Rules (from `C:\semio\CLAUDE.md`, binding):
- Shared live worktree replicated to many machines; peers edit the same files. Re-read a file right before editing it. NEVER run git commands that modify repo/worktree (commit, stash, checkout, reset, restore, clean...). Read-only git (status/diff/log) is fine.
- Do not edit `AGENTS.md`. Greenfield: no legacy/compat layers, no deprecations, no migration scripts; clean long-term fix at the root cause, not pragmatic patches.
- Test-driven: every fix gets a law (test) that failed before and passes after; prefer a third-party reference where numeric.
- Concise code, no comments inside definitions, docstrings start with a unique emoji. EN + DE for any user-facing text.
- Never stop to ask; take the most appropriate choice. Never wait on a prompt. If disk < 20 GB, delete stale `C:\t\*` private target dirs that no live process uses.

Native build route (repo tooling is often unusable; use native cargo):
- `cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config profile.dev.debug=0 --config profile.test.debug=0 -p <crate> --test <target> -- <filter>` with a PRIVATE target dir: `CARGO_TARGET_DIR='C:\t\<yourname>'` (short path; do NOT set CARGO_BUILD_BUILD_DIR, os error 206). `export RUST_MIN_STACK=134217728`. rustc STATUS_ACCESS_VIOLATION / STACK_BUFFER_OVERRUN under load → retry. Transient compile errors from peers' half-finished edits → wait 2 min and retry (do not "fix" peers' in-flight work unless it stays broken > 20 min).
- Run long cargo commands in the background with logs under `$T22/🗑️generated/<yourname>/`; never run more than one cargo build at a time yourself. Delete your `C:\t\<yourname>` dir when done.
- Never edit a bash script while it runs.

Browser: the coordinator publishes wasm and runs the matrix (`$T22/matrix-v3/run.mjs <2d|3d|viewer2d|viewer3d> [--only ids] --out <dir>`, servers 2D http://127.0.0.1:6086, 3D http://127.0.0.1:6087). You may run `--only` subsets with `--out $T22/🗑️generated/<yourname>/...` to reproduce, but the served wasm only changes when the coordinator republishes; TypeScript changes are live after reload.

Deliverable: a markdown report in `$T22` (name given in your task), ending with one line `READY FOR WASM` (Rust fix done and laws green natively), `READY (TS live)`, or `NOT READY: <reason>`. Your final message: 5-10 lines, the report path, laws run with pass counts, changed files.

ADDENDUM 19:55: NEVER kill processes by name pattern (pkill/taskkill by image name, `node ... run.mjs 2d` matches): you will kill the coordinator's matrix chain or a peer agent's run (this happened at 19:52). Kill only PIDs you started yourself and recorded.

ADDENDUM 21:00 (speed): debug-build solves are ~20 min per law under load. Add `--config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2'` (optimizes dependencies, keeps your crate fast to rebuild) to native cargo test runs that solve. Use the same flags consistently within one private target dir to avoid full rebuilds.

ADDENDUM 22:00 (disk): NEVER delete another agent's or the pipeline's `C:\t\*` dir (`wd`, `wdb`, `wdtmp` belong to the coordinator's wasm pipeline). Delete only your own dir. If disk < 20 GB, tell the coordinator in your report instead of deleting others' dirs.

ADDENDUM 22:20 (CRITICAL, supersedes the "do NOT set CARGO_BUILD_BUILD_DIR" line above): `.cargo/config.toml` sets `build-dir` to the SHARED lane `.cache/b/r/m/u/l/d/b`; with only CARGO_TARGET_DIR every agent compiled into that one lane (221 GB, lock contention between agents). ALWAYS export BOTH, short paths: `CARGO_TARGET_DIR='C:\t\<name>'` and `CARGO_BUILD_BUILD_DIR='C:\t\<name>b'` (short paths do not hit os error 206; the wasm pipeline uses `C:\t\wdb` fine). Lane d is being deleted at 22:20; any build using it will fail once — restart it with both variables.

ADDENDUM 23:25: separate short target and build dirs still hit os error 206 at `semio-os-dsl`. Use the SAME private dir for both: `CARGO_TARGET_DIR='C:\t\<name>'` and `CARGO_BUILD_BUILD_DIR='C:\t\<name>'`.

ADDENDUM 10:10: disk is shared and cold builds are 20-60 GB each. Delete your private `C:\t\<name>` dir yourself as soon as your laws are final. The coordinator deletes any `C:\t` dir with no writes for 6 h.
