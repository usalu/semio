# 🔲️ Grid2d acceptance in the browser (static trial site, release core, 1440 × 900, 2026-12-24)

The site runs the core from before every fix below. Rows marked "fixed" are changed in the sources only: **not compiled, not run**, to be confirmed with the second core link.

| # | Path | Result | Observation |
|---|---|---|---|
| 1 | Start, reload | works | about 15–20 s; the document survives a reload, the example picker then reads "No example" (shell) |
| 2 | Click, Shift, rectangle drag, arrows, Shift+arrows, Cmd+A, Escape | works | both windows show the same yellow frames |
| 3 | Cmd+click | as mapped | Cmd alone subtracts (no effect on an unselected cell), Shift+Cmd toggles; same mapping in `pointer_up` |
| 4 | Inspector: state, candidates, weights, neighbours, actions | works | headings were cut off and read wrong after a solve; shortened (fixed) |
| 5 | Open cell with one candidate / contradiction by pins | faulty, fixed | drawn correctly (red cross and frame, "0"); no cause in the inspector. New "Cause" row |
| 6 | Pin (digit, inspector), mask (Shift+M), release (Delete), restrict, undo, redo | works | pin marker is visible on the cell's own colour |
| 7 | Solve (run panel), Shift+Enter from the preview | works | 6 × 6: 35/35; 16 × 16 under 1 s; 64 × 64: 4095 cells in about 4 s, the panel stays responsive and counts live |
| 8 | Inspector "Solve" and Shift+Enter from the grid window | faulty, fixed | did nothing, silently (publication address); the selection now travels in memory |
| 9 | After Keep of everything | faulty, fixed | inspector said "Not solved yet" with 0 open cells; now "Solved, every cell decided" |
| 10 | Keep with nothing solved | faulty, fixed | button offered; now only with a shown result (the key still answers "Solve the grid before keeping its result.") |
| 11 | "Solved tile" row | faulty, fixed | showed the raw id, now the label |
| 12 | Pause, step, resume, abort, dismiss, start | works | 64 × 64 |
| 13 | Inspector during a paused run | faulty, fixed | "Last solve: 1056 cells decided" read like a solve. Now "Partly solved · n/m" |
| 14 | Finalize an unfinished run | faulty, fixed | the preview dropped the shown cells (finalized and not done was filtered out). Contract rule 8 taken over |
| 15 | Change the seed while paused | works | run restarts at step 0, "Artifact changed, re-applying provisional result" |
| 16 | Change the seed while running | not proven | pressing Start closes the open command form, so the change could only be made while paused |
| 17 | Collapse selected during a pause | not tested | needs a grid that solves slowly, and those could not be drawn by this core |
| 18 | 32 × 32 and 64 × 64 grids | faulty, fixed | both windows: "This view could not be drawn … SurfaceReconcileUsage { … bytes: 8393128 }". Board now stays within 192 KiB (runs, merged paths, overview blocks) |
| 19 | Camera fit on open and after resize | works | 6 × 6 and 16 × 16 |
| 20 | Artifact panel: tiles, rules | faulty, fixed | rules named by raw ids ("elbow-ne → pipe-h"), now by label |
| 21 | Inspector and panel edit buttons of a tile | faulty, fixed | one press changed the document with a default: "Change weight…" set 3 to 1, "Rename…" removed the label. No form opens for a row. Weight is now +1 / −1, symmetry steps to the named class; rename, colour and solver changes are left to the commands (the dead buttons are gone) |
| 22 | Resize through the command form | works | the form shows 16 × 16 for a 6 × 6 document (shell) |
| 23 | JSON export, change, import, export | works | second export is byte-identical; file picker and download were held inside the page |
| 24 | English and German, light and dark | works | history shows "Set Locale" in German (shell) |

Not tried: PNG/SVG/PDF/DXF/DWG/text export, export of a finalized partial result, creating tiles and rules through the command forms.

## Shell and site (exact wording)

1. A window that shows "This view could not be drawn" with "Try again" stays broken after the cause is gone until "Try again" is pressed in each window; afterwards it keeps **old content**: the inspector said "Grid 6 × 6" while both windows still drew 16 × 16, until a reload.
2. A refused command from a window shows nothing at all (seen with Collapse Selected from the grid window: "original window publication address differs" was never visible).
3. Command forms show the declared defaults, not the document's values ("Resize Grid": "Rows" 16, "Columns" 16 on a 6 × 6 grid; "Change Seed": "Seed" 0 on seed 7).
4. Picking a command in the palette puts its form under "OTHER COMMANDS" at the bottom, and the list scrolls under the pointer; pressing "Start" in "Tool runs" closes it.
5. "Tool runs" heads a contradiction "Finalized · Complete (10/10)".
6. After a document change the finished run's result leaves the preview while "Tool runs" still reads "Finalized · Complete … Decided: 35/35".
7. The toolbar and run panel start buttons collapse the whole grid regardless of the selection (by design of `toolRunStart`; noted in the production notes).
8. German history entry "Set Locale" is English; after reload the example picker reads "No example".
