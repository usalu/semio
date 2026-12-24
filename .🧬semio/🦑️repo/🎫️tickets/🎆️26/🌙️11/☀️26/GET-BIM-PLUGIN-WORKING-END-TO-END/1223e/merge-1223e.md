# 1223e assembled: `~/.frz/bim-1223e` (2026-12-23, live BIM as of 12:45)

Nothing is compiled, no Rust test has run.

## What is in it
1. Base: `~/.frz/bim` as of 11:53 (1223d and later changes).
2. Patches 1, 2, 3, 4, 5, 6, 8, `hole-exact`, `bodies`, `history-id-check`, 7 (`after-underlays`), in this order, all without a conflict.
3. Every difference of the live BIM (`✏️s/🔌️plugins/🏙️bim`): schedules on sheets, notes with codes, air change rate, visible transmittance, first opening, field tables and the rest: 95 files as in live, 65 merged.
4. `inference-rehash-1223.patch` (framework), added 12:55 on the parent session's word; under review.
5. `opening-first-picture-1223.patch` (BIM: plan first, checks later, status line computes nothing) and `regions-turns-1223.patch` (framework: regions released in 64 KiB portions), added 13:11; `opening-first-picture-1223-corrected.patch` of 13:16 taken over at 13:17 (a window opened after the job gets its own). The first had one hunk by hand (`render_body` in `🖥️play-app`, beside the empty state and the revealing tree windows). 4 and 5 are reviewed by the parent session's reviewer; corrections come as patches.
6. `opening-followup-1223.patch`, added 13:20; the hunk in `🖥️surface-render` by hand (the sealed state has no `count_render`). The law `every_mounted_surface_renders_against_its_own_view_state…` demanded the opposite ("only a window render schedules retained work") and now demands what the patch does; **live still has the old one**. Reviewed ("Final check": yes).
7. Added 13:54 to 13:56: `gestures-typed-line-1223.patch`, `edit-hash-1223.patch` (solves M2), `views-1223-1223e.patch` (all three accepted in round 37) and `pending-kept-1223.patch` (closes the gap round 37 names; not reviewed yet).
8. A refused export: new fault `bim.export.outdated`, EN and DE, for every reader of the held analysis (model, gbXML, sheets, schedule). The IFC export no longer blames the walls or columns of the model. In live as well.

Not in it: anything of live outside BIM, and what changed in live BIM from 12:46 on (42 files at 12:58, still growing):
- `SolidShape::Mesh`: triangle meshes as family bodies (schema, sqlite, editor, inference).
- File formats as separate serializer files, new exports XLSX, DXF, DWG and JSON, new crate `…-gltf`; needs stdio crates outside BIM.
Both touch files merged here (`Cargo.toml`, `🚪️io`, sheets, svg, sqlite).

Older defect, in live, in the sealed state and here: `🧬️schema/🔗️.graphql` writes every variant field as `[object Object]: …` (invalid GraphQL).

**Three-way with a corrected base.** `~/.frz/bim` holds BIM parts that live does not have: the empty state with its three starts, the names of the tool groups, the workset rule of the presence. A plain merge would have deleted them. The common base is therefore the sealed state with the BIM parts of `host-input-group-label-empty-state…` and `1223d-presence-overtaken` taken out; 16 conflicts were left. **They are still missing in live.**

