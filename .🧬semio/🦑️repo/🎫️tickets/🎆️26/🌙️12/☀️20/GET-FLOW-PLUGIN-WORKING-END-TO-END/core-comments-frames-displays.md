# 🗒️ Comments, frames, templates, displays (goal-gap rows 14, 15)

## Comments and frames
- Data: flow content nodes `canvasComment` / `canvasFrame` (label = text, params `width`, `height`, `color`, position = top left). Schema `✳️any/🧬️schema/🗒️annotations/{🔣️.json,🧫️cases.json,🦀️.rs}`.
- No new mutations: every change is an existing child leaf, so undo/redo, replication and replica ids come with them.
- Never evaluated: skipped in `working_from_flow_content_snapshot` and in composed-source assembly.
- Guest rows (`node-graph-edit`): delete, paste, duplicate, group and `setNodeParam` (`text`, `width`, `height`, `color`) know annotations; cluster levels take none; a pasted framed group is not re-settled.
- Published as `annotations` inside the scene's `capabilitiesJson` lane (`main::annotations_of`).
- React: `NodeGraph/🗒️annotations/` (layout, layer, host hook, EN/DE labels, fixtures, tests). Zoom < 0.4 tinted area and legible frame title; 0.4–0.8 first line; ≥ 0.8 full text. Text is moved or dropped where it would cover a node. Creation: `C` / `Shift+C` on the canvas, context menu, spotlight palette, buttons in the hidden list. Keys on a list entry: Enter/F2, arrows, Shift+arrows, Delete, Ctrl/Cmd+D, Ctrl/Cmd+C. A frame drag is one `move` row with its members taken at drag start.

## Templates and displays
- Before this work none of the nine extensions declared a template or a display.
- Contract used unchanged: `FlowTemplate{id,tree}`, `FlowDisplay{kind, operator+channel | valueType}`; names from the extension's translations by template id.
- `list` now declares a chart for `list.range`/`list.series`, a table for value type `list`, and the template `list.template.shuffledOrder`.
- React: `📋️templates/` (spotlight section "Templates", insert = one `paste` row), `📺️displays/` (≤ 24 visible nodes, 8 rows, 64 plot points; chip 0.6–0.8, panel ≥ 0.8, none below; never over another node; images from `data:image/` or SVG text shown as a data URL).

## Second round
- Parent codecs: the earlier line "parent export is built from widgets and drops comments" was wrong. The parent document's DSL/JSON/pack carry only the schema and the child coordinate, no content at all; comments and frames travel in the composed child, whose codecs carry everything. New Rust test round-trips a child with annotations and a cluster node through DSL, pack and JSON and checks that generated widgets/synapses do not change.
- Viewer app: shows comments and frames read-only (`main::render` takes the annotations; React offers no sections or menu when not editable).
- Tidy: frames move with their nodes, comments keep their place beside what they belong to, one undo step; browser "Tidy selection" (`🗒️annotations/🧹️tidy/🟦️.ts`) and guest reorganize (`🧬️schema/🗒️annotations/🧹️tidy/`) read the same cases.
- Templates with nested trees lay down as `cluster` nodes; guest paste resolves `template:<id>`; the side catalogue lists Templates/Vorlagen.
- Native (wgpu): comments and frames are drawn (same zoom bands); drag to move (a frame carries its members) and bottom right corner to resize, previewed live, one gesture id (`🕸️node-graph/🗒️annotation-gestures/`).
- Extension declarations: draw picture of `draw.export.svg`; dictionary table for value type `dictionary`; math charts for random list, running total, histogram counts; bim tables for story gross areas and material volumes; templates `text.template.tidyTitle`, `logic.template.rangeChoice`.

## Not done
- App command palette entries for comment/frame/template: action definitions carry no preset arguments, so this needs a new `FlowCommand` variant through the command plumbing and app assembly. The canvas spotlight offers them.
- Native: creating, text editing, colour, delete/duplicate/copy and other keys, outline of annotations, spotlight entries, templates, displays, node preview while a frame is dragged (nodes move on release), tidy moving annotations from the native menu path (the guest reorganize command does).
- brep has no display: its quantities are single numbers and the contract's `geometry` kind draws as text. No preview display for bim for the same reason.

## Verified
- Bun: annotations 11, tidy 4, view-tools 5, templates 3, displays 4 pass; earlier cluster-level and outline tests pass.
- Not verified: every Rust change (no cargo run; read by hand), TypeScript type check, the running app, native behaviour. `🔌️keyboard-connection` fails to load because of a missing `🫧️blob/🟦️.ts` from another author.

## Regenerate
Flow plugin guest; components and manifests of `list`, `draw`, `dictionary`, `math`, `bim`, `text`, `logic`; native renderer; web bundle.

## Third pass: review doubts, palette, native (2026-12-23)

Closed doubts:
- A frame drag or arrow key sends one `moveFrame` row (React and native); the guest resolves the members. One action, one undo step, any member count.
- A template wire naming a missing neuron refuses the extension (`danglingWire`, names extension, template, wire) and is dropped when pasting.
- Ctrl+C/X/D on a frame take its members; with Alt, or with members selected separately, only that. Shared `scopes` cases, `annotationScope`/`annotation_scope`, help text EN/DE.

Added:
- Commands `addComment`, `addFrame`, `addTemplate` (palette; child-group route; census fixtures).
- Guest (both renderers): inspector text field and colours for selected comments/frames; document outline section "Comments and frames".
- Native: click selects; `c`/`Shift+C` create; arrows, Shift+arrows, Delete, Ctrl+C/X/D, Enter on the focused one; thicker border on it; ghost outlines of carried nodes while dragging; menu tidy carries annotations (geometry moved to `♾️infinite/🧹️annotation-tidy`, shared with the guest); declared displays (text, colour, table, chart, tree).

Not there:
- Native has no canvas spotlight, so templates are reached through the catalogue section and the palette.
- Native image displays show a placeholder (no SVG rasteriser).
- No inline text editor on the native canvas; text is edited in the inspector (one line).
- `addTemplate` in the palette asks for the template id: the installed list is not known when the app is defined.
- `addFrame` from the palette does not wrap the selection (`Shift+C` on the canvas does).

No Rust was compiled or run.
