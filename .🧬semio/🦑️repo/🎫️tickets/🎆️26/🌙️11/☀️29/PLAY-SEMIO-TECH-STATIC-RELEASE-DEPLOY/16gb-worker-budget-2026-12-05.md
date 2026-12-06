# 16 GB worker budget as the single source (2026-12-05)

Source of truth: `Policy.unitCeiling.classes["16g"]` in the admission schema
(`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`), read by `admission/🏔️ceiling/🟦️.ts`. No parallel schema.

## Values (MB)

| field | value | reasoning |
|---|---|---|
| hostMegabytes | 16384 | the build target: most of the fleet |
| osReserveMegabytes (new) | 6144 | host capacity policy at 16384: floor 12.5 % = 2048 plus interactive reserve 25 % = 4096; matches the 4-6 GB of OS and daemons observed. Law test: equals `hostFloor + hostInteractiveReserve`. Holdable by grants: 10240 |
| libraryMegabytes | 1536 | unchanged: one library unit |
| finalMegabytes | 4096 | unchanged: one serial final link (cold component forecast 6 GiB stays under holdable 10240) |
| graphPlanMegabytes (new) | 2048 | non-compiler item: the resident graph plan (orchestrator warden-killed at 1960 MB) |

Fit law: reserve + one final link + one graph plan + two library units = 6144 + 4096 + 2048 + 3072 = 15360 of 16384 MB (1024 MB headroom), so one unit at a time always fits.

## Wiring

- `repo limits`: memory, estimate and predict rows use `limitsUnitBudgetV1(crate)` (`🚧️limits/👷️worker-class`): the class library budget, raised to the carving / family / final-link budget of a listed unit. `limits.memory.ceilingMegabytes` (1536) stays in the limits JSON because the Rust fast path embeds it; a law test pins it to `libraryMegabytes` (follow-up: let the Rust read the class directly).
- Land gate (`🚉️land/🔬️gates`): refuses a change that newly pushes a unit over the budget: a predicted row (estimate, predict) over after the change in the overlay and either not over before (live root) or grown by more than `workerClass.growthBasisPoints` (200). Recorded peaks never refuse. Bilingual lines `land.over-budget` and `land.over-budget-new`. The baseline run happens only when a predicted row is over.
- `enforcement` stays `report` for the build. Exit criterion (`enforcementExit` in the schema, law test): flip to `fail` once no carving entry or final link measures above `finalMegabytes` (31 units today, per the audit).

## Tests

`🚧️limits/👷️worker-class/🧪️tests/🟦️.ts` with fixture and Python oracle; `unit-ceiling` test updated for the new class fields.
