# 🧭 Wave 2026-12-13 Morning Brief (Coordinator: Main Chat, Opus)

Ticket `26/12/08/CLEAR-WORKFLEET-BLOCKERS` (open, coordinator-owned). Goal: 18 workers ready and building, no blocker left. All lanes of earlier waves are gone; only agents of this wave run on this machine (g1-server).

## State At 06:45
- Flight 68 landed 04:36 (rc=0, log 🗑️generated/w1212/flight68.status). Flight 69 set from LFT (incl. HLT FIX A/B) waits at /private/tmp/claude-501/s/flight69-final (FILES.txt), not live.
- Every worker except g1-server is retired (receive only). Workers m02 m07 m10 m11 m13 m16 m18 need a person (operator-actions-1212.md); m04 m19 dark.
- Health board (tree-20261213T0000): 10 broken test crates, 26 blocked.

## Rules For Every Lane
- Follow /Users/ueli/Documents/semio/CLAUDE.md. Live worktree replicated to the fleet: re-read before each edit, minimal in-place edits, never rewrite or restore a whole file from an old read, no modifying git command, no worktrees, no symlink or hardlink mirrors into the live tree, never let an overlay's Cargo.toml/Cargo.lock link into the live tree.
- NEVER lift a worker's retirement, arm autoLift, or run `sw-retire.ts <o> undo`. Never restart the cache server, the replica service or the warden of g1-server. Never delete anything in the store `/Users/Shared/semio-store` that you did not create.
- Remote machines: only the mesh gate verbs (`status stopped resume restart-replica free-disk reap`), `repo fleet run ...`, `repo fleet collect`.
- During a flight (a line `FLIGHT n started` without a later `FLIGHT n VIEW READY`) do not edit product files under 🦑️repo, 🏃️process, any Cargo.toml or Cargo.lock, and start no cargo.
- Do not open, close or reopen tickets or goals. Scratch goes to `🗑️generated/<lane>/`.
- Build and test only through `repo` (`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p <crate> --tests`), one cargo at a time per lane, narrow `-p`, never `--workspace`. At most three cargo runs on the machine; check `ps` before you start. Build volume `.cache/b/r/m` must keep 6 GiB free.
- Kill only pids you started. Never `pkill` by pattern. macOS has no `timeout`; use /usr/bin/grep.
- Clean long-term fixes, schema first, no shims, no gate or limit raised to get green. Verify by running; state plainly what is written but not run.
- Finish with `result-<lane>.md` (Done / Verified by / Not done) and one line in coordination.md under `## Wave 12/13 Morning` (append only, one line, never rewrite the file).
- Delete only your own `🗑️generated/<lane>/` subfolder; NEVER delete `🗑️generated` itself or anything of another lane (it is gitignored and unrecoverable).
- (07:40) While a flight is between `FLIGHT n started` and `FLIGHT n LANDED`, start NO cargo: the flight's final repo binary link starves for admission otherwise (flight 69 wrapper waited 14 min).
- Never delete or restore (from HEAD) any file you did not create in your own lane; another author's uncommitted work is unrecoverable.
- Landing detection (coordinator 14 09:00): a flight has landed only when a line matches `FLIGHT <n> LANDED [0-9][0-9]:[0-9][0-9]` (time right after LANDED). VIEW READY lines must say "no cargo until landing" and never contain the word LANDED.
- VIEW READY detection (coordinator 14 19:16): a flight's view is ready only when a line matches `^- FLY[0-9A-Z]+ [0-9][0-9]:[0-9][0-9]: FLIGHT <n> VIEW READY` (flight lane prefix, time, then the phrase). Other lanes MUST NOT write the words VIEW READY or LANDED in their lines; say "edits still frozen" or "flight still flying" instead.
- No repo test-file / repo run / repo typecheck between a flight's start and its VIEW READY (coordinator 14 19:17): those promote sealed snapshots in the same queue as the flight and delay it; use plain `bun test` on files instead.
