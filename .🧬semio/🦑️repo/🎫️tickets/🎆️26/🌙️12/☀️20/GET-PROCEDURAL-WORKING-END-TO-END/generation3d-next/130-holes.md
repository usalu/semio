# 🕳️ 130: hole operators

Existed: no hole, counterbore or countersink operator (only certified concentric bore recognisers for rectangular stock). Added.

- `brep.solid.hole`, `brep.solid.counterbore`, `brep.solid.countersink`: `geometry`, `face`, `points` (empty: face centre), `direction` (zero: face normal), `diameter`, `depth` (zero: through all), `tipAngle`, plus the seat sizes. Angles in radians.
- Kernel `BrepOperation::Holes` (`⚙️engine/⏱️operation-jobs/🕳️holes`): one solid of revolution per point, cut by `BooleanFoldJob`. Operators are `Staged`, so the editor's retained path and the direct path run the same job with progress and cancel.
- Notices `hole.{pointMoved,directionFlipped,directionReplaced,repeated,missed,through,leavesBody,headDeeperThanHole,headIgnored,overlapping}`, English and German.
- Tests: `🧫️fixtures/🕳️holes` (16 analytic cases), Manifold oracle `🟦️.test.ts` (all 16 pass under Node with a shim, not under bun), Rust test beside it, four modelling-fixture cases.

Verdict needed: nothing compiled. Engine `holes_tests`, flow `🧭️modelling` and whole-ports laws, `bun test 🕳️holes`. The flow component manifest (`🧩️component/🔣️.json`) is generated and not regenerated.

Reviewer: check that the boolean cuts revolved tools (disk caps, cones, the counterbore annulus) on every fixture case and passes `validate`; that `RevolveJob` yields an outward solid for this winding; tilted and curved-face holes (lead above the face may cut walls that rise over it); `hole.leavesBody` and `hole.missed` come from point samples and can miss slivers; holes on a flush blind depth leave no zero-thickness face.
