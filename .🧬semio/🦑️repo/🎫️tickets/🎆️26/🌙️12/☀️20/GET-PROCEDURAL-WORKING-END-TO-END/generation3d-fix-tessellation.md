# 🔺️ Tessellation and mesh-to-B-Rep fixes

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `TESS` = `B/💡️queries/🧩tessellation`, `MIO` = `B/⚙️engine/📦️mesh-io`.

No Rust was compiled or run. Signatures, imports and borrows were checked by reading definitions only.

## Findings

| # | Verdict | Evidence and action |
|---|---|---|
| mesh 1 | confirmed | `MIO` keyed vertices on `f64` bits and used `Tol::DEFAULT`; `tolerance` was only validated. Both import paths (`advance` and `🏗️original-import`) now weld through `weld_point` (grid cells of edge tolerance/√3), drop triangles that collapse within the tolerance and stamp `Tol::new(tolerance)` on vertices and edges. |
| mesh 2 | **rejected** | A third use of an edge was already refused before `boundary_edges -= 1` in both paths (`*uses >= 2`, `*count != 1`), so no underflow. Only the refusal text is now English and German, with a fixture row. |
| mesh 5 | confirmed | `🧊️face-meshing` did `continue` on an inner loop under 3 points. Now `TessellationRefusal::DegenerateHole`. |
| mesh 6 | confirmed | Caps stopped silently and `max_chordal` was never compared. Now refinement probes edge midpoints and the centroid, takes the pole `u` from the other corners, and a curved face that misses the deflection (beyond the model's own boundary gap, measured against the closest surface point) is refused as `DeflectionUnreachable`. The report is measured before pole welding: after it, the welded pole's arbitrary `u` gave false deviations. NURBS edge sampling that hits its depth cap refuses too. |
| mesh 7 | confirmed | Angular tolerance 1.4 → 0.5 rad; pole normals are ignored by the angular test. It is still a constant, not an input. |
| mesh 13 | **rejected** | Faces keep their own vertices for hard edges, but share bit-identical edge samples, and the named consumer `fromBrep` (`indexed_triangle_job`, `🔁️reconstruction` phase 0) already welds positions by bits. The new Rust test asserts this watertightness. |
| mesh 14 | confirmed, not done | `tessellate_job_sync` still refuses bare non-planar surfaces in the one-shot path; only the funded preview meshes them (`for_surface_patch`). Routing it needs a new `TessellationInput` variant that drives the funded patch. |
| mesh 15 | confirmed | `deflection.max(1e-9)` removed. Non-finite or non-positive values refuse (`InvalidDeflection`); more than 200 000 segments per curve refuses (`SegmentLimit`). `sample_edge_polyline` now returns `Result`. |
| io 2 | confirmed | STL, OBJ, GLB and mesh export used `shapes.first()`. `export_solid_*` now take `&[SolidId]`; the engine passes every solid, with compounds expanded. |
| io 11 | confirmed, not mine | The clamp is in `B/💡️queries/📏mass-properties`, not in healing-exchange. Diff below. |

## Behaviour changes to watch

- Curved faces get more boundary segments at coarse deflection (cylinder of radius 1 at 0.1: 7 → 13). Any fixture that pins triangle counts of curved shapes needs a new verdict.
- A boolean or imported curved face whose refinement cannot converge now fails instead of returning a coarse mesh.
- Import tolerance now merges features smaller than it.
- Not handled: T-junction needles (height under tolerance, corners farther apart) are still imported or refused as collinear, not split.

`fix-tessellation/refinement-convergence.py` is a Python port of the triangulation and refinement. With 0.5 rad and the centroid probe, cylinder, sphere, cone and torus met their deflection in at most 13 passes (cap raised from 8 to 32). It is a port, not the Rust.

## Files changed

- `TESS/🦀️.rs`, `TESS/🚫️refusal/🦀️.rs` (new), `TESS/⏱️tessellation-job/🦀️.rs`, `TESS/🧵️edge-sampling/🦀️.rs`, `TESS/🧊️face-meshing/🦀️.rs`, `TESS/🔺️triangulation-and-refinement/🦀️.rs`
- `TESS/🧪️tests/🔬️unit/🦀️.rs`, `…/🔬️unit/🟦️.ts`, `…/🔬️unit/💧️watertight/🦀️.rs` (new), `…/🧫️fixtures/💧️watertight/🔣️.json` (new)
- `MIO/🦀️.rs`, `MIO/🏗️original-import/🦀️.rs`, `MIO/🧪️tests/🔬️unit/{🦀️.rs,🔣️import-rollback.json}`, `…/🔬️unit/{🔣️weld.json,🔙️weld.test.ts}` (new)
- `B/⚙️engine/🩺️healing-exchange-and-tessellation/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/📐️tessellate`: unchanged.

## Diff needed outside my paths

`B/💡️queries/📏mass-properties/🔁️loop-areas-and-volume-moments/🦀️.rs`, lines 17 and 112:

```diff
-            let (m, _err) = loop_moments_of(surface, flipped, &boundary, chord_tol.max(1e-5), &[IDX_AREA]);
+            let (m, _err) = loop_moments_of(surface, flipped, &boundary, chord_tol, &[IDX_AREA]);
-            let (m, _err) = loop_moments_of(surface, flipped, &boundary, chord_tol.max(1e-5), wanted);
+            let (m, _err) = loop_moments_of(surface, flipped, &boundary, chord_tol, wanted);
```

The volume caller already asks for 1e-6, so refusing below 1e-5 would break it. Check quadrature cost and convergence after honouring it, and refuse on `_err` above the request.

## Tests

**No test has produced a result.** One local `repo test-file` run of the three TypeScript files, run `20261222T135608643Z-65699-7pxpbh`, exited 75 before any test started (kernel promotion in flight, no sealed group). A retry was still waiting when I stopped it to finish. No `repo fleet` run was started.

TypeScript files needing a verdict:

- `TESS/🧪️tests/🔬️unit/🟦️.ts`
- `MIO/🧪️tests/🔬️unit/🔙️weld.test.ts`
- `MIO/🧪️tests/🔬️unit/🔙️import-rollback.test.ts`

New Rust tests: `TESS/🧪️tests/🔬️unit/💧️watertight/🦀️.rs` (three tests), and in `MIO/🧪️tests/🔬️unit/🦀️.rs` the four tests after `weld_fixture`.

## Verdicts still needed

- `semio-framework-3d-brep-tessellation`: library, test target `tessellation` (includes `watertight`) and the internal tests.
- `semio-framework-3d-brep-mesh-io`: library and unit, preview and original-stl tests.
- `semio-framework-3d-brep-engine`: library and its api, shape-values, session-laws, operation-jobs, retention and companion tests.
- Behaviour dependents: the Cargo packages of `B/🛠️operations/🔀️boolean`, `B/💡️queries/🔎️analysis`, the stdio semio `🧊️brep` tests, the generation3d geometry tests, the Flow `brep`, `brep/🥽️mesh` and `brep/📐️tessellate` extensions, `spatial-kernel` session, and the cad and process3d geometry tests.

## Follow-up: the weld could tear or collapse a mesh (2026-12-22)

Nothing was compiled or run.

- `MIO/🧲️weld/🦀️.rs` (new) plans the weld before any topology exists, one item per step, in two exactly reserved buffers, in both import paths. It replaces `weld_point`.
- Tolerance `0` (`AUTOMATIC_WELD`) is now the default: a quarter of the shortest edge, at most 1e-5 and at least 1e-9 of the bounding diagonal (floor 1e-12 of the largest coordinate). A given tolerance stays exact.
- Corners of one face are never merged. Welds that would give an edge a third or same-direction use, flatten a triangle or pinch two fans at a vertex are undone.
- Area-free triangles are dropped instead of refused. A tolerance too fine for the coordinates welds identical points only instead of refusing. Non-manifold input is still refused.
- `WeldReport {tolerance, welded, unwelded, dropped}` comes from `MeshImportCursor::weld_report()` and `import_triangle_mesh_welded`.
- Defaults set to `0`: generation3d `brep-interchange` and `mesh-convert` catalogues, flow `importStl/Obj/Dwg` and `toBrep`, CAD imports.
- Still needed: `GeometryHandle`, the flow operators and the generation3d widgets cannot carry the report. Engine `import_*_sync` and `BrepKernel::import_*` need a report-returning result, and the callers a notice in English and German.
- Generated descriptors or catalogue snapshots that pin the old defaults need regeneration. Import now takes more steps, so fixtures that pin step counts need a new verdict.
- Tests added, not run: `protected` and `automatic` rows in `🔣️weld.json`, two Rust tests, two TypeScript oracle tests.
