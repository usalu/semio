# Interim acceptance, 28 Dec (rule: nothing that works in final7 may be worse)

Run: `./int-run.sh <site> A|B|C [name]`; stop: `./int-stop.sh`; a rerun skips finished steps. Sites: `🗑️generated/site-int-new` (`./site-int.sh module <root>`), fallback `🗑️generated/site-f7-int*` (`./graft-final7.sh <folder with procedural-new, draw-new, …>`). Timing runs never set `SEMIO_RUNTIME_DIAGNOSTICS`; a diagnostics run is a separate run.

## A. procedural + draw
| Check | final7 (baseline) | site-int | site-f7-int |
|---|---|---|---|
| Cold start 2D / 3D to drawing | 16.2 / 26.7 s | | |
| 2D single drag, 10 runs: drawn | 3/3; from the Pages folder 1/2 (one "no retained owner"); final4 8/10 | | |
| release -> first change / final drawing | not measured / 7.7-9.0 s | | |
| refusals, lost ticks | 1 lost tick in 3 of 3, no refusal notice | | |
| 2D rapid, 5 runs | not run (final4 5/5, final5 1/1) | | |
| Reload a saved document, 6x: stuck | upgrade reloads 3 of 4 stuck; final5 as published 3 of 6 | | |
| ALL 2D examples: drawn, seconds | not run (only Demo ever drew) | | |
| Export Drawing, settled / after a move | no file, no message | | |
| Import into a fresh profile | imported, visible after reload (final6 code) | | |
| Re-import of a stored document | refused "Nothing was changed", records identical | | |
| Zoom to fit after wheel-out | works (397 -> 604 px) | | |
| Own zoom kept after a slider drag | no (redrawn fitted) | | |

## B. + brep + math
| Check | final7 | site-int | site-f7-int |
|---|---|---|---|
| 3D single drag, 5 runs: drawn / red notice | final4 5/5 drawn, notice in 4; pill stays 7/8 | | |
| pill settles 7/7 | no | | |
| ALL 3D examples | not run on final7 (published C: none but the column) | | |
| 3D export (STL) | not run | | |
| Section and measure tools (`tools-3d-browser-steps.mjs`) | not in final7 | | |
| Long press, search, node descriptions | not run | | |

## C. across
| Check | final7 | site-int | site-f7-int |
|---|---|---|---|
| Upgrade from the Pages folder, saved document | value kept, new scripts load; drawing as in the reload row | | |
| German | works (final5) | | |
| Start page | works | | |
| Console errors while working | none in the smoke run; "stale immutable document root", "no retained owner" seen | | |
| Acceptance checks (`acceptance.mjs`, 70) | not run | | |

## The 70 acceptance checks: read against what was seen tonight (static, not run)
- Still apply as written: 2d.1-4, 7-11, 17, 20, 23, 25-30, L1-L5; 3d.1-4, 7-11, 14, 15, 17-22, 24-30, L1-L5.
- Text of `browser-acceptance-checklist.md` outdated: 2D and 3D have a "Zoom to fit" button (2d.18, 3d.16 "no button"); the 2D example picker lists several examples (2d.4 "only one"); "Set Locale" is in the View menu (2d.2, 3d.2 "no control in the editor"); the File menu has "Export Document" and "Import Document" (2d.25, 3d.25).
- Expected to fail for a known reason, keep: 2d.15 pick in the preview (missing), 3d.23 3MF (missing), 3d.12 copy/paste and duplicate (listed missing), 2d.20-22 export (no file tonight), 2d.L2 graph failure notice (patch 57 changed when it shows).
- Not judged: 2d.5, 6, 12-14, 16, 19, 21, 22, 24; 3d.5, 6, 13.
- Not covered by the 70: overlap pick list, stuck "Computing" after reload, re-import refusal, flow host recovery, section and measure tools, upgrade from a published build.
