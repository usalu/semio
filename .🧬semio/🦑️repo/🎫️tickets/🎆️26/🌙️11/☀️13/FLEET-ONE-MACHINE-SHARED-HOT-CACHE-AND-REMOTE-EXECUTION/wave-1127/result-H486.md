# Result H486: m01 upload-entry-gone storm (wave 1201)

Stage: /Users/ueli/semio-wave-sp/1201/H486/stage (7 files under unit-cache). Worker logs of m01 are not on the server store (S/origins/g1-m01 holds only ring metrics), so the cause is derived from code plus H276/H105 probes of the same counter.

## Cause
1. A local hit of a never-shared unit enqueues an OFFER on every hit while `offeredV1` is false (`offerFleetUnitV1`). The drainer ended gone/stale/oversize/refused/unshareable jobs without ever settling the key, so each next hit re-offered the same unit, which ended gone again: one event per hit (a retry loop across builds, not inside the drainer). Only uploaded/already-stored/diverged-less paths marked it.
2. What makes the entries vanish while queued: the staleness retirement sweep (`retireStaleUnitsV1`, H276 measured 2059 retired in one sweep) removed entries whose jobs waited, and the spill prune (`pruneSpillV1`, H105 finding; its touch fix never landed) evicted spilled entries of waiting jobs.

## Fix
- Uploader: every terminal end (failed branch and expired branch) now marks the key settled, so a gone unit is dropped once, counted once (`upload-entry-gone`), never re-offered.
- Retirement removes the waiting jobs of the keys it retires (`dropSpooledJobsV1`) and counts each as `upload-entry-retired`: a typed, bounded drop instead of a later "gone".
- Spill prune takes `keepKeys` (`spooledLocalKeysV1`, the waiting jobs): their entries and objects are never evicted (`pruneSpillObjectsV1` passes it).
## Tests
New: uploader test (gone offer settled, counted once, spool helpers), spill-bound test (waiting entry kept). Run: uploader + spill-bound 20 pass before the last one-line edit, supersession 10/10; typecheck of touched files shows no new error in them (only the stand-alone tsconfig's missing node/bun types). No Python oracle: nothing table-shaped changed (planner untouched).
