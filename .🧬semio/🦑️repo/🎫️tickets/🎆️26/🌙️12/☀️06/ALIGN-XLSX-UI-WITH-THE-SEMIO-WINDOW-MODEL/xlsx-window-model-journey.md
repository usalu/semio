# XLSX window-model journey (standalone pane, port 6272)

Files in this folder: `xlsx-window-model-journey.ts` (the journey), `xlsx-window-model-harness.ts` (verbatim copy of the old `e2e-harness.ts`: browser session, boot, locale seating, downloads), `xlsx-window-model-oracle.py` (openpyxl check). Built on `COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR` (`e2e-worksheet-windows.ts`, `e2e-harness.ts`, `standalone-pane-journey.ts`, `e2e-oracle.py`), which was not edited.

Status: parsed only (`bun build --no-bundle` on the journey and the harness, `ast.parse` on the oracle). The oracle was run once on a workbook built with openpyxl (exit 0). The journey was never run against a server, so selectors that depend on the rendered DOM are derived from source and unconfirmed (see Risks).

## Run

Boot the pane first (`xlsx-pane-boot.md`, `xlsx-pane-boot.sh`), then from the repository root:

```
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
XLSX_ORACLE_PYTHON=/Users/ueli/Documents/semio/.venv/bin/python \
  "$BUN" ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-journey.ts" [en] [de] [--url=http://localhost:6272/] [--spawned]
```

- No locale argument runs English, then German, each on a fresh browser (the harness `boot()` seats the shell locale, as the old journey did).
- `--url` or `XLSX_PANE_URL` overrides the pane URL. `--spawned` spawns the XLSX editor from the command palette if the pane boots without one.
- Without `XLSX_ORACLE_PYTHON` the oracle runs through `repo tools exec --light uv -- run --with openpyxl python`, as the old harness did.
- Output: `🗑️generated/journey/<locale>/NN-*.png` (one or more per step, `NN-FAIL-*.png` on failure), `checkpoint.xlsx` and `final.xlsx` with their `.expect.json` and `.oracle.json`, and `🗑️generated/journey/journey.json` (verdict per step and locale). Exit code 1 on any failure. A failing step stops that locale; the next locale still runs.
- Delete `🗑️generated/` when the ticket is done.

Oracle alone: `/Users/ueli/Documents/semio/.venv/bin/python -I xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>`.

## Steps (each in English and German)

| Step | What it does | What it proves |
| --- | --- | --- |
| 1 boot | Waits for navigator, grid and the first worksheet. Checks the dock tabs Worksheets/Arbeitsblätter, Details and Source/Quelle, Details selected. Checks that the grid window holds no field outside the table and no array input or status row | The layout is navigator + grid + Details/Source as tabs; the grid body is the table only while Select is active |
| 2 tools | Opens the shell Tool category; asserts the Select/Auswählen and Array formula/Matrixformel tools and Select active. Focuses a grid row, presses `a`: Array formula active and the status "Select a cell range first." with no input. Clicks B2, shift-clicks B4: B2:B4 get `aria-selected`; the line "Array formula for B2:B4" appears. Types `=A2:A4*2`, Enter: B2 becomes the anchor "B2 array formula". Types 1, 2, 3 into A2:A4: B2:B4 show 2, 4, 6. Focuses a row, presses `v`: Select active, line and status gone | Mode-wide tools and shortcuts, range picked not typed, array command, live recalculation, the line exists only under the tool |
| 3 cell edit | Types `Hello` into D2. Drags Display > Windows > Table into the grid stack for a second grid, selects the worksheet in the navigator, asserts both grids show D2. Types into D3 in grid 2 and asserts grid 1 shows it | Cell edits are app commands on the shared document, every window shows them |
| 4 window option | Adds a worksheet through the navigator, pins grid 2 to it through its Worksheet/Arbeitsblatt window option, then moves the navigator: grid 1 follows, grid 2 keeps its pin. Types `Pinned` into A1 of grid 2 (lands in the pinned sheet, not the followed one). Picks Follow Navigator/Navigator folgen, closes grid 2 | The pin is a per-window option and grids not pinned follow the navigator |
| 5 navigator | Renames the first sheet to `Data` inline (commit on blur). Adds a sheet (asserts the generated name equals the first free `Sheet<n>`/`Tabelle<n>` from count+1, as `lifecycle.rs::default_name`). Moves it up twice and down once (order asserted each time). Saves `checkpoint.xlsx`. Removes the extra sheets one by one. Asserts Remove is disabled on the last sheet (the reason text is reported, not enforced) | The navigator lifecycle controls dispatch the app commands (`rename-worksheet` with `value`, `add-`, `move-`, `remove-worksheet`) |
| 6 source | Selects the Source/Quelle tab. Asserts the text holds the renamed sheet and the array formula and not the removed sheet, and that Apply/Discard are disabled while clean. Types into the editor: Discard enables, click it: text restored and Discard disabled again. Back on Details: no Apply or Discard button is visible | Details and Source are separate windows; only Source has Apply/Discard; the Source draft is its own |
| 7 save | Saves `final.xlsx`. The oracle checks `checkpoint.xlsx` (sheets `Data`, third, pinned in that order; A2:A4 = 1, 2, 3; D2/D3 texts; `Pinned` in the pinned sheet; empty A1/B1; array `B2:B4` with formula `A2:A4*2`; cached 2, 4, 6 when the file stores them; a raw `<f t="array" ref="B2:B4">` in the sheet XML) and `final.xlsx` (only `Data`, same cells) | The file on disk agrees with the UI, read by a third-party library |
| 8 faults | After every step: no `console.error` (except the known noise from `matrix.NOISE`, e.g. a 404 resource), no page error, no harness fault line, no `role="alert"` transient notice. At the end no alert toast is visible | No shell fault toast or console error across the whole journey |

