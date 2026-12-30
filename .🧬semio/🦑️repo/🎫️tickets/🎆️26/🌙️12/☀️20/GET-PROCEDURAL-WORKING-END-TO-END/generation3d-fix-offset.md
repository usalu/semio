# 🩹️ Fix: B-Rep offset, shell and draft

`O` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/↔️offset`. Nothing Rust was compiled or run.

## Findings (checked in code)

| Finding | Verdict | Evidence and fix |
|---|---|---|
| #3 draft sign ignores pull | **Confirmed**. Plane rotation used the SSI line direction. The cylinder branch also grew the radius along the pull and, with only two planes or fewer at a vertex, moved seam vertices to the axis. | Positive angle now removes material along the pull (same convention as `box_face_draft`). Curved faces, and drafts with curved neighbours, are refused (`draft.curved-face`). |
| #3 empty face list drafts all faces | **Confirmed, not intended**. `DraftJob::new` refuses an empty list, and drafting all faces of a capped solid always fails on the caps. | Fix is in the engine (diff below). |
| #4 Round on inward offsets | **Confirmed** (`with_default_corner`, `ShellJob::new`). | Round applies only to outward offsets; shells are always sharp. |
| #10 open rim silently skipped | **Mostly rejected**. A rim edge without another face is a seam or pole, where no wall is correct. | Only a real free edge now refuses (`shell.open-boundary`). |
| #15 sphere/torus/cone shells | **Confirmed**. `set_face_pcurves` gives both coedges of a seam one p-curve; closed torus seams got `t0 == t1`; cone apex moved along one azimuth's normal. | Complete sphere, torus and pointed cone are rebuilt as the same certified primitive with new sizes (sharp). Any other sphere/torus/cone face is refused early. Outward Round on a cone or on non planar/cylindrical faces is refused early. |
| #9 cancel/progress | **Rejected for these jobs**: all are `StagedOperation`s with counted units, cancelled by not advancing. **Open**: one NURBS offset refinement is a single unit. The `usize::MAX` sync driver is in the engine. | No change. |
| primitives #5 NURBS Z-normal fallback | **Confirmed** (both `unwrap_or(Vec3::Z)`). | `offset.nurbs-normal-undefined`. No test (the fixture schema has no NURBS solid). |

Found on the way and fixed:
- Shell and draft corners were solved with a regularization toward the world origin, wrong for a moved cylinder. Now a displacement from the old vertex (`solve_displacement`); contradicting faces refuse (`offset.corner-splits`).
- Rebuilt faces dropped `flipped` (bores lost their orientation).
- Mirrored (left-handed) radial surfaces offset the wrong way (`outward_distance`).
- Too large a thickness, distance or draft angle built inverted solids (`offset.edge-collapses`).

Behaviour changes: an outward offset torus must stay below the major radius; seamed surfaces outside complete primitives are now refused.

## Open
- Refusals are `OffsetRefusal` (code, English, German) but reach callers as `KernelError::Operation("<code>: <en> / <de>")`. A real typed variant needs a `KernelError` change in the representation crate.
- `axial_frame_transformed` (representation crate) looks wrong for a uniformly scaled cone; recognition requires a unit axis, so such a cone is refused.

## Diff needed (not mine)
In both `brep/⚙️engine/⏱️operation-jobs/🦀️.rs` and `brep/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs`, arm `BrepOperation::Draft`:
```diff
-                let faces = if selected.is_empty() { x.body.solid_faces(solid) } else { x.faces(&selected)? };
+                let faces = x.faces(&selected)?;
```

## Files
- `O/🦀️.rs`, `O/⏱️jobs/🦀️.rs`
- `O/🚫️refusal/🦀️.rs` (new)
- `O/🧪️tests/🧫️fixtures/⚖️offset-law/🔣️.json` (new)
- `O/🧪️tests/⚖️law/🦀️.rs`, `O/🧪️tests/⚖️law/🟦️.test.ts` (new)
- `O/🧪️tests/🔬️unit/🦀️.rs` (removed two `debug_*` tests; draft test now asserts the sign)

## Tests run
None produced a result. No test verdict exists.
- `O/🧪️tests/⚖️law/🟦️.test.ts` via MCP `test_file`, run `20261222T133057907Z-72180-3u4ibp`: exit 75 (no capacity), tests did not run.
- Same file via `one-local-run.py`: waited about 30 minutes for the shared lock behind other agents, then stopped by me before it started.

To run: `python3 "<ticket>/one-local-run.py" test-file --json -- '🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/↔️offset/🧪️tests/⚖️law/🟦️.test.ts'`

## Still needing a verdict
- `O/🧪️tests/⚖️law/🟦️.test.ts` (Manifold oracle for the fixture).
- `semio-framework-3d-brep-offset`: build and all tests (`law_tests`, unit tests; blend tests live in this crate too).
- `semio-framework-3d-brep-engine` and `semio-framework-3d-brep-native-registry`: build; `operation-jobs` fixture tests (draft, shell, offset unit counts and volumes).
- `semio-s-plugin-flow-brep`: `📐️original-faces.rs` (retained draft and smooth solid offset).
- The stdio brep `🐚️shell-orientation` law.
- Least certain in `law_tests`: `moved-cylinder-open-top` (the open cylinder rim path was never tested) and `solid_volume` accuracy on the cone and on sphere/torus shells.
