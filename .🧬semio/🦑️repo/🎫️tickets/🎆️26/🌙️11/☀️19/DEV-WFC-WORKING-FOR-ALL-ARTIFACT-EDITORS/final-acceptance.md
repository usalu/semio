# 🏁️ Final acceptance of the five editors on the final site

Built-in browser, 1440 × 900, site root `<base>`. Every step is done in **English and German** (column "EN / DE"), one editor per tab. `[B5]` = row 5 of `acceptance-bitmap.md` (B bitmap, G grid2d, H grid3d, W wfc3d, F wfc2d "Editor faults, fixed"); rows marked so were "faulty, fixed" and have never run. A step passes only with no `error` in the console (`read_console_messages`, `onlyErrors`).

## Before

1. New tab, clear the site's storage once: `for (const n of await caches.keys()) await caches.delete(n); localStorage.clear(); (await indexedDB.databases()).forEach(d => indexedDB.deleteDatabase(d.name))`, reload.
2. File pickers and downloads cannot be operated: hold them inside the page (`HTMLInputElement.prototype.click`, `HTMLAnchorElement.prototype.click`) and feed the exported bytes back, as the five acceptances did. A real download needs the user's yes.
3. Language: `<base>/` (start page) has the switch; inside an editor the command panel, category "Language" / "Sprache". Appearance: category "Appearance" / "Erscheinungsbild".

## Shared checks (run on each editor; `X1` to `X12`)