## Selectors and where they come from

Roles and accessible names first. A few stable ids and attributes are used where the UI has no role:

- Grid: `role="grid"` named by the sheet (`ui node-tree`, `aria-label`), cells `[role=gridcell][data-table-cell-id$="!B2"]` (`aria-selected`), the editable input inside the cell. Pick on mouse down, Shift for a range (`🗣️Interpreter/🧱️node-tree/🟦️.tsx`).
- Focus for shortcuts: a bare tool key is ignored while an `input` has focus (`toolShortcutBlockedByFocus`). A click focuses the cell input, so the journey focuses the grid row (`role=row`, focusable) before `a` and `v`, which is the state a user reaches after Escape or arrow navigation. Rows and cells are not editable surfaces.
- Tools: `#tool.selectCells`, `#tool.arrayFormula` (`buildToolTabs`), under the category `#framework.category.tool`. Active state is `aria-pressed`/`aria-selected`/`data-state=on` (`PanelTabButton`). Labels: `ToolDefinition` in `…/🎭️modes/✏️edit/🦀️.rs`.
- Array line: the Search pane input, `aria-label` = placeholder "Array formula for B2:B4 (e.g. =A2:A4*2)" / "Matrixformel für B2:B4 (z. B. =A2:A4*2)"; the status row text is in the Engagement pane (`…/🪟️main/🦀️.rs::array_engagement`). Folded panes are opened through `[id$=".search.toggle"]` / `[id$=".engagement.toggle"]` (`🪟️Window`).
- Array anchor: the input labelled "B2 array formula B2:B4" / "B2 Matrixformel B2:B4" (`render_sheet_grid`).
- Navigator: window holding `[data-ui-node-key="xlsx-sheets"]`; per row a textbox "Rename worksheet", buttons "Move worksheet up/down" and "Remove worksheet"; the add row button labelled "Add worksheet <name>" (`📌️worksheet-pin/🪟️windows.rs`, labels in `🔁️lifecycle.rs`). The nth control of a kind belongs to the nth worksheet (up has no first, down has no last). The worksheet order is read from the rename textboxes.
- Window option: combobox "Worksheet"/"Arbeitsblatt" in the measures overlay, option "Follow Navigator"/"Navigator folgen" (`🎛️control.rs`).
- Dock tabs: `role=tab` inside `[data-slot="mode-dock-tabs"]` named Details, Source/Quelle (`snapshot_source_window_definition`).
- Source text: the text editor's input sink `textarea` inside `[data-surface-id*="source-draft"]` carries the full buffer; Apply/Discard are buttons named Apply/Anwenden and Discard/Verwerfen (`✏️TextEditor`, `labels-and-controls`).
- Second grid: the Display > Windows > Table drag copied from the old journey (`#framework.category.display`, `#framework.display.windows`, drop indicator).

## Risks (not verifiable without a run)

1. Navigator controls: lifecycle controls are bound `ui::button`/`ui::input` nodes with `try_label`; whether the browser exposes the label as `aria-label` is assumed. The add button name is read from `aria-label`, else its text.
2. The array line and status may be folded in their panes; `reveal` clicks the pane toggle once if the target is not visible within 2.5 s.
3. The Select tool at boot: the Tool category must be openable by click; if opening it deactivates the tool, the journey presses the Select tab again.
4. `--spawned` and the drag spawn depend on shell ids copied from the old journey and not touched here.
5. The Source text assertion assumes the snapshot source contains the formula text `A2:A4*2` and the sheet name.
6. Typing `x` into the Source editor assumes the text editor accepts keys on its sink after `focus()`.
