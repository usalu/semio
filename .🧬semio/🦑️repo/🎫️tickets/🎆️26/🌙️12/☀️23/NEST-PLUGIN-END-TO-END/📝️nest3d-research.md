# 🔎️ nest3d research for implementers

## Job (`InteractiveJob`, `🧰️framework/🔨️modules/🧵️job/🚦️clock-stride-and-job-protocol/🦀️.rs:31`)
- `step` has no input argument; no pause/resume in the trait. wfc fill (`…/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill`) is `mutating:false`, `rebase/reconfigure: Restart`: a document edit cancels and restarts it.
- Preview streams as parts into an ephemeral fold store; accept dispatches one mutation; cancel drops it.
- Plan for nest: job drains a shared in-process amendment inbox each step and calls `SpatialNester::amend`; check whether the tool-run policy can continue across commits, else supersede with warm start from the live layout.

## 3D viewport (editor emits data, host owns camera, picking, gizmo)
- Window: `SurfaceKind::World3d` + `World3dScene` (see wfc `🪟️windows/🧊️preview`, `OrbitPose`, `orbit_camera_json`).
- Picking: `pickTargetsJson` / `with_pick_filter`; host emits `worldPick` / `worldSelect`.
- Gizmo: `GumballConfig` (moveAxes, movePlanes, rotate) on `UnifiedGumball` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎬️Scene`); drag results arrive as editor actions, the editor maps them to amendments/mutations. See puzzle 3D `🎬️action/🔄️transform-work`.
- Section: `World3dScene.with_section(World3dSection::new(origin, normal).capped(tone))`.

## Storage
- wfc stores mesh inline or as `ArtifactChild<SemioMeshSnapshot>`. Limits: store item 1 MiB, retained command ~540 KB.
- stdio has STL (`decode_stl_auto`, `write_stl_ascii_facet`), OBJ writer, glTF; no 3MF.