## Merged by hand, in this order
| What | Decision |
| --- | --- |
| Export notes: `📤️export-model`, `📄️export-sheets`, `🏗️ifc` | Live wins (codes, EN and DE). My own notice for underlays (`🕳️left-out`, one label) is gone; new codes `underlays-left-out`, `no-body-findings` (IFC) and `bounds-no-space` (gbXML) in table and fixture. The notes of the opening patch were plain text and would not have compiled. |
| `📄️sheet-layout`, `🖼️windows` | A viewport is a schedule (`place_table`) or a view (`place` with the box of its underlays). `dependency` and `READS` name both. |
| Sheet window, SVG, PDF | Order: paper, frame, per view underlays then linework, then all schedules, captions, title block. |
| `PlacedViewport::drawn_view` (new) | A placed schedule carries its own id in `view`. Underlays and drawings are now asked for through this, so a schedule named like a view shows neither. |
| `pick` in the sheet window | Schedules are picked before views, as they lie on top. |
| `🖼️viewports` gesture, `🎯️dirty`, `🦴️analytical-members`, `Cargo.toml`, `🔺️diff/🟦️.ts`, sqlite `🦀️.rs` | Both sides kept. |
| sqlite `🗄️schema/🟦️.ts` | Written from the merged `.sql` (138 objects; `bim_viewport` equals live). |

## Found by the checks, not by the merge
- `layout_of` in one test lacked the schedules, `PlacedViewport` in another `kind` and `table`; two `ExportModel` values lacked `locale`.
- The three example texts lacked the empty underlay collections (`📜️texts` test).
- `ElementQuantity` in TypeScript lacked `missing` (opening patch).
- **Live too:** the sqlite witness fixtures hold no placed schedule, so two of its tests fail there. Added (`witness/002`), columns with float words counted anew: 238 + 6 + 14 = 258.

## After the review of the tree (`merge-review-1223e.md`: ready for the first compile)
| Finding | State |
| --- | --- |
| M1 an export between an edit and its undo could leave stale values | fixed by `opening-followup-1223.patch` (`has_rendered_revision`: unreadable while a run is open and an edit is pending; replaces my first fix); tests in `📈️incremental` and `🧳️instance` |
| M2 every edit hashes all checked nodes again, because the background job stops after the checks | fixed by `edit-hash-1223.patch` |
| M3 an export could be refused after the background job | fixed: the revision counts as rendered once all stages are covered |
| M4 `wall sweep` in the IFC notes | fixed |
| M5 schedule named like a view: print scales, section markers, cascade | fixed with `Viewport::draws` |
| M6 the refresh table names `setToolOption` twice, the test wants every command once | fixed in the test (two rows with different arguments are wanted) |
| Final check: a superseded background job kept its claim, the status line could stay at "checking" when its revision returned | fixed in `step_background`, test in `🎯️demand` |
| Final check: the message of a refused export is English only and for IFC can name the wrong reason | fixed, see 8 |
| M7 live has moved on | left out on purpose |

## To try in the browser, no source test covers it
Open a model, do nothing: the number of problems must appear in the status line.

## Crate sizes
`inferences` would have had 261,297 of 262,144 bytes. Nodes, kinds and the plan of the model graph are now the crate `semio-s-artifact-bim-model-graph-plan` (`🕸️model-graph/🧭️plan`, nodes in `🔑️nodes`), re-exported at the old paths; added to the workspace, `📜️script.ts` and four locks. Largest now: `entities` 257,760 (24 files), `plan-linework` 239,483, `bim` 236,879.

## Tests added
`a_schedule_on_the_sheet_lies_over_the_underlays…` (SVG and PDF), `a_schedule_lies_over_the_underlays_and_the_drawing…` (window and picking).

## Checked
All 322 changed Rust files parse; argument counts and struct literals tree-wide by script; crate dependencies, cycles and locks; TypeScript tests: sqlite 13 and 4, texts 7, kit 41, others pass. Failing as before: parser `Group` (live too), gltf (needs an argument).

