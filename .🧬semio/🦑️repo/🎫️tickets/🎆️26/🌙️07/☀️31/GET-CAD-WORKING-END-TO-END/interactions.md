# Interactions end to end

Law `every_interaction_commits_the_result_its_fixture_declares` (63 cases, all 60 catalog interactions) drives each interaction from `start` to its commit through the generic interpreter the way the app loop does (commit the moment the session is committable; a caller resumes and commits after its callee), then measures the persisted objects and topology (re-imported through a fresh kernel). Fixture, language-agnostic: `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json`. Oracles: stdlib closed forms `🧪️tests/🌐️languages/🧮️commit-geometry/🐍️.py` (`--check` passes) and brepjs/OCCT in the cad-js vitest project (`…/🧪️semio-tech-cad-js-brepjs/🧾️interaction-commits`, same fixture).

## Run results
- Rust `cargo test -p semio-s-artifact-cad-cad-interaction --lib` (target dir `/Users/ueli/t/cad-test-int`): 23 passed, 1 failed. Commit table: **pass**. `every_model_definition_interaction_drives_to_a_commit_outcome`: **pass**, 60/60 reach a committable state (was 57; 5 stopped). The one failure, `every_interaction_asset_on_disk_is_embedded`, died with `Interrupted system call (os error 4)` reading the assets directory under host load; re-runs did not complete (peers' framework edits kept recompiling), so it is **not confirmed green**.
- brepjs/OCCT vitest: 4 new tests pass (booleans incl. cylinder minus box; loft and one-rail sweep volume; extrusion volume, plane area, vertex distance; curve extrusion area).
- **Not run**: kit, transform, engagement command and editor crates (they compile only against settled framework edits; my edits there are uncompiled and untested), browser, `the_engagement_hud_counts_the_threaded_cad_selection`.

## Per-interaction table (all "pass" = the Rust commit table)
| Interaction(s) | Result | Asserted | Independent oracle |
|---|---|---|---|
| `solid.booleanUnion` | pass | consumed 2, 1 created, V=15, bounds | stdlib + brepjs |
| `solid.booleanIntersection` | pass | V=1, bounds | stdlib + brepjs |
| `solid.booleanDifference` (boxes; cylinder minus box) | pass | V=7; V=2π (1e-3) | stdlib + brepjs |
| `edit.split` (box by plane; curve by curve) | pass | 2 halves V=8, bounds; 3 bars, 2 wires, L=7 | stdlib |
| `edit.trim` (curve) | pass | L=5, bounds | stdlib |
| `edit.join` | pass | 3 curves to 1 wire, L=6 | stdlib |
| `edit.explode` (curve; box) | pass | 2 wires L=7; 6 sheets area 6, bounds | stdlib |
| `edit.fillet`, `edit.chamfer` | pass | L=2+π+3 (2e-3), L=5+2√2, bounds | stdlib |
| `surface.loft` | pass | V=28 (prismatoid), bounds | stdlib + brepjs |
| `surface.sweep1` | pass | V=5, bounds | stdlib + brepjs |
| `surface.sweep2` | pass | V=5, size 1x1x5 (placement differs from sweep1: rail B only steers) | stdlib |
| `surface.networkSrf` | pass | area 9, bounds | stdlib |
| `feature.offsetSurface` | pass | area 16, bounds at z=3 | stdlib |
| `feature.extrudeWire` | pass | V=24, bounds | stdlib + brepjs |
| `surface.extrudeCrv` | pass | area 6, bounds | stdlib + brepjs |
| `entity.createAnchor` | pass | marker at hit point, host in `host.<kind>` slot | stdlib |
| `measure.distance`, `measure.area` | pass | √27, 16 | stdlib + brepjs |
| `curve.construct`, `surface.construct`, `energy.energy.constructBasePlate` | pass | callee then caller commit (`objects`,`delegated`[,`objects`]); line L, plane, 5-by-3 style slab 0.25 thick | stdlib |
| `primitive.box`, `solid.sphere`, `solid.cylinder`, `surface.plane`, `curve.line`, `curve.polyline`, `curve.circle`, `curve.arc`, `curve.controlPointCurve`, `curve.interpolateCurve` | pass | exact origin/extent or length, bars, wires | stdlib |
| `transform.move/copy/mirror/rotate/scale1d/scale3d` | pass | outcome kind only | none |
| 11 `building.building.place*`, 5 `energy.energy.construct*` (not base plate), 4 structure, 3 FEM | pass | outcome, 1 object | none (count only) |

## Notes
- Source check of the Sep notes: the 17 `Unsupported` families, the 3 choosers, `measure.area` and `surface.extrudeCrv` were real and are fixed (`Unsupported` removed; `Replace`, `Measured`, `Delegated`, `Rejected(reason)`). HUD `N selected`=0 is stale: the framework projection already passes the live interaction (`window_engagements_with_request_context`).
- Real defects found: `command.addSelection` ignored `key`; kernel `volume` of a lofted solid does not finish in minutes (quadrature), so loft/sweep volume uses the tessellated divergence volume (`volumeBy: mesh`), cross-checked by brepjs; kernel `split` only accepts certified box/cylinder/cone, so split/trim of boolean results are rejected with the kernel's reason; kernel `coons_patch` is an untessellable bare surface (replaced by a sewn planar-triangle Coons shell, exact on planar patches); `extrude_wire` needs closed profiles (curve extrusion builds sewn quads).
- placeBeam/placeRailing assets now commit with `placeBeamFrom2PointsAndHeight`/`placeRailingFrom2PointsAndHeight`.
- Limits: join handles curves only; explode handles planar solids and curves; fillet/chamfer size defaults to half the shorter leg; fillet and chamfer have no brepjs counterpart (no 2D curve fillet there).
- Files: interaction crate (`🦀️.rs`, `🧲️scene`, `🧱️results`, `〰️curves`, `🔀️solids`, `🌀️surfaces`, `📏️measures`, tests, fixture, oracle), `🎬️interaction-spec/🦀️.rs`, kit, transform tool, engagement commands, scene-compute (anchor mesh kind), `placeBeam`/`placeRailing` assets, cad-js brepjs part (`🧾️interaction-commits`, suite registration), `interactions-run-loop.sh` in the ticket.
