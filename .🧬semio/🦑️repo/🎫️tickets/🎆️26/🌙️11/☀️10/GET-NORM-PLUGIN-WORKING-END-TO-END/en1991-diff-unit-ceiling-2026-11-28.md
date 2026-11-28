# EN 1991 Diff Unit Ceiling (2026-11-28)

## Cause

`semio_s_artifact_norm_en1991_diff` (one 98 KB `🦀️.rs`, 34 `row_patch!`/`list_delta!` families plus the `En1991Diff` algebra) peaked at 1,827 MB in a wasm prototype build (library budget 1,536 MB, not on the carving list). It is in the closure of the Eurocode component publication.

## Carve (en1993 `🔺️diff/🧱️rows/*` precedent)

Row patches, key extractors and keyed deltas moved verbatim (script `en1991-diff-carve.py`, in this folder) into five row-group crates under `…/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧱️rows/<group>/📦️packages/🦀️rust`:

| crate (`semio-s-artifact-norm-en1991-diff-rows-…`) | row families |
|---|---|
| `gravity` | FloorArea, SelfWeightElement, LoadDispersal, RotatingMachine |
| `atmospheric` | RoofArea, RoofSurface, Placement, WindFace, WindBridge, DynamicElement, SnowGuard, ThermalSection |
| `accidental` | AccidentalCase, ImpactAction, InternalExplosion, HelicopterLanding, TieRun, FallingLoad, SupportCollision, LocalFire, DustExplosion |
| `traffic` | BridgeLane, SpecialVehicle, Footbridge, RailDynamic, DerailmentCase, RailLoadGroup, RailDerailment, FatigueModel |
| `execution` | ConstructionStage, ConstructionLoad, ExecutionImperfection, CraneHoist, BulkSolid |

`semio-s-artifact-norm-en1991-diff` keeps `En1991Diff` and its algebra and re-exports explicitly (CLAUDE.md): five `pub use <rows crate>::{…}` lists of the 68 row names that the diff algebra and callers use (all `En1991*Delta` and `En1991*Patch`; no caller uses the key, removal, insertion, relocation or modification names). No caller changed. Callers were not switched to the row crates because about 100 mutation crates would each need a new dependency.

## Files

- New: `🧱️rows/{🏢️gravity,🌬️atmospheric,💥️accidental,🌉️traffic,🏗️execution}/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`; `en1991-diff-carve.py` (ticket).
- Updated: `🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml` of the diff crate (five dependencies, `test-support` features, dev-dependencies with `test-support`); `🏋️en1991/Cargo.toml` (five members, five workspace dependencies); `🏋️en1991/📦️packages/🦀️rust/📜️script.ts` (three package lists); `Cargo.lock` of en1991, hub, fixture-sweep and the norm bridge (five packages and the diff dependency list each); `📋️build-owners.json` (five owner rows).

## Peaks (one worker, `repo capacity run --memory=2400 --cpu=1`, `build --target wasm32-wasip2`, exit 0, 735 units)

| unit | peak (MiB) | wall |
|---|---|---|
| `…diff_rows_accidental` | 842 | 43 s |
| `…diff_rows_atmospheric` | 801 | 55 s |
| `…diff_rows_traffic` | 771 | 35 s |
| `…diff_rows_execution` | 602 | 29 s |
| `…diff_rows_gravity` | 544 | 78 s |
| `semio_s_artifact_norm_en1991_diff` (residual) | 548 | 7 s |

Every unit is below 1,536 MB with at least 694 MiB margin (uncarved: 1,827 MB).

## Not done: `check --tests`

Not verified. After the build above, every `repo cargo` run (`check`, `check --tests`, and the same `build` that had succeeded) failed in "Native Cargo owner preparation" (the preparation observation file is missing). The coordinator named it an environmental cache regression owned by another agent, so I stopped debugging. The failure also hit `check` without `--tests`, and the en1993 control run was stopped before it finished. Retry once that agent reports a fix:

`repo capacity run --memory=2400 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --offline --locked --tests -p semio-s-artifact-norm-en1991-diff -p semio-s-artifact-norm-en1991-mutations` (from the en1991 workspace dir).

The test `🧪️tests/🔬️unit/🦀️.rs` uses `semio_s_artifact_norm_en1991_diff::*` (`En1991Diff`, `En1991FloorDelta`), which stay exported; it is expected to compile.

The generated folder of this ticket was removed by a peer; logs of the passing build were lost, and the peaks above are from the `miss` records read with `en1995-peak.py`.

## Update

Explicit re-exports applied after the measurement (not rebuilt). A `check --tests` retry after it failed again in owner preparation (same environmental error); still unverified.
