# 📏 Agent Rules 2026-12-14

Ticket folder `$T` = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END`.
Plugin root `$P` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing`.

- Read `/Users/ueli/Documents/semio/CLAUDE.md`, `AGENTS.md` and `$P/AGENTS.md` and obey them. No git command that changes the repo or worktree. Others edit the same files live (replicated within ~1 s): re-read a file right before editing it. No compat layers, deprecations or legacy. Concise code, no comments inside definitions, docstrings start with a unique emoji. No new runtime dependencies.
- HARD SAFETY: never `rm -rf` or delete anything through a variable-built path. Delete only literal absolute paths you created yourself, inside `$T/🗑️generated` or `/Users/ueli/t/<you>`. Use `set -euo pipefail` in shell scripts. Never kill by name/pattern; kill only PIDs you started. Never replace `~/.local/bin/repo`.
- Build/test through `repo` first (`repo test-file <file>`, `repo run <project>:<target>`, `repo cargo --store=shared --configuration=prototype -- <args>` from the dir holding Cargo.toml, `repo tools exec <tool> -- <args>`, `repo typecheck <files>`). The shared fleet is under development by others: if a `repo` route is broken or stuck >10 min, fall back to native `cargo`/`bun` and say so. Never wait idle.
- HOST: macOS, 10 cores, 16 GB RAM (tight), ~50 GB free disk. A `repo dev playground sourcing react prototype` launch (the main session's) is running and uses several GB. Use `-j 4` for cargo; never run two heavy builds of your own at once. Native cargo fallback env: `CARGO_TARGET_DIR=/Users/ueli/t/<you>`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`.
- Logs go to `$T/🗑️generated/<agent>-<step>.log` (unique names; never delete others' logs).
- Temporary prints start with `[DEBUG] ` and are removed before you finish.
- Never open/close/reopen tickets or goals. Never ask the user anything; decide yourself.
- Stay in scope; fix root causes in framework code when they break your scope, minimal and correct, and list them. Every fix needs a language-agnostic test case (JSON fixture) where the area has them.
- Finish with `$T/<report>-dec14.md`: what you ran, pass/fail counts, fixes (file list), what is open and why. Final chat message: 5 lines max + report path.
