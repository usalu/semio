# Lines missing in `.cache/live-tree/view` (plugins): judgments

## Really lost

| File | Line | What it did | MCP client notices |
|---|---|---|---|
| `📋️forms/📋️forms/…/✏️editor/🦀️.rs` | `"showResponses" as "show-responses" => show_responses::ShowResponses,` and `show_responses` in the `use …{export_responses, discard_response};` line | Registers the command. Args bridge, play-app, retained routes and manifest still name `ShowResponses`, so the editor crate should not compile, and the response table cannot be driven. Cause: my `live-next` never registered it, and the view took that version of the file. | yes |
| `📖️playbook/📖️playbook/…/🚪️io/🔀️exchange/🦀️.rs` | line 449 must be `if key == "options" \|\| key == "fields" \|\| key == "rows" {` | Reads the nested `rows` list back on document import. The writer still writes it, so matrix rows come back as prose. Live has the same bug. | yes, on import of a playbook with a matrix question |

## ArgSchema `format`

The view already has `format: None` on our one `ArgSchema::String` literal. It is wrong for one declaration of ours: raster `setSecondaryColor` `value` (`✏️editor/🔌️app-assembly/🦀️.rs`) wants `format: Some(semio_framework::ArgFormat::Color)`. Optional improvement, not wrong: id arguments built with `text`/`text_list` (wfc 2d `ids`, flow `widgetId`, forms `stepId`/`blockId`) could use `EntityId` through `ActionArgDef::entity_ids`.

## Our work of tonight in the view

