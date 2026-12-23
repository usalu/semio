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
- React: `📋️templates/` (spotlight section "Templates", insert = one `paste` row), `📺️displays/` (≤ 24 visible nodes, 8 rows, 64 plot points; chip 0.6–0.8, panel ≥ 0.8, none below; never over another node; images only from `data:image/`).

## Not done
- App command palette (ShellSearch commands) entries: needs actions declared in app assembly; only the canvas spotlight lists them.
- Templates in the side catalogue panel.
- Templates whose neurons carry a nested `tree` (clusters) are not offered.
- Viewer app shows no comments or frames (its own render path).
- Text/JSON export of the parent document is built from widgets, so comments and frames are not exported; they persist in the composed child and its history.
- "Tidy" does not move frames or comments.
- Native (wgpu) canvas: draw `annotations` from `capabilitiesJson` (tint, border, text by the bands above, hide on cluster levels); hit test, drag (`move` with frame members), resize, text editor, keys, outline; spotlight entries and templates from the catalogue; displays from catalogue `displays` + `evalJson`. Data and the pure rules of `🗒️annotations/🟦️.ts` / `📺️displays/🟦️.ts` are the specification; the shared fixtures apply.

## Verified
- Bun: annotations 11, templates 2, displays 4 tests pass; neighbouring cluster-level and outline tests pass; relative imports of edited modules resolve.
- Not verified: Rust (no cargo run), TypeScript type check, the running app. `🔌️keyboard-connection` test fails to load because `📡️replication/🟦️.ts` imports a missing `🫧️blob/🟦️.ts` (not from this work).

## Regenerate
Flow plugin guest and the `list` extension component/manifest; the web bundle.
