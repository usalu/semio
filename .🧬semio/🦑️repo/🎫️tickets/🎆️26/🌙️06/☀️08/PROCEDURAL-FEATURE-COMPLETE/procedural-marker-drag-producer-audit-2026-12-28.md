# Procedural native marker-drag witness

No honest authored movable-marker witness was found in the current Procedural generation3d examples. The edit, generate and viewer preview owners construct `World3dScene` through `world3d_scene` with camera, meshes, instances and selection; none supplies `vortices_json`. The shared sun helper sets only environment after `World3dScene::base`. A repository source search found `surfaceDropAction` in the World3d renderer, its neutral fixture, and Block3d, but not the Procedural plugin. Box Fillet and Mesh Workbench can provide actual mesh targets for other interactions; they do not establish an authored draggable marker or a `dropVortex` handler. A painted canvas alone cannot prove this gesture. This is a current-source finding; the still-building canonical package was not mounted or inspected.

Source boundaries:

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs:120` and sibling generate preview `:119`, viewer preview `:277`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/☀️sun/🦀️.rs:27` is the shared helper.
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌍️world/🦀️.rs:158` is a real but separate producer: visible representation × definition vortex, `fullId` = representation ID + `:` + vortex ID, `interactionId` = `vortex:` + vortex ID, and `surfaceDropAction = dropVortex` in select utility. This does not establish that Block3d is present or reachable in the Procedural release.

A genuine Procedural witness needs a product-owned authored marker with stable identity, position and direction, a `vorticesJson` record declaring its supported surface-drop action in an appropriate editing mode, a visible selectable target mesh, and a real action handler that durably applies `{id, position, normal, objectId, windowId?}`. It also needs a fixture with known starting marker, surface and expected result, plus an independent geometric ray/plane or Three.js oracle and saved-state/reload assertion. Rendering the host fixture or invoking a handler directly only proves the host boundary, not the bundled product. Existing component-level test `drags a marker over the drawn surface` covers that boundary, including the independent Three ray oracle; its synthetic ordering does not prove native orbit and R3F arbitration.

Read-only source inspection; no browser, build, server or older artifact was used.
