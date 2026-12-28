# Mobile Process placement

## Observed defect

On the existing Prototype, a 390 × 844 touch session opened Panel → Catalogue → Generic Saw — Cut → Place capability. Run `20261228T075126807Z-93872-c1xx27` showed the tool remained armed after Panel closed and during stationary touchStart. Moving the still-held finger by 35 × 15 pixels cleared the tool and changed the Workpiece canvas from `crosscut#1` revision 1 / 24 vertices to a new `step-…#0` revision 2 / 94 vertices, before touchEnd. The preview attribute remained absent. The touch move had committed at its starting point. The ticket probe `mobile-placement-probe.ts` retains the event observations; the Prototype was not modified.

## Change

The World3d engagement schema now declares opt-in `engagementTouchPreview`. Process authors it only for active one-point BladeCut, BoreDrill and CylinderAttach placements. Touch starts with a preview move, subsequent movement updates it, and release commits one point at its final valid position. OS pointer cancellation, pinch, or release outside the surface / with invalid coordinates dispatches ordered `engagementAbort`, clearing the Process placement without committing. The explicit policy leaves existing non-opted-in and full-drag gestures unchanged. The Process unit test covers inactive policy gating; it has not been run with a Rust compiler.

Current renderer source had delayed touch down until move crossed the drag threshold, then sent `worldPointerDown` before the move (`👆️pointer-and-drop/🔶️active-utility/🟦️.ts`); Process `🎮️commands/🌍️world/🦀️.rs` commits on that action. The prior plugin scan found CAD, Lowpoly and Remodel author the drag lifecycle, but absence of a drag flag alone is insufficient to change every other tool, hence the explicit policy.

## Verification

The language-neutral `engagement-gesture.json` vectors cover touch start, movement, release, OS cancel, pinch, and release outside. Ajv independently validates the gesture selection schema and Three.js computes the test rays. Red run `20261228T075532059Z-3040-5owe4g` failed the three new touch cases before implementation; outside-release red `20261228T075748946Z-7742-zhploo` exposed a stale-preview/invalid-commit edge. Final `repo tools exec --light vitest -- run --config` ticket config run `20261228T075810106Z-8759-oovp7z` passed 26 tests, including the existing full-drag and cancellation cases.

The updated Process and renderer have not been built into the Prototype and no new browser acceptance was run. End-to-end current build, including the Process Rust gate and painted preview, remains to be verified in the canonical Release.
