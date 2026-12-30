# Native straight section station edit owner

The proposed IFC4.3 owner admits exactly two ordered length-valued stations on an authored straight horizontal two-point polyline. The selected occurrence must directly own its only Body representation and sectioned solid. Each linear placement and distance expression must have a unique incoming reference from its expected owner. A reusable representation map, shared distance or ambiguous owner suppresses the edit.

The native command replaces only the two authorized `IfcPointByDistanceExpression.DistanceAlong` typed values. Both changes form one retained history entry. A no-op produces no modifications. Valid endpoints satisfy `0 ≤ first < last ≤ directrix length`. The entered measurements use native project length units and control check-points cover both source indexing and reference ownership.

The neutral source starts at stations 2 and 8. Editing to 1 and 11 changes only #35 and #36. The actual IFC geometry extends from `[6,5,1]` to `[16,9,3]`, independently confirmed by Three.js. Undo and Redo recreate the corresponding model geometry. Shared native authority and invalid inputs refuse. The owner tests passed 2 cases and 18 assertions in `20261230T014024617Z-64572-gbjf1c`. The retained lexical export preserves the original BOM, line endings, comments and every unrelated source token (`20261230T014729166Z-86429-z0iy8l`). WebIFC 0.0.81 independently reopened the exported source, confirmed only #35 and #36 changed out of 26 records and measured 80 m³ (`20261230T014801620Z-88112-jx3oaz`, SHA-256 `e0f5c46bdaea3a9bac5767370a7bc2c84e8c78b97120fa51cb9a934aafa46edd`). Browser adoption remains in development.

[Native fixture vector](ifc-section-station-edit.json)

The refined lexical-plan change passed 17 existing typed-property, unset, text and ratio source cases and 148 assertions (`20261230T015020546Z-94905-twxa63`). The public earlier-edition source plan keys are preserved.
