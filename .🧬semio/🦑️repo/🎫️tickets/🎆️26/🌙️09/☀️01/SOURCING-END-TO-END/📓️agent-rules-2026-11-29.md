# 📏 Agent Rules 2026-11-29 Evening Wave

Ticket folder `$T` = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END`.
Plugin root `$P` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing`.

- Obey `/Users/ueli/Documents/semio/CLAUDE.md`, `AGENTS.md`, `$P/AGENTS.md`: no git command that changes repo or worktree; peers edit the same files live (replicated within ~1 s): re-read a file right before editing it; no compat layers, deprecations, legacy; concise code, no comments inside definitions; docstrings start with a unique emoji; no new runtime deps.
- Never open/close/reopen tickets or goals. Never ask the user; decide yourself. Never idle-wait for long: if blocked, work on another part of your scope.
- HOST: macOS, 10 cores, 16 GB RAM (tight), ~50 GB free disk, load ~10. Build via `repo` first (`repo cargo --store=shared --configuration=prototype -- <args>` from the dir holding the Cargo.toml, or `repo test-file <file>`); if `repo`/the shared fleet is stuck or broken for >10 min, fall back to native cargo and say so.
- EVERY heavy command (cargo, test runners, browser journeys/probes) MUST run under a capacity grant: `repo capacity run --memory=<MB> --cpu=2 -- <cmd>`; the warden cancels unadmitted heavy commands.
- Native cargo env (SHARED by every agent of this wave, cargo's own lock serializes builds, so never start a second target dir): `CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`, `-j 2`. (`CARGO_BUILD_RUSTC=rustc` is required: `.cargo/config.toml` names a repo launcher as rustc that only runs through the `repo` wrapper.) Hub crates need `--manifest-path 🌎️hub/Cargo.toml`. Run test binaries from the crate dir (fixtures are crate-relative). Run single tests per process when a suite stalls.
- WASM REBUILDS: do NOT start them yourself. The coordinator runs one combined rebuild (`rebuild-sourcing-retry.sh`) after fixes land. State in your report whether your fix needs the wasm.
- Browser journeys: the host on `http://127.0.0.1:6081` serves the rebuild-10 hub build (19:55). You may run a single journey in one language against it (`repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=<name> <bun> $T/<journey>.ts en`, from the repo root), with `<bun>` = `$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)`. Never restart 6081.
- Never weaken a journey or test assertion to make it pass. Retarget a journey only when the product deliberately moved (state why).
- Long commands in the background, output to `$T/🗑️generated/<agent>-<step>.log`. Temporary prints start with `[DEBUG] ` and are removed before you finish.
- Never kill by name/pattern: kill only PIDs you started.
- Finish with `$T/<report>-2026-11-29.md`: root cause, fix (file list), what you ran with pass/fail counts, wasm needed yes/no, open items. Final chat message: 5 lines max + report path.
