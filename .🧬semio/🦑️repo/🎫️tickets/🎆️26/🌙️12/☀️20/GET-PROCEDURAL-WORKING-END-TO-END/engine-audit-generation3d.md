# 🔎 Engine audit: generation3d (read-only)

Base path used below: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/` (abbreviated `G3D/`).
Standards subset: `G3D/🏅️standards/🔖️1/🪆️subsets/✳️any/` (abbreviated `S/`).
Brep registry: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧾️register-operators/`.

Severity: `wrong-result`, `missing-promised`, `missing-useful`. Items marked **unverified** were not confirmed by reading code end to end.

## Findings

| # | Sev | Finding | Evidence | One-line fix |
|---|---|---|---|---|
| 1 | wrong-result | Example "sphere-cut-with-torus" labels a slider "Torus Major Radius" but wires it to the **sphere** radius. The torus `major` port is unwired, so the torus always uses its default 2.0. | `S/📚️examples/🍩️sphere-cut-with-torus/🖼️assets/🍩️sphere-cut-with-torus/🗣️.dsl.semio:10` (`e100 slider_2@number->brep_prim3d_sphere_3@radius`), `:19` (label) | Wire `slider_2@number->brep_prim3d_torus_4@major`, or relabel to "Sphere Radius". |
| 2 | missing-useful | Scalar outputs cannot be shown in the 3D viewer. `preview_spatial_leaf` only accepts geometry/vertex/edge/face/shell/point/vector/plane/mesh and returns `None` for anything else. The sphere-cut example's `output-preview` displays a volume number, so nothing is drawn. | `S/🧵️preview-eval/🧊️preview-geometry/🦀️.rs:248-275`; example `…sphere-cut-with-torus…dsl.semio:14,24` | Render number/text outputs as a value card in the preview window. |
| 3 | missing-useful | Evaluation error text is never shown. The inspector reads `error` only as a boolean and shows the generic label "Evaluation failed". The graph window shows only "Error". | `S/✏️editor/📌️panels/🔍️inspection/🦀️.rs:194,201-203`; terminology `S/✏️editor/🗣️terminology/🦀️.rs:374,415`; flow window `S/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs:105` | Put the `error` string into the output row (and the flow-window tooltip). |
| 4 | missing-promised (docs) | Action descriptions promise show modes "graph" and "result". The real ladder is `shaded`, `shaded+edges`, `wireframe`, `points`. | `G3D/🦀️.rs:489` (setShowMode), `G3D/🦀️.rs:511` (cycleShowMode); ladder `S/✏️editor/🎚️config/🦀️.rs:71` | Change both English and German texts to the four real modes. |
| 5 | missing-promised (i18n) | Example widget labels are English only. The flow schema stores a slider label as a plain `String`, so the German UI shows English text for example widgets. | `…flow/…/🧬️schema/🦀️.rs:250,277`; e.g. `S/📚️examples/🍄️hexagonal-mushroom-column/🖼️assets/🍄️hexagonal-mushroom/🗣️.dsl.semio:20-22` | Store labels as a localized map or as terminology keys. |
| 6 | missing-useful | Second example roster. `setActiveExample` hard-codes nine options; the catalogue is a separate list. They match today but drift easily. | `G3D/🦀️.rs:363-374` vs `S/📚️examples/📚️catalogue/🦀️.rs:4-14` | Build the option list from `examples()`. |
| 7 | missing-useful | Mesh Workbench has no Rust test. Its test folder only has `🟦️.ts`, and the examples module's test list omits it. | `S/📚️examples/🦀️.rs:4-49`; folder `S/📚️examples/🥽️mesh-workbench/🧪️tests/` | Add `🧪️tests/🧩️example/🦀️.rs` and register it, as the other eight examples do. |
| 8 | missing-useful | Mesh Workbench's node named `preview` (`brep.mesh.toBrep`) has `preview=false`, so its B-Rep output is never displayed. The name suggests it is previewed. | `S/📚️examples/🥽️mesh-workbench/🖼️assets/🥽️mesh-workbench/🗣️.dsl.semio:24` | Set `preview=true` or rename the node to `toBrep`. |
| 9 | missing-useful | Export roster has no STEP, although brep registers `brep.io.exportStep`. Current formats: stl, obj, ply, gltf, las, dwg, txt. | `S/🚪️io/📤️export/🦀️.rs:61-69`; `brep.io.exportStep` in the brep `📂️io-operators` registration | Add a STEP leaf from the brep interchange, or document the limit. |
| 10 | missing-useful (unverified) | Boolean inputs are edited as free text with no input kind. Invalid text handling is not visible in the code read. | `S/✏️editor/📌️panels/🔍️inspection/🦀️.rs:183` (`editable_input` without `InputKind` for `boolean`); parsing `S/🧬️schema/🧬️mutations/🎛️change-widget-input/🦀️.rs:140` | Use a checkbox control and refuse non-boolean text in the editor. |
| 11 | missing-useful (unverified) | `add-widget` accepts `inputImage` and `variable` kinds. No inspector, viewer or evaluation path for them was found in the grep. | `S/✏️editor/🎮️commands/🧩️add-widget/🦀️.rs:76`; `Widget::InputImage` in `S/🧬️schema/💡️inferences/📐️geometry/🦀️.rs:166` | Implement both kinds or remove them from the roster. |
| 12 | missing-useful (unverified) | Wire type checking is not visible in generation3d. `nodeGraphEdit` calls `editor.connect_ports` with no value-type check in this area. It may be enforced by the flow host. | `S/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs:54`; host `S/🧬️schema/🧬️mutations/🦀️.rs:311-313` | Confirm the flow host rejects mismatched value types; add a test if not. |
| 13 | low | Demo script header is `semio generation.3d.cmd v1`. Every other header is `procedural.generation3d.*`. The test pins the same string, so the mismatch is consistent but inconsistent with the rest. | `S/✏️editor/📚️examples/🎬️demo-session/🖼️assets/🎮️.cmd.semio:1`; test `…demo-session/🧪️tests/🧩️example/🦀️.rs:7` | Rename to `procedural.generation3d.cmd v1` in file and test. |
| 14 | low | Mesh export of DWG is mapped to an AutoCAD 2004 (AC1018) writer for mesh data. Whether a 3D mesh written to DWG reads back correctly was not checked. | `G3D/🦀️.rs:221` | Add a round-trip test against an independent reader, or drop `dwg` from the roster. **unverified** |

