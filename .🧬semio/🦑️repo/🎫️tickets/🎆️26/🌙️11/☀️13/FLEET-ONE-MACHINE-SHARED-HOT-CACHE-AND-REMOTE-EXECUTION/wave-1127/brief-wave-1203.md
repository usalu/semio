# 🧭 Wave 1203 Brief (12/03 14:10)

Goal: remove every blocker from worker feedback wave 11 (`W/worker-feedback-wave-11.md`) and unjam the landing train.

Paths:
- Repo root: `/Users/ueli/Documents/semio`.
- T = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/`.
- W = `T/wave-1127/`.
- Stage root: `SP = /Users/ueli/semio-wave-sp/1203/<LANE>/`. It is durable and outside the repo.

All rules of `W/brief-wave-1201.md` and its addenda apply, including `W/brief-lane-rules.md` and `W/brief-wave-8-common.md`. Read the 1201 brief first. Short form:
- Work autonomously and never ask. Use no sub-agents and keep commands in the foreground (detach long runs with `nohup … & disown` plus a log in `T/🗑️generated/<LANE>/`).
- Never edit live files, not even briefly. You stage only; the train lands.
- No git writes and no worktrees.
- Never run `pkill` or `killall`. Kill only pids you recorded yourself.
- `cd` explicitly in every Bash call.
- Do not close the ticket.
- CLAUDE.md code rules hold: schema-first, bilingual en/de, TDD with an independent oracle, no compat layers, emoji docstrings, no comments inside definitions.
- The restart rule holds: never fix anything with a restart.

Proving a stage:
- Run only the touched test files plus a stage-restricted typecheck: one process at nice 10, while the load is under ~40.
- Use `repo stage test|typecheck` if it is live. Otherwise run from a land overlay: see `/Users/ueli/semio-wave-sp/1201/L13/boot.ts`.
- No `repo land check` unless you hand-resolved a merge.

Delivering:
- **Queue:** append one line `ID STAGE_PATH [after-ids]` to `T/🧰️scripts/H403/queue.txt`. The runner (pid 9717) lands it. Its log is `T/🗑️generated/H403/train.log`, and each land writes `T/🗑️generated/H403/land-<ID>.txt`.
- **Result file:** write `W/result-<LANE>.md`. Its first line is `ready to land: <abs stage>` or `not ready: <reason>`.
- **Coordination:** append one line `<LANE> HH:MM (12/03): READY|RED …` to `W/coordination.md`.

Scope:
- Fix root causes and wire what you build into the real call sites. A pure library that nothing calls is NOT done: the previous waves left H459, H460 and H458 unwired.
- Measure before and after, on real runs where you can.
- If your fix depends on a refused or queued stage, stack on that stage's files (copy them into your stage as the base) instead of waiting.

## Addendum 15:05 (12/03): no symlinks in scratch mirrors
M1 at 14:43: a scratch mirror held a symlink to the live `🧰️framework`, and `cp` wrote through it into the live tree. The file was restored within ~20 s.
- Build mirrors only from real copies (`cp -cR` of real folders).
- After building a mirror, assert that `find <mirror> -type l` is empty, or that every link resolves inside the mirror, before any write into it.
- Never `rsync`/`cp` into a path you have not verified with `realpath` to lie under your stage root or `~/.l*`.

## Addendum 15:25 (12/03): restage ids and dependencies
When you restage a refused ID as IDb, rewrite every `after` column in `queue.txt` that names the old ID so it names the new one. A dependency on an id that never lands blocks its dependents forever. At 15:20, R7, WR1 and V1 still waited on the refused U1.
Before queueing, read the queue's current head and depend on the live ids. Today that is `U1b` and `U3`.

## Addendum 15:38 (12/03): leave nothing running
Before your final report, kill every overlay boot, copy and test process you started, by recorded pid, and delete your `~/.l/3f08/boot-<LANE>` and `st-<LANE>-*` overlays. At 15:38, 12 orphans of finished lanes were found still running, some for an hour.

## Addendum 16:10 (12/03): wave 12 lanes
Wave 12 feedback and its theme table are in `W/worker-feedback-wave-12.md`. Nothing from wave 11 has reached the workers yet, because the train has not landed since 05:00, so landing speed comes first.
- Load is 60–85. Keep at most one overlay boot per lane, run it at nice 10, and reuse it for every proof in the lane. Delete it at the end.
- Read the queue head before queueing. Today the dependencies are `U1c` and `U3`. If K1 sits right behind U1c, also depend on `K1`.
- The worker reports' linked markdown files (for example `component-cargo-job-cap-2026-12-03.md`) live in other tickets. Find them with `find .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12 -name '<file>'` and read them before you design anything.
