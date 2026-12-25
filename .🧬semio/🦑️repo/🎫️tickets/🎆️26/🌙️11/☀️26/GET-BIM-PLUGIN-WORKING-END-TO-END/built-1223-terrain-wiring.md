# ⛰️ Incremental terrain, winder mirrors and wiring tests (2026-12-23)

Private copy `~/.frz/features1223`, plugin `🏢️model`. Nothing was compiled; no Rust test ran; TypeScript was not type-checked.

## 1. Terrain held in the session
- New `🕸️model-graph/⛰️terrain` (inferences core crate, which now depends on the terrain crate): `TerrainStore` keeps one `TerrainModel` per terrain with the record and pads last fed. Point changes go in as `edit(upsert, remove)`, pad changes as `set_pad`. A changed boundary or contour interval (global) rebuilds that one model. Contours come from `tiles()` (polylines split per tile, no longer joined).
- `📡️session`: before the graph walk of a run, `prepare` spends `fuel × 16` units per slice and returns without touching pending diffs, held snapshot or settled revision. Progress: first half of the fraction of a funded run; `open_progress`, `check_progress`, `is_current`, `claim_background`, `step_background` know the preparing revision. Cancel stops the slices and keeps the built part. Runs whose demand needs no terrain skip it.
- The `Terrain` node reads the drawing the session lends it for the duration of the engine step; without a session (reference run, probe) it builds in one go. `drawing_of` is gone from `plan-linework`.
- Terrain crate: `RetireOwned` derived on the model types; quadtree children are a `Vec` (empty = leaf) for the recursive retirement.

## 2. Winders
- Mirrors: `winders` on `StairRun` plus `WinderFan`, `WinderTread` in the inference `🔣️.json`, `🟦️.ts` (types and parsers), `.proto`, `.graphql` and `🪜️stair-runs/🟦️.ts`. The text table serialises the run itself, so it needed no change.
- `📦️bodies::stair_outlines` adds every winder tread to the clash and diagnostic body.

## 3. Tests
| feature | fixture and oracle | Rust test in |
|---|---|---|
| winder runs and clash outlines | `🪜️stair-runs/🧪️tests` (new) | stair-runs unit |
| feet-inch labels | `🪧️annotation-layout/🧪️tests` (new) | annotation-layout unit |
| barrel, butterfly, gambrel, per-edge solids | `🧊️element-solids/🏠️roofs/🧪️tests` (new) | roofs unit |
| foundation node solid | existing foundations fixture | session unit |
| held terrain equals fresh, monotonic progress | none (compared with fresh inference) | session unit |

`python3 -I` passes for the three new oracles and for winders, units, roof-forms, foundations and terrain. Shapely/Pint paths are used only where installed.

## Open
- `surface()` still walks all triangles once per changed terrain (not sliced); there is no per-tile surface.
- A new session or a background slice shows the preparation share and then the node fraction of the following run; the two are monotonic only within one funded run.
- The session holds the terrain model and record outside the 256 MiB cache budget.
- Pad volumes and refused pads are still not reported.
- `plan-linework` measures 3952 of 4000 lines and 30 of 32 files (other agents' additions; this work removed lines there). Inferences core: 2915 lines, 200421 bytes, 10 files.
- `Cargo.lock` needs the repo lock stage (new core → terrain edge).
