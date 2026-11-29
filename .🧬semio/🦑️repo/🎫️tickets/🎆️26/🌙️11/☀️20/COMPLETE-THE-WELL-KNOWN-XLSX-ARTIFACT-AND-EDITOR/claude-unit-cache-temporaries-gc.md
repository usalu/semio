# Unit cache: stale compiler temporaries GC

Root cause: (1) `collectGarbageSingleFlightV1` and `collectRustImageV1` collected temporaries only when disk need > 0, so idle hours-old `z/` files stayed while space looked plentiful (gc.log `"temporaries":0`); (2) the holder rule kept every file newer than the oldest live holder's start, so a long-lived holder protected killed compiles' leftovers for the whole session.

Fix (all under `unit-cache/🧹️gc/🗑️temporaries/`, schema-first):
- Policy `staleMilliseconds` = 2 h (schema json). Rule: a file untouched for the stale age is garbage always (no need required, holders or not); under pressure the idle (30 min) and holder-start rules still apply on top (max of both). A holder of unknown start still keeps its whole lane (max safety). Per-file liveness re-check before each removal retained.
- `pressure` flag in planner input/schema, `collectTemporariesV1`; both GC entry points now always sweep (routine = stale only, need>0 = pressure rules); dry run reports all.
- `gc.log` `applied` now has `temporariesBytes`; en+de messages already carry bytes per lane and in the summary.
- Wrapper (`📜️script.ts`, `compilerTemporaryEnvironmentV1` in `🧵️lane`): rustc now runs with TMPDIR/TMP/TEMP = lane `z/`, so killed compiles without `-Z temps-dir` and linker scratch dirs land where the GC owns them.
- Tests (`🗑️temporaries/🧪️tests/`): oracle (python) and fixtures updated with stale-age and no-pressure vectors, random states include pressure; new cases for live-holder + killed compile, unknown holder, routine sweep, single-flight bytes, German report, env helper. `repo test-file`: temporaries 20/20, gc 17/17, lane 4/4, auto-reclaim 15/15.
