# 🔌️ 90: adjusted results on the notice contract

Order: 00, 01, 02, 02b, 02c, 09, 12, 13, 15, 15b, 16, 16b, 02d, 19, 20, 22, 23, 24, 25, 10, 14, 26-blends, 04, 07, 17, 18, 26-offset, 90-wire-kernel, -flow, -generation3d, -export, -offset. All apply with `patch -p1`; 21 is not in the stack.

## Parse errors in input patches, fixed in `90-wire-offset`
- 10: the closing brace of `impl BlendJob` is missing.
- 07: chained `!=` in `↔️offset/⏱️jobs` (`let flipped = …`).

## Wired
- Flow (retained job and `evaluate`): curvePoint, curveTangent, curveCurvature, surfPoint, surfNormal, split, section, STEP import (unit converted, solids combined).
- Flow `evaluate` only: polyline, interpolate, planarFace, helix, fillet, filletEdges, chamfer, chamferEdges, chamferAsymmetric, offsetSolid, shell, draft, volume, massProperties, centerOfMass (inside out).
- Flow decimate: by 09, now through `MeshDecimation::notice`.
- generation3d: every kernel operation job (features, offset, shell, draft, blends), STEP import, decimate, STL/OBJ/DWG export tessellation. `WidgetEvaluation.notices` and the inference record carry them.

## Still adjusts silently
- No UI reads `Generation3dWidgetRecord.notices`: generation3d's own widget results show no notice until the node display takes it.
- generation3d: helix coarsening, interpolate, planar-face flattening, inside-out measures (`analysis.*`), `mesh.convert.fromBrep` and preview tessellation, OBJ import repair (21).
- Flow: STL/OBJ/DWG export tessellation; `STEP import` placements on the retained path are refused, not adjusted.
- `filletVariable` in flow and the one-shot engine functions (`*_sync`) drop the adjustments.
- Curve/curve overlaps (20): no consumer. Lowpoly decimate keeps its two-language `Notify`.

## Verdict needed
Nothing was compiled; edited files only pass a rustfmt parse.
- `Cargo.lock`: `semio-framework-diagnostic` is new for brep contract, boolean, construction, offset, queries, tessellation, engine, mesh contract, STEP geometry and generation3d geometry value; regenerate the lock files.
- Tests: flow `every_wired_operator_reports_its_adjustment` (fixture `🔣️wired-notices.json`), generation3d brep-feature and brep-interchange. No case for the inside-out measures, the retained-job path, or generation3d decimate.
- `an_export_that_misses_its_deflection_reports_it` tessellates at deflection 1e-12 and relies on the segment budgets; watch its memory.
- No third-party oracle for the notice codes (the adjusted values have theirs in the entry patches).
