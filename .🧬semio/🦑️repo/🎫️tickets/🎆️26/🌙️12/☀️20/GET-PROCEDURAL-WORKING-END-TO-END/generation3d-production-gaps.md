# 🧊️ generation3d: production gaps (23 Dec)

**Everything here is read from source, nothing was executed or seen in a browser.** State = live tree plus stacks B, C, D.
Base: two Haiku audits, then spot checks by the gen3d session. **checked** = the session opened the evidence itself. **audit** = only the subagent did; several of its "missing" verdicts were wrong (standard views, projection switch, auto-fit), so confirm before building.

Paths: `G3` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d`, `E` = `G3/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`,
`NG` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph`, `W3` = the sibling `🌐️World3dHost`.

| # | Gap (what the user cannot do) | Where | Evidence | Verified |
|---|---|---|---|---|
| 1 | Hide one node's geometry in the preview. `P` in the graph sends `setPreviewOff`; generation3d declares no such command, so nothing happens. | G3 editor | `NG/⌨️keymap/🟦️.ts:58`, `NG/⌨️flow-keys/🟦️.ts:152`; no `previewOff` anywhere in G3 | patch `420` written, not compiled |
| 2 | Import a real CAD or mesh file. An imported file may take at most 30 720 request-weighted bytes (about 23 KB of binary STL) and 64 KiB of payload. Needs content references (design in `content-reference.md`, not built; shared with 2D). | io, shared content module | `generation3d-next/300.md:22`, `421.md` | checked (notes), limit not exercised |
| 3 | 3MF export and import. STEP is in the format lists since `415`. | G3 io | `generation3d-next/425.md`, `426.md` | patch written, not compiled |
| 4 | See a node's output values (data panel / watch). Nodes show a status and message, the inspector shows parameters. | editor panels | `E/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs:98`, `E/📌️panels/🔍️inspection/🦀️.rs` | patch `422` written, not compiled |
| 5 | Disable or bypass a node. No concept in the graph model. | shared graph + flow engine (parent) | no match for bypass/mute/disable as a node state in NG or the editors | audit |
| 6 | Rename an ordinary node. `F2` renames clusters only. | NG + editor | `NG/⌨️flow-keys/🟦️.ts:90-92,143-144`; row set in `🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/🦀️.rs:161-171` | checked (row set) |
| 7 | Add comments and frames. The row set has `moveFrame` but no create or edit row. | editor | same row set | checked |
| 8 | Document length unit (mm, cm, in). STEP export is fixed to millimetres. | schema, io, kernel | `G3/…/🚪️io/📐️geometry/💾️brep-interchange/🦀️.rs:108` | audit |
| 9 | Frame selection or all without knowing the keys (Shift+1, Shift+2 exist in React; no button, no wgpu twin). Patch `424`. | W3 (shared) | `generation3d-next/424.md` | patch written, not compiled |
| 10 | Slider min, max, step and precision editing, unit suffix. | NG + editor | `NG/🎛️operator-inputs/🟦️.ts:20-22,81-83,98-100`: values come only from the operator manifest, typed values clamp silently | audit |
| 11 | Expressions in numeric inputs. | NG + editor | framework module `🧰️framework/🔨️modules/🧮️expression` exists; no input uses it | audit |
| 12 | Undo history list. Undo and redo keys work; no panel lists the steps. | editor panels | `G3/🦀️.rs` declares no history panel | audit |
| 13 | Export progress percentage (STEP, GLB have cancel since `309`). | editor io | `generation3d-command-coverage.md` | audit |
| 14 | Reset a typed operator input to its default. | editor | `E/🎮️commands/✏️node-graph-edit/🦀️.rs` refuses it | audit |
| 15 | Palette commands take raw ids for widget, generation and question. | manifest | `generation3d-command-coverage.md` | audit |
| 16 | Measure distance or angle in the viewport (graph operators only). | W3 + editor | no viewport tool found | audit |
| 17 | Ghost unselected geometry, crease-angle edges. | W3 | no match | audit |
| 18 | Hard-coded English in selection error texts. It is unclear whether the UI shows them. | editor TS | `E/🎯️selection/🟦️.ts:30-56` | checked (text), unknown (shown) |
| 19 | No journey for graph authoring, clipboard, knife, reorganize, show/LOD cycling, camera, sun, generation remove/rename. | journeys | `generation3d-command-coverage.md` | audit |

## Present (so nobody rebuilds it)
Node palette, catalogue drag, wire-drop insert, typed wire refusal, wire replace, undo/redo with one step per slider drag, duplicate/paste/group/reconnect (queued `306`, `310`), delete, zoom-to-fit and tidy in the graph, keyboard graph navigation and wiring, per-node error text, evaluation progress and cancel, gumball translate/rotate/scale, show modes (shaded, edges, wireframe, points), perspective/orthographic switch, orbit view gizmo, auto-fit, sun, LOD, examples, viewer role, mesh import/export (STL, OBJ, PLY, glTF).

## Order of work
2 (content references, with the parent), 1 (patch `420`), then 4, 6 and 9. 5, 7, 8, 11 need schema or shared-engine decisions with the parent.
