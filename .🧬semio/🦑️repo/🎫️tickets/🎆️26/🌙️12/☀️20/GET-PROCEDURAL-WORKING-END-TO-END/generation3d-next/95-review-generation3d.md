# 🔎️ 95: review of generation3d code and notice delivery

The stack (00 to 90-wire-offset) applies to a scratch copy without rejects or fuzz, and `95-review-generation3d.patch` applies on top. Nothing was compiled or run. No 95-review-kernel or -flow patch existed when this was written.

## Two evaluation routes

- **Editor nodes** run flow operators (`brep.solid.*`, …). Notices travel as `$notices` → `DagNodeFacts::notice` (node footer, patch 00) and now also an inspection row "Adjusted / Angepasst".
- **generation3d's own `GeometryEngine`** (`brep.feature.*`, `analysis.*`, …) only serves the inference service. It has no canvas node, so `DagNodeFacts` does not apply there.

## Found and fixed

- The inference service result dropped every notice (`GeometryWidgetResult` had no field): added, with result schema and `warning` diagnostics. `validity` still depends on faults only.
- The TypeScript inference parser dropped `notices`.
- Split and section plane misses were silent: `SplitJob` and `SectionJob` report no job notices.
- Now wired: helix, interpolate, planar face from points, inside-out volume, centroid and mass properties, `mesh.convert.fromBrep`, split, section.

## Notice source → reaches the user

"Node" is the editor node (footer and inspection). "Service" is the generation3d inference result.

| Notice source | Node | Service |
|---|---|---|
| curve point, tangent, curvature, surface point, normal (19) | yes (retained and `evaluate`) | nothing to report: refuses outside the domain |
| split, section miss (16) | yes (retained and `evaluate`) | yes (fixed) |
| STEP import units, combined solids (01, 02) | yes (retained and `evaluate`) | yes |
| fillet, chamfer (10, 14, 26) | **no** on the retained job, which refuses instead; yes only via `evaluate` | yes |
| `filletVariable` | **no** (dropped in flow) | yes |
| offset, shell, draft (04, 07, 17, 18, 26) | **no** on the retained job (certified cases or refusal); `evaluate` only | yes |
| inside-out measures (25) | `evaluate` only | yes (fixed) |
| helix, interpolate, planar face, polyline (12, 13, 23) | `evaluate` only; retained refuses | helix, interpolate, planar face yes (fixed); polyline refuses |
| polygon side cap (23) | **no** (retained and flow limits not wired) | refuses above 256 |
| decimate (09) | yes (mesh operator) | yes |
| STL, OBJ, DWG export tessellation (24) | **no** | yes |
| `fromBrep` tessellation (24) | **no** | yes (fixed) |
| preview tessellation (24) | **no** (preview pipeline carries no notices) | none exists |
| curve overlaps (20) | **no consumer** | no consumer |
| OBJ repair (21) | left out of the batch | left out |

"`evaluate` only": whether the running app uses `evaluate` or the retained job for these operators was not established by running it. Both routes are in the brep flow extension, and `retained_geometry_job!` is declared for them.

## Still open

- Flow gaps in the table (rows with **no** or "`evaluate` only") belong to the flow owner.
- Switching language keeps a canvas footer in the old language until the next evaluation (`flow_carry_outcome` keeps the written line).
- Notices of nodes inside clusters are not carried (00).
- No test for the helix, interpolate, planar face, inside-out, `fromBrep` or service wiring. Added tests: plane miss notice, inspection notice line in EN and DE.

## Verdict needed

- Lock files: `semio-s-artifact-procedural-3d-editor-panels` now depends on `semio-framework-diagnostic`; regenerate the 5 `Cargo.lock` files that list it (composition, fixture-sweep, generation3d, procedural bridge, hub).
- Tests: generation3d brep-intersect, analysis-measure, brep-curve, brep-surface, mesh-convert, geometry-service, editor panels, terminology. The plane-miss test also exercises export of an empty compound, which I did not verify.
