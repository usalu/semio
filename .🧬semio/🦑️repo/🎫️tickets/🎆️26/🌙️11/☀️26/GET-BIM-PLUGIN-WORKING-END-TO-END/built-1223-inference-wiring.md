# 🔌️ Wiring of the inference crates on the private copy (2026-12-23)

Copy `~/.frz/features1223`, plugin `🏢️model`. Nothing was compiled or tested. Nothing inside `⛰️terrain` was edited.

## Wired
- Workspace members and `📜️script.ts` package list: roof-forms, units, georeference, foundations, winders, terrain.
- `stair-runs`: an L or U stair with `winders` > 0 and fewer winders than treads turns on `winders::fan` instead of its landing. `StairRun.winders: Option<WinderFan>` carries treads, `winder_angle`, `going`. `tread_ok` includes the winder going; `run_length` includes the walking arc. Winder treads are in the stair solid and in the plan (with the walking arrow along the arc).
- `annotation-layout`: feet-inch printing uses `units::format`; the local formatter is gone.
- Roofs: barrel, butterfly, gambrel and per-edge go through `roof_form`; errors map to the existing `RoofFallback` values.
- Foundations: `Solid(Foundation)` node (parents storey and, for a wall support, its layout) built with `SolidBuilder`; plan module `🗺️plan-linework/⚓️foundations`; plan and solid dependencies, `READS`, dirty regions, `element_storey`.
- Terrain: new node `Terrain(id)` (value `TerrainDrawing`: contours and surface, in `🗺️plan-linework/⛰️terrain`), `Solid(Terrain)` for 3D, contours and pad outlines in the plan of the lowest storey of each building on the terrain's site (site to building coordinates by `georeference::local_of`).
- Crate dependencies added in: storey-levels (winders), quantities (units), diff (roof-forms), plan-linework (foundations, terrain, georeference), inferences core (foundations).

## Sizes (bytes / files / lines; limits 262144 / 32 / 4000)
| crate | bytes | files | lines |
|---|---|---|---|
| diff | 98139 | 12 | 1673 |
| storey-levels | 87821 | 11 | 1559 |
| plan-linework | 207824 | 28 | 3740 |
| inferences core | 191954 | 9 | 2744 |
| quantities | 197690 | 16 | 3398 |

plan-linework is 260 lines below its limit.

## Missing or deviating
- Terrain is rebuilt from scratch whenever its record or a pad changes (no kept `TerrainModel`, no progress or cancel inside the node). This deviates from the registry row and matters for large surveys.
- A pad change re-evaluates the plan dependency of ground storeys; pad volumes, areas and refused points or pads are not reported (no projection field, no diagnostics).
- Terrain contours have no labels; the terrain solid is the surveyed surface, pads are not cut into it.
- `📦️bodies` (clashes, diagnostics) has no winder treads; winders have no riser boards or stringers.
- Stair-run text table and schema mirrors (`🔣️.json`, TS, proto, graphql) do not have `winders` on the run.
- No new tests or fixtures; `Cargo.lock` needs the repo lock stage. The `NodeKind` count is now 37; a test that fixes the count or the kind list will need it.