## Merged or edited files (against patched state and live)
- `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`
- `✏️editor/🎛️chrome/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/📄️sheet/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/📄️sheet/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🧮️schedule/🦀️.rs`
- `✏️editor/🎮️commands/📄️export-sheets/🦀️.rs`
- `✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎮️commands/🖇️underlays/🦀️.rs`
- `✏️editor/🔀️args-bridge/🦀️.rs`
- `✏️editor/🖥️play-app/🦀️.rs`
- `✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`
- `✏️editor/🗣️terminology/🏠️model-and-window-labels/🦀️.rs`
- `✏️editor/🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs`
- `✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🧪️tests/🧰️fixture/🦀️.rs`
- `✏️editor/🧵️gestures/🖼️viewports/🦀️.rs`
- `👁️viewer/🦀️.rs`
- `🖌️render/🖇️underlays/🦀️.rs`
- `🖼️assets/🎬️demo/🗣️.dsl.semio`
- `🖼️assets/🏡️house/🗣️.dsl.semio`
- `🖼️assets/🏢️office/🗣️.dsl.semio`
- `🚪️io/📤️export/🌿️gbxml/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/⬜️horizontal/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🏗️frame/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🔲️ceilings/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🧾️context/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🪑️components/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs`
- `🚪️io/📤️export/🏗️ifc/🪟️curtain/🦀️.rs`
- `🚪️io/📤️export/📄️sheets/🎨️svg/🦀️.rs`
- `🚪️io/📤️export/📄️sheets/📖️pdf/🦀️.rs`
- `🚪️io/📤️export/📄️sheets/📖️pdf/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/📤️export/📄️sheets/🦀️.rs`
- `🚪️io/📤️export/🖇️underlays/🦀️.rs`
- `🚪️io/📤️export/🖇️underlays/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/📤️export/🗒️notes/🦀️.rs`
- `🚪️io/📤️export/🗒️notes/🧫️fixtures/🔣️.json`
- `🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs`
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️schema/🔢️scalar/🦀️.rs`
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️schema/🟦️.ts`
- `🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`
- `🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/📏️counts/🔣️.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧩️complete/🔣️.json`
- `🧬️schema/💡️inferences/📄️sheet-layout/🖼️windows/🦀️.rs`
- `🧬️schema/💡️inferences/📄️sheet-layout/🖼️windows/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/💡️inferences/📄️sheet-layout/🦀️.rs`
- `🧬️schema/💡️inferences/📄️sheet-layout/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/💡️inferences/📋️schedules/🦀️.rs`
- `🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml`
- `🧬️schema/💡️inferences/🕸️model-graph/🎯️dirty/🦀️.rs`
- `🧬️schema/💡️inferences/🕸️model-graph/🔑️nodes/🦀️.rs`
- `🧬️schema/💡️inferences/🕸️model-graph/🦀️.rs`
- `🧬️schema/💡️inferences/🕸️model-graph/🧭️plan/📦️packages/🦀️rust/Cargo.toml`
- `🧬️schema/💡️inferences/🕸️model-graph/🧭️plan/📦️packages/🦀️rust/🦀️.rs`
- `🧬️schema/💡️inferences/🕸️model-graph/🧭️plan/🦀️.rs`
- `🧬️schema/💡️inferences/🕸️model-graph/🧮️compute/🦀️.rs`
- `🧬️schema/💡️inferences/🟦️.ts`
- `🧬️schema/💡️inferences/🦴️analytical-members/🦀️.rs`
- `🧬️schema/💡️inferences/🧮️quantities/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/📸️snapshot/📐️geometry-values/🦀️.rs`
- `🧬️schema/📸️snapshot/🧱️entities/🦀️.rs`
- `🧬️schema/🔗️.graphql`
- `🧬️schema/🔣️.json`
- `🧬️schema/🔺️diff/🔗️.graphql`
- `🧬️schema/🔺️diff/🔣️.json`
- `🧬️schema/🔺️diff/🛰️.proto`
- `🧬️schema/🔺️diff/🟦️.ts`
- `🧬️schema/🛰️.proto`
- `🧬️schema/🟦️.ts`
- `🧬️schema/🧬️mutations/🌊️cascade/🦀️.rs`
- `🧬️schema/🧬️mutations/🔗️.graphql`
- `🧬️schema/🧬️mutations/🛰️.proto`
- `🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/📜️script.ts`
