# 🧱️ Grid3d acceptance in the browser (static trial site, release core, 1440 × 900, 2026-12-25)

The site runs the core from before every fix below. Rows marked "fixed" are changed in the sources only: **not compiled, not run** (the changed Rust files parse), to be confirmed with the next core link. The blocked wfc-grid3d session left no notes and no acceptance file.

| # | Path | Result | Observation |
|---|---|---|---|
| 1 | Start | works | about 10–20 s; with another tab of the page open: "This tab follows", "New document" gives an own one |
| 2 | Click, Shift, Cmd in the 3D views | works | same frames in both windows; Cmd subtracts. Rectangle drag not tried |
| 3 | Arrows, Alt+arrows, Shift+arrows | faulty (shell) | nothing while a 3D view has focus: its orbit controls take the arrow keys and move the camera. They work when no view has focus, all three axes |
| 4 | Cmd+A, digit 1 (pin), Delete (release), Escape | works | Escape only while a window has focus. Shift+K, Shift+U not tried |
| 5 | Stacking direction | faulty, fixed | the document stacks along y, the renderer's up is z: the example lay on its side (roof behind the walls), a z layer was drawn as the floor. The projection now swaps y and z |
| 6 | Tile colours | faulty, fixed | nearly white: authored sRGB colours reached the renderer as linear vertex colours (roof pale pink, floor light grey, accent pale yellow). Now converted |
| 7 | Solve (run panel), Shift+Enter from the grid window | works | 4 × 3 × 4: 47/47 and a scoped run of 3 cells |
| 8 | 16³ and 32³ | works | both windows draw; 32³ says "Umrisse für 13.445 von 32.768 Objekten (Grafikspeichergrenze)." 16³ solves in about 15–20 s, 32³ at about 250 cells/s (about 2 min); page and camera stay responsive (no long task recorded) |
| 9 | Pause, abort, Finalize | works, see 10 | a pause pressed in the last tenth of a run was not taken (the run completed). Step pressed, effect not checked; Resume works |
| 10 | Finalize an unfinished run | faulty, fixed | the preview dropped the 2016 decided cells and showed the earlier stored result. A finalized run now keeps what it shows |
| 11 | Inspector during a pause | faulty, fixed | "Collapsing" while paused; also "Collapsed" after a scoped run with 3/47. Now "Partly collapsed" with the count |
| 12 | Keep everything, undo, redo | works | one undo step |
| 13 | After Keep of everything | faulty, fixed | "Not collapsed" with all cells pinned. Now "Collapsed, every cell pinned" |
| 14 | Keep with nothing shown | faulty, fixed | offered in the summary and for cells. Now only with a decided result |
| 15 | Contradiction by a pin (roof on the floor) | faulty, fixed | the preview draws the crossed bars after a solve, the status says "Contradiction", but no cause. New "Cause" row |
| 16 | Restrict (Rule out) | works | candidate reads unavailable. Mask not tried |
| 17 | Artifact panel | faulty, fixed | rules named by raw ids, directions "Back"/"Right" in both languages, pinned and restricted rows showed tile ids |
| 18 | "Resize Grid", "Change Seed", tile weight and colour forms | faulty, fixed | made-up defaults: an untouched Resize asked for 1 × 1 × 1. The document verbs declare none now; the shell still cannot seed a form from the document |
| 19 | Small grids solve in one repaint | changed | pacing from the wfc3d finding: a tick ends at max(open cells / 24, 1) visible turns instead of 48 cells |
| 20 | Layers | works | "Next layer" per window; the other window keeps its view. PageUp/PageDown effect not confirmed |
| 21 | Turn during a solve, own view per window | works | pan and wheel zoom not tried |
| 22 | Change the seed | partly | after a finished run: "This fill belongs to an older document revision."; a change during a running solve was not reached (covered by the mounted tests) |
| 23 | JSON export, changed seed, import | works | file picker and download held inside the page; also used to open a 16³ document. Other formats not tried |
| 24 | Reload | faulty (shell), works for a small document | after the session with 16³/32³ resizes and imports: "The saved document could not be opened. It stays unchanged; download it or start a new document. What you see now is not saved." |
| 25 | English and German, light and dark | works | both seen in both windows and panels |

## Shell and site (exact wording)

1. 3D views: arrow keys are consumed by the orbit controls, so no editor can bind bare arrows there.
2. Reload of a large history, console: "a folder read-back could not be restored … plugin.document-load.failed … `native construction exceeds original Job grant`".
3. Command palette search "Raster ändern" answers "Keine Treffer" although the command is listed as "Raster ändern…".
4. Known: forms show declared defaults, picker "No example" after reload, stale finished run stays in "Tool runs" after the document changed.

## Not testable

Native file dialogs and downloads; the fixes above (no core link); `bun` is not on this machine's path, so the changed TypeScript tests were not run (the colour values were checked with three.js under node).
