# Replica sweep fix (2026-12-18)

## Root cause
- `sweep-lost` (`meshSweepLostV1`, mesh sidecar) is a dumb executor: it moves whatever rows the caller names under `.cache/f/lost/<stamp>/`. It had no notion of live source (only path confinement, protected roots and an optional size/mtime match, which is satisfied by unchanged live files).
- The only caller is the coordinator script `OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/sweep-plan.ts`. "Lost" there means: listed on the target but absent from the coordinator's own scanned tree (scanned up to 6 minutes earlier). A coordinator tree that lags the fleet makes recently published live files look local-only (the ticket's own finding 2 describes the same failure after a rebaseline). Those rows carry accurate stat data, so the gate moved ~800 live files.

## Fix (gate guard)
- `lostSweepV1` now asks a new port `tracked(worktree)` (read-only `git ls-files -z --cached`, NFC compared) and never moves a tracked path: counted as `live` in the report, regardless of what the caller listed. No git index means no guard (not the case on a replica worktree).
- `ports` may be passed partially (merged over the defaults).
- Not fixed in the gate: the list computation lives in the ticket script outside the code base; the guard makes a stale list harmless. Caveat: content-differing tracked files (`SWEEP_DIFF=1`) are now refused too, so that mode needs the native rebaseline instead.
- The deployed gate only changes after a seal and adopt of the new gate version (not done here; the daemon was left running).

## Files
- `.../🔁️replica/🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs`, `🟨️.d.mts`
- `.../🧺️lost/🧪️tests/🟦️.ts`, `🧫️fixtures/🔣️.json` (`liveSweep` vector), `🐍️oracle/🐍️.py` (independent check)

## Test
`bun test` on the lost tests: 10 pass; mesh suite 54 pass; Python oracle 30 checks, 0 mismatches.
