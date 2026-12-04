# 🧭 Wave 1201 Brief (12/01 01:20, new coordinator session)

Goal: workfleet ready end to end, optimized for development speed; every blocker the workers report disappears from the live fleet.

Repo root `/Users/ueli/Documents/semio`. T = ticket root `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/`, W = `T/wave-1127/`, S = `/Users/Shared/semio-store/v1`.
Old stage root (still valid, lanes up to H402): `OLD = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/`.
New stage root (durable, outside the repo): `SP = /Users/ueli/semio-wave-sp/1201/<LANE>/`.

All rules of `W/brief-lane-rules.md` (incl. every addendum) and `W/brief-wave-8-common.md` hold. Read both first. Short form: autonomous, never ask, no sub-agents; stage only (the lander lands); no git writes, no worktrees, never `pkill`/`killall`, kill only pids you recorded; cd explicitly every Bash call; no globs over /private/tmp, no `..`; logs only in `T/🗑️generated/<LANE>/`; never `repo land batch`; land checks through `T/🧰️scripts/land-slot/run.sh <LANE> env SEMIO_LAND_CACHE=$HOME/.l-<LANE> repo land check …`; delete `$HOME/.l-<LANE>` when done; do not close the ticket; CLAUDE.md code rules (schema-first, bilingual en/de, TDD with Python oracle for table rules, no compat layers, emoji docstrings, no comments inside definitions).
Foreground tool calls are capped near 120-180 s: poll long runs with `sleep 110` loops; detach long runs with `nohup … & disown` and a log.

## State at session start (01:15)
- From 19:00 to 01:13 the whole landing pipeline was stalled: every test admission waited for the 32-image cap (`policy.json attaches.maximum 32`). 11 leaked sandbox images under `/private/tmp/sg/<root>` (dead owner pid 92302, H366 short host base) were never swept. The coordinator detached them at 01:13 (32 → 21) and runs a stopgap loop `T/🧰️scripts/sg-sweep/run.sh` (log `T/🗑️generated/sg-sweep.txt`). All four in-flight lands (h397, h400, h394b, h384b) were refused only by 120 s capacity-grant timeouts (infra), not by stage faults.
- Most gates ran "on this machine (no fleet worker: infrastructure | no-idle-machine | queue-timeout)".
- Landing queue (H380 result, newest first): H397/stage, H384 (OLD/H399/H384), H398/stage, H400/stage, r285 chain (OLD/H377/r285 r360 r355 r355s3 r355del r307 r298 rx15), H373 (OLD/H399/H373), H387/stage, H381/stage, H390 (OLD/H399/H390) then H382/stage-2 (needs restage), H394/stage, H361/h361, H293/h9194, H349, H347/H335/H365b, H334, H369, H385/H389/H393, H341 (OLD/H392/H341), H388, `repo land baseline`.

## Lanes of this session
H403+ Sonnet executors, A25+ Haiku audits. Table + agent ids in `W/coordination.md` section "01:20 (12/01) WAVE 1201".
Each lane writes `W/result-<LANE>.md` (first line `ready to land: <abs stage path>` / `not ready: <reason>` / for audits the verdict) and one READY/RED line in `W/coordination.md`.

## Addendum 01:50 (12/01): no double gate runs
The train's `repo land --rebase` runs exactly the gates of `repo land check`. A restage that is a clean three-way merge (no hand-resolved hunk) goes straight to H403 as `RESTAGED (merge-only, train checks)` with no own land check. Only hand-resolved merges get one check. Each lane holds at most ONE land-check slot at a time (H403 has its own two land runs outside the slots).

## Addendum 02:15 (12/01): the train's land IS the check
Lane land checks starved the slots (H406 waited 50 min, never ran). From now on executor lanes run NO `repo land check`: prove with the touched test files and stage-restricted typecheck only (one process, load < 40), then post `READY (train checks)`. H403 lands; a refusal comes back via H411 or to you.

## Addendum 02:35 (12/02): USER RULE — restarting is never the solution
Ueli: "Restarting must never be the solution. Fix everything and make sure this never happens again. All machines must remain fully functional and efficient on their own, regardless the uptime."
- No fix may rely on restarting a process, a service, a daemon or a machine to reclaim memory or recover (no self-restart guards, no checkpoint-restart to drop heap, no reboot advice, no watchdog kills). Memory must stay bounded by construction at any uptime: find the retainer/leak with measurements (heap snapshots, footprint over time) and remove it; under pressure, shed caches and apply backpressure, never restart.
- OS daemons (fseventsd, Spotlight, git fsmonitor) must stay small because we stop the churn/leaked watchers that make them grow — never by restarting them.
- Existing restart-based stopgaps (T/🧰️scripts/cache-rss-guard) stay only until their root fix lands, then are deleted.

## Addendum L13 (12/03): lanes test via `repo stage test|typecheck`; never edit live
Once L13 lands, test and type-check a stage with `repo stage test <stage> [-- files...]` and `repo stage typecheck <stage> [files...]` (warm overlay at `~/.l/<4hex>/st-<lane>-<6hex>`, live plus stage, real folders for ✏️s/.🧬semio/🌎️hub, same markers/aliases/harness as the land check, one process at nice 10). Never edit live files to run a test, not even briefly. Until it lands, run it from a land overlay: see `/Users/ueli/semio-wave-sp/1201/L13/boot.ts` and `selfhost.ts`.
