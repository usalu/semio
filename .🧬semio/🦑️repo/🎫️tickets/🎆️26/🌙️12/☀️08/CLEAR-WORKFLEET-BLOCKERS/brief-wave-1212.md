# 🧭 Wave 2026-12-12 Afternoon Brief (Coordinator: Main Chat, Opus)

Ticket `26/12/08/CLEAR-WORKFLEET-BLOCKERS` (open, coordinator-owned). Goal: 18 workers ready and building, no blocker left. All lanes of earlier waves are gone; only agents of this wave run on this machine (g1-server).

## State At 14:55
- Installed: generation 3a1054a5ee6f (flight 56), daemon digest bea252ed. Flights 57-59 failed on compile errors of half-edited files. Flight 60 is flown by the coordinator ONLY.
- Pending in source, needs flight 60: HEL, RVT, LOO, BTS, EXC, LNF, DLK, UPL, ENF, FLW, FMD.
- 0 of 18 workers ready. All workers are retired (receive only). Mesh answers: m03 m06 m08 m12 m14 m15 m17. Present but not in the mesh: m02 m07 m10 m11 m13 m16 m18. Dark: m01 m04 m05 m19; m09 never enrolled fully.
- m14 and m15 already run bea252ed with boot v25; the others run 5b809c52 or older.

## Rules For Every Lane
- Follow /Users/ueli/Documents/semio/CLAUDE.md. Live worktree replicated to the fleet: re-read before each edit, minimal in-place edits, never rewrite or restore a whole file from an old read, no modifying git command, no worktrees, no symlink or hardlink mirrors.
- NEVER lift a worker's retirement, arm autoLift, or run `sw-retire.ts <o> undo`. Never restart the cache server, the replica service or the warden of g1-server. Never delete anything in the store `/Users/Shared/semio-store` that you did not create.
- Remote machines: act only through the mesh gate verbs (`status stopped resume restart-replica free-disk reap`), `repo fleet run ...`, `repo fleet collect`, and store directives already implemented by the healer. No other remote channel.
- FROZEN until the coordinator writes `FLIGHT 60 LANDED` in coordination.md: every file in the closure of `semio-framework-repo-cli` and the replica daemon (the `🦑️repo` modules, `🤝️shared-worktree`, `🏃️process/🏗️build`, and the framework crates they depend on). A needed fix there: write it as a patch under `🗑️generated/<lane>/` and name it in coordination.md.
- Do not open, close or reopen tickets or goals. Do not touch other lanes' files in `🗑️generated/`. Scratch goes to `🗑️generated/<lane>/`.
- Build and test only through `repo` (`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p <crate>`), foreground, one at a time, narrow `-p`, never `--workspace`. Flight 60 has priority on memory. No sub-agents. No `sudo`. macOS has no `timeout`; use /usr/bin/grep.
- Kill only pids you started. Never `pkill` by pattern.
- Clean long-term fixes, schema first, no shims, no gate or limit raised to get green. Verify by running; state plainly what is written but not run.
- Finish with `result-<lane>.md` (Done / Verified by / Not done) and one line in coordination.md under `## Wave 12/12 Afternoon`.
