# Rules for every session and agent on this ticket (2026-12-23)

Goal: the remodel plugin works end to end: photos or phone video → textured, exportable mesh in the browser, Hub with two people, all remodel tests green. The coordinating session owns the plan, the browser component build and the ticket close. `T` is this ticket folder.

## Must not
- No git command that changes the repository or worktree, no branches, no worktrees. No edits to `AGENTS.md`. No edits to permission settings or configuration.
- Do not close this ticket, do not open or close goals.
- Do not touch `/Volumes/SemioBuild/cut-state` (the user decides), the sync daemon (pid 44667 and children) or other people's processes. Do not turn off the low-memory guard, and do not go around it: a process that ends with SIGTERM/143 may have been stopped by the guard, so never restart it detached (`setsid`, `nohup` outside its process group, a new session) to keep it alive; wait until memory is free and start it normally again.
- Never print the environment (it holds a token). Nothing about the user or the project goes to outside services.
- If a permission is denied: stop that route and report it, no workaround.

## One machine, 16 GB, little disk
- One cargo build at a time: every build takes `T/🗑️generated/build.lock` (`/usr/bin/lockf -k`), through the scripts `T/🐍️cargo-*-test.sh` (`cargo-multi-test.sh "<crate> <crate>" [filter]`, at most 6 crates). Hold the lock only to build; run long tests after it is released. Never pause (SIGSTOP) a process that waits for the lock.
- The release build of the browser component goes first and runs alone (about 60–70 minutes). While `🐍️recut-build.sh` or `🐍️playground-component*.sh` runs: no cargo, no headless browser, only reading, editing and small Bun/Vitest runs.
- Below 6 GB of free disk do not start a build; below 3 GB stop your own. No copies of source trees.
- Shared test target `T/🗑️generated/b`; never a second target folder or other cargo flags in it.

## Source trees
- Live repo: the truth for remodel sources. The live framework does not compile (half-synced work of others): do not revert it.
- `~/.rb/rm`: tested framework copy for native tests. Change it only while holding `build.lock`, in the script that then builds, and restore the previous files if it does not compile (pattern: `T/🐍️metadata-receiving-law.sh`). Remodel sources are copied from live into it by the test scripts, so live remodel must always compile: prepare changes that span files in a scratch folder and land them in one step.
- `~/.rb/pg`: source of the served browser build; only the build owner (coordinating session) changes it.

## Working rules
- Tests first; a language-neutral fixture plus a third-party oracle per feature; schema first; English and German texts; progress and cancel; no legacy support; no comments inside definitions; docstrings start with an emoji; paths under 256 characters.
- Environment for repo and cargo commands: `SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off`.
- Notes go to a markdown file in `T`; generated output to `T/🗑️generated`. Report only what was really run and measured.
- Subagents: Sonnet for implementation, Haiku for reading and audits. Many readers and writers are fine, builds are serial.
- Automatic browser test: `T/🧪️remodel-live-journey/📜️journey.mjs` (run with the Bun named in `T/🐍️playground-serve.sh`; `--list`, `--steps a,b`). Playground: http://127.0.0.1:60345.
