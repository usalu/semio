# Schedules on sheets (1223e)

## Schema
A schedule on a sheet is a viewport with a table frame. No new collection and no new mutation kinds.

- `Viewport.table: Option<TableFrame>` (absent = drawing of a view, as before).
- With a table frame, `Viewport.view` names a **schedule**. `scale` and `crop` do not apply (crop must be absent).
- `TableFrame { width, height, columns, text_size, continues }`: width of one column block in mm; maximum height in mm (0 = unlimited); number of blocks side by side; text height in mm; id of the viewport this one continues.

## Behaviour
- `create-viewport` / `set-viewport` (field `table`) / `delete-viewport`: existing diff and inverse. Refused: unknown schedule, non-positive sizes, a crop on a table, `continues` naming a viewport of another schedule or forming a cycle.
- Flow: rows fill block 1 to the height, then block 2, and so on; every block repeats the header. A viewport with `continues` starts after the last row of its predecessor, so long lists span sheets. Rows left over after the last viewport of a chain are a sheet finding (`table-cut-off`).
- Text wraps at column width; column widths follow the longest content and are scaled to the block width.
- Deleting a schedule deletes its viewports (cascade, one undo step), like deleting a view. Deleting a predecessor leaves the follower starting at the first row.

## Rendering
`sheet-layout` computes the table from the same `schedules` inference as the window and the CSV export, and `ScheduleCell::text` formats both. The sheet ink turns it into marks, so the sheet window, SVG and PDF draw one source. Line widths are those of the title block.
The sheet node of the model graph gets the placed schedules as parents, so model edits update the sheet.

## Editor
"Place on sheet" in the schedule window, the place tool with a schedule picked in the library, properties of the viewport (EN/DE). There is no drag onto a sheet: views have none either (outliner rows are draggable only onto storeys), and schedules are library entries, not outliner rows.

## Not carried
IFC, IFC4X3, gbXML and glTF carry no sheets, so no placed schedules either.

## Status

Written in live source, not compiled (rustfmt parses the edited files; no tests run).

- `TableFrame` is a value type beside `ViewCrop`; `Viewport.table` in snapshot, patch, `set-viewport`, schema mirrors, SQLite mapping.
- Deleting a schedule deletes the viewports that show it (same transaction, one undo restores both). A continuation whose predecessor was deleted starts again at the first row.
- "Place on sheet" (schedule list) creates the viewport on the selected sheet, else the first sheet; without a sheet the command faults. The place tool places a schedule picked in the library by click.
- `delete-schedule` itself removes the viewports that show the schedule (shared cascade, inverse included), so a command through the API leaves none behind.
- IFC, IFC4X3, gbXML, glTF and building SVG do not carry sheets, so they do not carry placed schedules. Sheet SVG and PDF do; the schedule CSV is unchanged.
- The office example has the door list on sheet A-101.