- Forms: the 15 commands are registered, bridged, routed, retained and declared, each argument list in the right section. `showResponses` (live's 16th) is the exception above.
- Declared arguments of flow, process, wfc, raster, sourcing, writer: all present, same lines, right section.
- wfc file entry: `loadMediaRequest` and `importMediaFile` present in all four editors.

## All files

| File | Absent lines | Verdict | Note | MCP |
|---|---|---|---|---|
| `✒️writer/✒️writer/…/✏️editor/🎛️writer-play-app-editor-and-constructor/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/◻️2d/…/✏️editor/👀️collapse-view/🧪️tests/🔬️unit/🟦️.ts` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/◻️2d/…/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/◻️2d/…/✏️editor/🕸️graph-view-args-and-gestures/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🔲️grid2d/…/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🔲️grid2d/…/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs` | 2 | replaced | `retire`/fold lookup: the view reads the kept assignment through the tool-run ledger; one fold per instance | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🧩️parts/🦀️.rs` | 1 | replaced | `retire`/fold lookup: the view reads the kept assignment through the tool-run ledger; one fold per instance | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs` | 1 | replaced | `change-seed` lost its default 1 in newer live text: an MCP client now has to send `seed` | yes |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🎮️commands/📤️media/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/📝️artifact-editor/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | 5 | replaced | newer text of the same code (superset or new signature) | no |
| `🀄️wfc/🖼️bitmap/…/✏️editor/🧵️retained-commands/🦀️.rs` | 1 | replaced | `kept_assignment(original_tool_run, …)` | no |
| `🀄️wfc/🖼️bitmap/…/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json` | 4 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧊️3d/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧱️scene/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧊️3d/…/✏️editor/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧱️grid3d/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs` | 1 | replaced | `change-seed` lost its default 0 in newer live text: an MCP client now has to send `seed` | yes |
| `🀄️wfc/🧱️grid3d/…/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧱️grid3d/…/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧱️grid3d/…/✏️editor/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🀄️wfc/🧱️grid3d/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🏔️gisterrain/…/✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🏔️gisterrain/…/✏️editor/🦀️.rs` | 5 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🏔️gisterrain/…/✏️editor/🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json` | 3 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🏔️gisterrain/…/👁️viewer/🦀️.rs` | 2 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🏔️gisterrain/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | 3 | replaced | same trait methods, reformatted | no |
| `🌍️gis/🗺️gismap/…/✏️editor/🧾️manifest/🦀️.rs` | 3 | replaced | older base text; live has rewritten it | no |
| `🌍️gis/🗺️gismap/…/🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs` | 4 | replaced | same trait methods, reformatted | no |
| `🎥️shooting/🎥️shooting/…/✏️editor/📋️manifest/🦀️.rs` | 6 | replaced | newer declarations and texts; `mod+o` became `mod+i` (keyboard only) | no |
| `🏙️bim/🏢️model/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs` | 4 | replaced | older base text; live has rewritten it | no |
| `🏙️bim/🏢️model/…/✏️editor/🧵️gestures/🦀️.rs` | 3 | replaced | older base text; live has rewritten it | no |
| `🏙️bim/🏢️model/…/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/📏️counts/🔣️.json` | 2 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🦀️.rs` | 9 | replaced | superset: imports also report losses | no |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs` | 4 | replaced | superset: imports also report losses | no |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/📋️manifest/🦀️.rs` | 3 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/📌️panels/🗿️artifact/🦀️.rs` | 13 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/✏️editor/🧵️retained-commands/🦀️.rs` | 11 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` | 5 | replaced | newer text of the same code (superset or new signature) | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/↕️reorder-paint-layer/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/✂️splice-mesh/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/👯️duplicate-paint-layer/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/🔤️rename-group/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/🗑️delete-group/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `💠️lowpoly/💠️lowpoly/…/🧬️schema/🧬️mutations/🧺️change-group-members/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `📋️forms/📋️forms/…/✍️answering/🦀️.rs` | 24 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/…/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🦀️.rs` | 35 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | 0 | replaced | no line is absent | no |
| `📋️forms/📋️forms/…/✏️editor/🎮️commands/📂️import-form/🧭plan/🦀️.rs` | 3 | replaced | more settings (11 for 8), newer CSV call | no |
| `📋️forms/📋️forms/…/✏️editor/📋️manifest/🦀️.rs` | 1 | replaced | `discardResponse` is now `command_args` (the right section; ours was in the wrong one) | no |
| `📋️forms/📋️forms/…/✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | 14 | moved | the per-module re-exports are covered by `pub use …::commands::*` | no |
| `📋️forms/📋️forms/…/✏️editor/🕹️play-app/🦀️.rs` | 5 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/…/✏️editor/🗣️terminology/🦀️.rs` | 8 | replaced | labels reworded and recased | no |
| `📋️forms/📋️forms/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | 4 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/…/✏️editor/🧵️retained-commands/🦀️.rs` | 3 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/…/🚪️io/📊️tables/🦀️.rs` | 8 | replaced | newer text of the same code (superset or new signature) | no |
| `📋️forms/📋️forms/🦀️.rs` | 1 | replaced | newer text of the same code (superset or new signature) | no |
| `📏️layout/📏️layout/…/✏️editor/🧱️create-layout-app/🦀️.rs` | 7 | replaced | older base text; live has rewritten it | no |
| `📐️cad/📐️cad/…/✏️editor/🧭️app-manifest/🦀️.rs` | 2 | replaced | live dropped the `escape` keybinding for `engagementAbort` and reshaped `setDislocateOption` (now with `pressed`); keyboard only | no |
| `📐️cad/📐️cad/…/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `📐️cad/📐️cad/…/👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `📖️playbook/📖️playbook/…/🚪️io/🔀️exchange/🦀️.rs` | 11 | **REALLY LOST** | `if key == "options" \|\| key == "fields" \|\| key == "rows" {` (view line 449 lacks `rows`) | yes |
| `📸️remodel/📸️remodeling/…/✏️editor/🎛️artifact-editor/🦀️.rs` | 7 | replaced | newer text of the same code (superset or new signature) | no |
| `📸️remodel/📸️remodeling/…/🚪️io/🔀️exchange/🦀️.rs` | 3 | replaced | older base text; live has rewritten it | no |
| `📸️remodel/📸️remodeling/…/🚪️io/🦀️.rs` | 1 | replaced | older base text; live has rewritten it | no |
| `🔱️trinity/♻️rewriting/…/✏️editor/📋️manifest/🦀️.rs` | 6 | replaced | older base text; live has rewritten it | no |
| `🔱️trinity/♻️rewriting/…/✏️editor/🕹️play-app/🦀️.rs` | 12 | replaced | older base text; live has rewritten it | no |