## Verified OK (no finding)

- **Example operator ids and ports.** Checked all nine example DSLs against the brep and math registries: `brep.prim3d.*`, `brep.curve.polygon/rectangle`, `brep.solid.extrude/shell/fillet`, `brep.sweep.extrude`, `brep.surf.planarFaceWire`, `brep.bool.cut/fuse`, `brep.measure.volume`, `brep.mesh.box/inset/extrude/analyze/toBrep`, `math.vector` all exist. Port names match: `major`, `minor`, `radius`, `sides`, `width`, `height`, `wire`, `face`, `vector`, `thickness`, `openFaces`, `amount`, `distance`, `tolerance`, outputs `solid`, `wire`, `face`, `volume`, `meshOut`, `vectorOut`.
- **Mesh faces input.** The `faces` port of `inset` and `extrude` defaults to `[0]` (`brep/🥽️mesh/📇️registration/🦀️.rs:92`), so the Mesh Workbench example does not fail.
- **Undo/redo.** `mod+z`/`mod+shift+z` bound (`G3D/🦀️.rs:461-462`). Every typed mutation directory has an `↩️inverse`. Mutation features name report functions that exist.
- **Cascading delete.** `remove-widget` and `delete-selection` remove synapses and layout entries as one edit (`➖️remove-widget/🦀️.rs:18`, `❌️delete-selection/🦀️.rs:17`).
- **Inspector input scope.** Number, text, boolean, point, vector and plane are editable. Geometry, mesh and lists show a connect hint (`🔍️inspection/🦀️.rs:183-187`). This is intentional.
- **README limits.** The README's 100,000-vertex and 600,000-corner limits match `🚪️io/🔺️mesh-bridge/🦀️.rs:405,458-459`.
- **en/de labels.** `LocalizedLabel::native(en, de)` is required for action descriptions and export format labels (`G3D/🦀️.rs:61-69`, `:481-512`). The only JSON en/de mismatch is one test fixture (43 vs 44 keys).
- **Progress and cancel.** Preview evaluation has progress and abort paths (`preview-eval/📈️status-json/🦀️.rs:91`, `:77`). Not exercised at runtime.

## Not checked

- No runtime execution (per instructions: no builds, no tests).
- Incrementality of inference and preview: code paths exist; caching behaviour not traced.
- Flow-host behaviour for finding 12 and 11.
