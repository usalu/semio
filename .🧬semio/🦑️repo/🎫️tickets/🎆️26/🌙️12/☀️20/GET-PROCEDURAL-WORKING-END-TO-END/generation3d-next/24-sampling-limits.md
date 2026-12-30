# 🧵️ 24: edge sampling limits and deflection values (with the part of entry 3 the kernel owes)

## Changed
- Deflection ≤ 0: a thousandth of the geometry's largest extent is used. NaN and ∞ are still refused. Funded preview constructors stay strict.
- Segment and subdivision budgets keep the capped polyline (`SegmentLimit` removed). A hole under 3 points is skipped and counted (`DegenerateHole` removed). `InvalidDeflection` stays for non-finite values only.
- `TessellationReport` gains `requested_deflection`, `deflection`, `capped_edges`, `skipped_holes`; `max_chordal` now includes edges and curves. `adjustments()` returns typed `TessellationAdjustment`s (code, English, German).
- `ShapeValue::tessellate_reported` returns mesh and report; engine re-exports the report types. Tolerance 1.4 and `unconverged_faces` unchanged.

## Tests
Fixture `🩹️adjustments`, Rust test in `🔒️internal`, three.js oracle in `🔬️unit/🟦️.ts`. No test for the skipped hole. Nothing was compiled or run.
Verdicts needed: `semio-framework-3d-brep-tessellation`, `-shape-value`, `-engine`.

## Still to wire onto `00-result-notices`
`report.adjustments()` for: generation3d export STL/OBJ/DWG (`⏱️phased-job` `Pipeline::tessellate` drops the report), `mesh.convert.fromBrep` (`🔀️mesh-convert`), the preview tessellation, and the engine paths `tessellate_sync` and `📦️mesh-io` export.
