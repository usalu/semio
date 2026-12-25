# A component build alone in its lane is treated as shared

Status: confirmed, **not fixed** (the fix needs compiled Rust, so nothing was edited). 24 December.

## Cause

`Policy.unitLocks.laneEnvironment` is `SEMIO_UNIT_CACHE_LANE`, and both implementations expect the build directory to be `<root>/l/<that value>`:

- TypeScript: `🎟️admission/🔁️tempfail/🟦️.ts` `unitLocksSharedV1`
- Rust: `🎟️admission/🦀️.rs` `unit_locks_shared` (names and `"l"` written out)

That variable is only the event-log label. A native build sets it to the constant `g` (`compilerWrapperEnvironmentV1`, `🎟️admission/🟦️.ts:1355`; `prototype-00` is the pass id, not this variable). The lane is in `SEMIO_UNIT_CACHE_LANE_ROOT`, as `💾️store/🟦️.ts` `poolLaneV1` already states.

Shown with the environment the launcher builds: `lane "g"`, `laneRoot = build = <root>/l/pdaba95`, `unitLocksSharedV1` = `true`, expected `false`. A component build log (`.cache/energy-goal/c1.txt`) shows its build directory is such a lane (`…/m/u/l/pdaba95`).

The same rule drives all three 120 s limits: broker queue (Rust), slot wait (`⏳️admit`), refused unit (`🔁️refused-unit`). Grant growth has no rule of its own for this.

## Fix (one change across both languages)

1. `🧬️schema/🔣️.json`: `unitLocks.laneEnvironment` → `laneRootEnvironment: "SEMIO_UNIT_CACHE_LANE_ROOT"`.
2. Alone only if the build directory equals the lane root **and** the lane root lies directly under `<root>/l`. The second condition keeps a fresh generation or another shared directory shared.
3. Same rule in `unit_locks_shared` and in `🧪️tests/🔐️unit-locks/🐍️.py`.
4. `🧪️tests/🔐️unit-locks/🔣️.json`: rows carry `SEMIO_UNIT_CACHE_LANE_ROOT`; add the failing case `alone: the label is not the lane` (`LANE: "g"`, lane root = build = `/s/u/l/pf4377`, `waiterPossible: false`) and `shared: the lane root lies outside the pool`. The Rust test asserts the number of cases (4) and needs the new count.

## Tests on the unchanged code (`repo test-file`)

`🔐️unit-locks` 6 pass, `🔁️tempfail` 11 pass, `🔁️refused-unit` 18 pass. They pass because the fixture sets the label to the lane id, which no native build does. The Rust test was not run (no cargo).