| # | Clicks | Expected EN / DE |
|---|---|---|
| X1 | `<base>/`, then the editor's card; reload; `<base>/<editor>/` directly; home link and editor menu in the navbar | card shows the first download size; editor opens with its example; progress notice with stage and bytes while loading (cold about 5 to 15 s) |
| X2 | Open a command form that shows values (resize or seed), press Execute without touching it | fields show the document's values; document and history unchanged. Execute is disabled while "Reading the document's values…" / „Werte des Dokuments werden gelesen…“ |
| X3 | Same category with only one command in it, if any (form opens by itself) | same values as X2 |
| X4 | With the form open, click the canvas, then "Tool runs" ▸ Start | the form stays open and keeps the typed value; Escape folds it |
| X5 | Menu bar ▸ Actions ▸ Solve / Lösen | run starts; no `tool-notification.window-unresolved` |
| X6 | German: command tabs and History panel | Öffnen, Artefakt, Dokument, Übertragen, Verlauf; the language change is listed as „Sprache festlegen“; "Abschließen" not cut off |
| X7 | Edit something, reload | document is back; the example picker names the example as before, not "No example" / „Kein Beispiel“ |
| X8 | Make a contradiction (see the editor's row), Start | headline "Finished · Contradiction…" / „Beendet · Widerspruch…“ in danger tone, also readable without colour |
| X9 | "Collapse selected" (Shift+Enter) on part of the problem, let it end | headline "Finished · partly solved (n of m)" / „Beendet · teilweise gelöst (n von m)“ |
| X10 | Import a broken file (`{"x":1}` named `board.json`), then Import again | a notice "“board.json” was not imported." / „„board.json“ wurde nicht importiert.“; the picker opens again. Cancel the picker, open again |
| X11 | Light and dark, both languages; 375 px wide viewport | readable; panels reachable; no clipped buttons |
| X12 | Start a second tab of the same editor | "This tab follows" / Hinweis, "New document" gives an own one |

## Bitmap (`<base>/bitmap/`)

| # | Clicks | Expected EN / DE | Covers |
|---|---|---|---|
| 1 | Picker ▸ "Flowers 24"; look at "Input" | one-pixel stems and single petals are all drawn | [B2] |
| 2 | "Tool runs" ▸ Start; watch; Pause, Step, Resume | open pixels with one colour left are painted in that colour, never black; counts live | [B5] |
| 3 | Without a solved selection: Inspection summary | no "Keep" / „Übernehmen“ button offered | [B9] |
| 4 | Click a pixel, press 1; then pin every pixel to one colour (Cmd+A, 1) and Start; Keep | pinned pixels carry an outline; inspector says solved, not "Not solved · 0/768" | [B15] [B16] |
| 5 | Cmd+A, Delete; pin two pixels to colours that cannot touch; Start | red marks and a "Cause" / „Ursache“ row; X8 | [B17] |
| 6 | Command ▸ Document ▸ "Import Picture or Document…" with a PNG exported in step 9 | ground keeps its colour, output not contradictory | [B19] |
| 7 | Start, open a pixel's inspector during the run; pause; "Finalize" | run rows replace the static pixel rows; Finalize keeps what is shown; last row "Collapsed: n pixels decided" / „Kollabiert: n Pixel entschieden“ | [B8] [B11] |
| 8 | Command ▸ Document ▸ "Resize Output" / „Ausgabe skalieren“, Execute untouched; same for "Change Model" | 32 × 24 and the periodic toggles as in the document; nothing changes | X2 |
| 9 | Command ▸ Transfer ▸ "Export…" PNG before and after a solve | refused with a sentence before; 32 × 24 after | |
| 10 | Keep, Cmd+Z, Cmd+Shift+Z, reload | one step each; document back (X7) | |

## Grid2d (`<base>/grid2d/`)

| # | Clicks | Expected EN / DE | Covers |
|---|---|---|---|
| 1 | Select cells by click, Shift, rectangle, arrows; open Inspection | headings complete and right after a solve too | [G4] |
| 2 | Pin two neighbours with tiles that cannot touch (click, digit), Start | red cross and frame, "0", a "Cause" / „Ursache“ row; X8 | [G5] |
| 3 | Select cells in the **grid** window, press Shift+Enter; then inspector "Solve" | a run starts both times | [G8] |
| 4 | Look at the inspector without a result; then Start, Keep everything, look again | no Keep button before; then "Solved, every cell decided" / „Gelöst, jede Zelle entschieden“ | [G9] [G10] |
| 5 | Inspector of a solved cell | "Solved tile" shows the label, not the id | [G11] |
| 6 | Resize Grid to 64 × 64; Start; Pause; open Inspection; "Finalize" | both windows draw (no "This view could not be drawn"); "Partly solved · n/m" / „Teilweise gelöst · n/m“; the shown cells stay after Finalize; X9 | [G13] [G14] [G18] |
| 7 | Artifact panel ▸ rules | rules named by tile labels | [G20] |
| 8 | Inspector of a tile: weight +1, −1, symmetry step; look for dead buttons | each press is the named change only; no "Change weight…"/"Rename…" that writes a default | [G21] |
| 9 | "Resize Grid" / „Raster ändern“ and "Change Seed" / „Startwert ändern“, Execute untouched; change the seed **while** a run solves | 6 × 6 and the seed as in the document; the run restarts, "Artifact changed, re-applying provisional result" / „Artefakt geändert…“ | X2 X4 |
| 10 | Export JSON, change the seed, import it, export again | byte-identical | |


## Wfc2d (`<base>/wfc2d/`)

| # | Clicks | Expected EN / DE | Covers |
|---|---|---|---|
| 1 | Open; look at "Graph" | nodes with names at zoom ≥ 0.8, not dashes; console free of "recursive use" and "unreachable" | [F graph] |
| 2 | Start; watch the graph; click a node, then Escape | graph repaints with the run and does not go blank; selection agrees in graph, preview, inspector | [F graph] |
| 3 | Preview: click, Shift, Cmd, rectangle, zoomed too | the right slots; candidate badge does not cover the slot name | [F badge] |
| 4 | Collapse selected, let it end | X9; no activity marks stay on slots | [F marks] |
| 5 | Without a solved slot: inspector | "Keep" not offered | [F keep] |
| 6 | Inspector tiles section of a slot | header not cut off; one "Standing" / „Stand“ fact per tile | [F header] |
| 7 | Artifact panel ▸ tree | rules named by tile labels, no description starting with "·" | [F tree] |
| 8 | Solve a one-part board, "Tool runs" | no "List part: 1 / List parts: 1" | [F parts] |
| 9 | Command ▸ "Import Board…" / „Brett importieren …“ with a 144-slot board; reload | all slots drawn; the document opens again after reload | |
| 10 | Contradiction (two pinned neighbours), Start; then Export Board SVG | X8, cause in the neighbour rows; honest notice about unsolved slots | |

## Grid3d (`<base>/grid3d/`)

| # | Clicks | Expected EN / DE | Covers |
|---|---|---|---|
| 1 | Open; look at both views | the example stands upright (floor below, roof above) | [H5] |
| 2 | Look at tile colours, light and dark | saturated authored colours, not washed out | [H6] |
| 3 | Click in a 3D view, then arrows, Alt+arrows, Shift+arrows; with nothing bound (`+`, `-`) | the selection moves in all three axes, the camera does not; `+`/`-` still zoom | shell row 3 |
| 4 | Start; Pause in the middle; open Inspection; Finalize | "Partly collapsed" with the count / „Teilweise kollabiert“; decided cells stay | [H10] [H11] |
| 5 | Keep everything, inspector; undo | "Collapsed, every cell pinned" / „Kollabiert, jede Zelle angeheftet“ | [H13] |
| 6 | Without a shown result: summary and a cell | no Keep offered | [H14] |
| 7 | Pin a roof tile on the floor, Start | crossed bars, "Contradiction" / „Widerspruch“, a "Cause" row; X8 | [H15] |
| 8 | Artifact panel | rules, directions and pins named by label in the shown language (no "Back"/"Right" in German) | [H17] |
| 9 | "Resize Grid", "Change Seed", tile weight, tile colour forms, Execute untouched | document values (no 1 × 1 × 1); nothing changes | [H18] X2 |
| 10 | Resize to 32³, Start, turn a view, then reload | the notice about drawn outlines in the shown language; the page stays responsive; the document opens again | |

## Wfc3d (`<base>/wfc3d/`)

| # | Clicks | Expected EN / DE | Covers |
|---|---|---|---|
| 1 | Open "Tower With A Cantilever" | the tower stands upright; the graph plan draws height upwards | [W2] |
| 2 | "Graph" window | nodes drawn under the status line (surface not empty); console clean | shell row 3 |
| 3 | Actions menu | "Export" with one ellipsis | [W10] |
| 4 | Import a 384-slot problem (104 KB) | accepted, no `command-wire-exceeds-maximum` | [W12] |
| 5 | Start on 144 slots, Pause, Step twice; watch the graph's status line | the graph repaints with each tick, one slot per step | [W15] |
| 6 | Without a solved slot | no "Keep shown tiles" offered | [W25] |
| 7 | Time Start to "Finished" on 144 slots (`performance.now()`) | about 2 s or less, 24 to 47 visible steps | [W29] |
| 8 | Two pinned neighbours that cannot touch, Start | "Contradiction at slot …" with a "Cause" row; the pinned slot counts one candidate; X8 | [W30] [W31] |
| 9 | Artifact tree | no "Change solver…" row; the command panel has the form, filled with the document's values | [W32] X2 |
| 10 | Keep (Shift+K), Cmd+Z, redo, reload with the 144-slot document | one step each; the document opens again after reload | |

## Result

One line per row: `editor # EN pass|fail DE pass|fail — observation`. Not covered anywhere: cell sizes per axis (their form shows no present values), real native file dialogs, export formats beyond those named.
