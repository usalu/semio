# Browser acceptance, 2026-12-28

Installed Chrome, frozen static sites on localhost, one Chrome at a time, with builds running on the same 16 GB machine. The build number is the port: 6341 `20d151c5`, 6342 `def7fffb`, 6343 `9eff0bc0`, 6344 `8595d960`, 6345 `cac1805d` (release candidate), 6346 `7d90b684` (build 15). Build 16 was not served while this ran.

## Open product defects (6346), most severe first

1. **Import Model over 64 KiB kills the editor.** Family House, Export Model JSON (127 101 bytes), Import Model: `plugin.command-wire-exceeds-maximum: 68689 bytes over 65536`, then `InvariantViolated: typed producer changed its original action storage or factory`, the actor dies, nothing is said on screen. Reproduced 3 times, `site/repro-import-1228.mjs`. Fixed in source for build 16.
2. **The glTF export drops an element after undo.** Door, undo, window on the same spot: window in plan, 3D, JSON and IFC4, not in the glTF, until another commit. `site/repro-undo-3d-1228.mjs`, `site/repro-gltf-1228.mjs` (cases b, d, e fail; a and c pass). Fixed in source for build 16.
3. **A refused drag is silent.** Project without terrain or revision: Building Pad Tool and Revision Cloud Tool store nothing, say nothing and leave the red preview; console only `bim.create.terrain-missing` / `bim.create.revision-missing` (`✏️editor/🧵️gestures/🏔️site`, notices exist in `📢️fault-notices`). `site/probe-site-tools-1228.mjs`, shot `silent-refusal.png`.
4. **Edits are slow** (table below): a drawn wall takes about 0.9 s to show in the plan and 4.7 s in 3D.
5. Minor: after a reload of an edited example the header picker reads "Demo House" while the edited document is restored (`site/probe-reload-example-1228.mjs`); an example opened and not edited is not kept.
6. Minor, visual: dimension, spot and detail linework is very pale and small at the default zoom; scrolled outliner rows are painted over the panel's tab bar (`outliner-over-tabbar.png`); newly drawn walls are not selected.

7. **An imported IFC file has no views**: the Plan window stays empty and says "No plan yet: draw with any tool, or press Start with a ground floor" although storeys, a wall, a column and a slab exist. Shot `ifc-import-no-plan-mixed-units.png`.
8. **Mixed units in Properties**: with the project in millimetres, Axis "0, 0 → 5, 0", Top "3" and Top elevation "3" are metres without a unit; the other lengths show mm.

Fixed during this run and verified: plan window dying after three 20 m walls, app not starting after opening Properties (6342); click beside a handle reshaping a wall, mixed selection showing one kind (6343, fixed per coordinator, not re-verified by me); lost first key of the entry line (6344); "cold quote" panic on undo after reload, seen once on 6344, none in 6 work runs on 6345.

## Release gate (6345, one run)

| Check | Result |
| --- | --- |
| wall drawn in 3D | pass (0.00 m off) |
| typed entry en + de, 7 cases | pass |
| first visit and reload, 2 visits | pass |
| keyboard only: wall, snap, door (en) | pass |
| upgrade from the published site (`git archive HEAD`) en + de, 9 rows each | pass |
| work en + de, 3 runs each, 12 rows | pass, no panic |
| race, both provocations, en 3 runs, de 1 | pass |
| no service worker: notice, edit, reload loses it, en + de | pass |
| placement and section box | 5 rows failed on a wrong setup or on defect 2; re-run on 6346 below |

## 6346

| Check | Result |
| --- | --- |
| typed entry en + de; no service worker en + de | pass (run on 6344) |
| work en + de; race; upgrade; wall in 3D; first visit | not run on 6346 |
| placement: calibrated, face door perspective, draw wall, pick door, preview mark, move column, working plane, drag column top; section box setup, delete, undo, copy, move | pass |
| placement: face window perspective, face door and window orthographic | FAIL, defect 2 (opening stored, not in the glTF) |
| keyboard de | pass |
| sheet DXF export; IFC colours and quantities | pass |
| scope box stored; hatch filled region; callout; section view drawn | pass |
| dimension angle, radius, diameter; spot elevation, coordinate; detail line; insulation; break line | stored and drawn (picture reviewed); the runner's picture test cannot see the pale linework |
| spot slope | FAIL: nothing stored on the slab (the tool saw outlines only; fixed in source per coordinator, not re-run) |
| terrain (Create Entity) | stored (own probe) |
| building pad, revision cloud | FAIL, defect 3 (fixed in source, not re-run) |
| foundation (add type, arm, click a wall) | pass, by hand |
| terrain point (4 to 5 survey points, shown in Properties) | pass, by hand |
| hatch cut material | pass |
| selection: outliner follows plan and 3D | pass, by hand (re-picking the selected element after scrolling away does not scroll back); the scripted rows still fail on their own pick sequence |
| title block follows project, en + de | pass |
| millimetres: IFC import and export, en + de | pass (wall 5 m); see defects 7 and 8 |
| mullion section and family quantities, en + de | waits for build 16 (import over 64 KiB) |
| section marked updating, en + de | FAIL as scripted: the mark was never seen (0 times) although the drawing changed; whether the recompute was too fast to mark is not examined |
| stale-s1 (spot, revision cloud), stale-s2 | not judged: the edit was not visible to the picture test (s1 cloud and s2 need a revision, defect 3); reload agrees |
| stale-s3, s4, s5, s6 | waits for build 16 |
| stale-s7 | not run: no control creates a material under a chosen id |

## Latency and load (6346)

Load average 10 to 18 while measuring, so these are upper bounds for an idle machine.

| Model (one load each) | Interface | Plan drawn | 3D drawn |
| --- | --- | --- | --- |
| default page (Demo House) | 3.0 s | 3.0 s | 3.8 s |
| `?example=house` | 11.7 s | 11.7 s | 17.1 s |
| `?example=office` | 4.6 s | 4.6 s | 8.5 s |

A first load measured by `bim-editor-speed.ts` under load 15: plan 4.9 s, 3D 8.3 s.

Edits on the Demo House (`bim-editor-speed.ts`, 8 samples asked, n as recorded):

| Action | n | p50 plan / 3D | p95 plan / 3D |
| --- | --- | --- | --- |
| draw wall (commit) | 10 | 0.91 / 4.69 s | 1.92 / 5.65 s |
| move wall (drag commit) | 1 | 1.90 / 3.42 s | one sample |
| undo | 4 | 1.03 / 1.56 s | 1.18 / 1.83 s |
| change a property (wall axis to shown length) | 8 | 0.28 s (Properties) | 0.32 s |
| hover plan / 3D | 6 / 19 | 224 / 3 ms | 270 / 6 ms |
| wall preview, drag preview (plan) | 7 / 7 | 182 / 292 ms | 191 / 518 ms |

Not measured: edit latency on house and office (both runs exceeded 7 min and were stopped), storey switch and open schedule (the script's steps found no change / no button).

## Drivers

Changed only how things are found or reached: surface ids, the entry line, export option values, File > New form, closing export notices and panes, fit-plan darkness threshold, a lower pixel-difference for pale linework, face openings read from the JSON export (the glTF is still required), visible measuring points where the near wall hides them, keyboard walls read from the JSON export, copy-oracle tie-break. One expectation changed on instruction: `section-box-move` lets a hidden wall joined at both ends follow.

## Prepared for build 16

- `BASE=http://127.0.0.1:6347/ bun site/repro-undo-3d-1228.mjs <folder> 4`
- `ONLY=placement bun site/accept-ccx.mjs http://127.0.0.1:6347/ <folder> en`
- `BASE=http://127.0.0.1:6347/ bun site/import-large-1228.mjs <folder> a,b,c 5` (127 KB JSON, Office Building IFC4, multiplied model of about 5 MB; never run, the multiplied model is not yet validated by an import)
- `site/repro-example-reload-1228.mjs` (coordinator, not run); `sh site/rows-1228.sh <url> <folder>` for the repaired rows
- `sh site/gate-1228.sh <url> <folder>` with `FIRST` and `SECOND` for the smoke; `rest-1228.sh`, `rest2-1228.sh` for features and values

## Build 16 (6347, `f9116d3e`)

### Open defects, most severe first

1. **Large models do not load, without a word.** Family House side by side x10 (300 walls, 278 KB JSON) through Import Model: guest memory 113 MB, 139 MB at 32 s, 500 MB (93 % of 512 MB) at 43.5 s; then the plan "could not be drawn" (items 4098 of 4097), `analyseModel` starts and nothing more happens. Office Building x38 (2280 walls, 3.5 MB): after 10 min the Demo House is still shown. Spacing does not matter (20 m and 1000 m alike). `site/measure-import-1228.mjs`.
2. **Properties refuses edits of anything the plan window does not show.** Family House as loaded (plan shows the basement), select "Ground Spine" in the outliner, change its name or storey: "Nothing selected is shown in this window. Show it first." (`bim.selection.hidden`). Shot `edit-refused-other-storey.png`.
3. **File > Open of a JSON export does nothing**: `file-open-failed ... no surface registered for s.stdio.json@rfc8259/*#editor`, no message.
4. **Slow after import**: 90 walls appear at 33 to 35 s, 3D at 48 to 54 s, one more typed wall takes 21 to 25 s; the 3D window shows the previous document meanwhile with only a thin progress bar.
5. Once (also once on 6345): File > New, Empty project, left the Demo House on screen with the title "Untitled 2"; 9 repeats were fine.
6. `TRIAGE cam ...` lines are logged as console errors (debug leftover).

Fixed and verified on 6347: glTF export after undo; import above 64 KiB (127 KB JSON, Office IFC4 1.8 MB); refused commands keep the editor alive and say why; refused drag shows its reason and the red preview goes; spot elevation and slope in a room; example reload and picker (en, de).

### Checks

| Check | Result |
| --- | --- |
| import (a) 127 KB JSON | pass: 9 s, menu 82 ms, longest frame gap 83 ms, survives reload |
| import (b) Office IFC4, 1.8 MB | pass: 5 s, survives reload (no views: known) |
| import (c) 3.5 MB | FAIL, defect 1 |
| x3 / x4 / x6 / x10 side by side | walls 35 s / 58 s / 102 s / never; 3D 54 s / 86 s / 136 s / never; memory 268 / 313 / 408 / 500 MB |
| repro-undo-3d, 4 rounds | pass |
| placement 3D, all rows incl. the face rows | pass |
| spot elevation and slope mid-room | pass (picture: ±0.00 and 0.00 %) |
| building pad and revision cloud refusals | pass |
| example reload, en + de | pass |
| three bad files (one 70 KB) and a refused revision cloud, then a wall and undo | pass |
| mullions | pass (area 16.8, volume 0.513, equal after reload) |
| stale-s3 to s6 | not judged: the scripted rows fail on driver steps (library and diagnostics navigation, a picture taken with a panel over the plan); not re-done by hand |
| gate (wall 3D, typed entry, first visit, placement with section box, keyboard, upgrade en+de, work en+de x3, race, no service worker) | pass; only the "no console error" rows fail, on the TRIAGE lines |

## Build 17 (6348) and 17b (6349, `05582dcb`, now in the Pages folder per the coordinator)

17b is the same program as 17 with a newer interface. Rows say which was tested.

### Open defects

1. **German coordinate field refuses German input** (17b): Properties, Achse: "0; 0 → 7,5; 0" or "0 0 → 6 0" is refused ("Diese Änderung konnte nicht übernommen werden", `bim.set.value-invalid`); only "0, 0 → 7, 0" is taken, while the entry line takes "x; y".
2. **Phase "None" cannot be chosen** (17b): choose Demolished, then None: refused (`'' is not a valid value for 'phase'`); in English no message is visible.
3. A name typed with spaces at both ends is stored with them (17b).
4. Not re-tested on 17: large models (not solved in this build, per coordinator), Properties edits of elements the plan does not show (fix comes with build 18), File > Open of JSON (says it could not be opened; works in build 18).
5. Minor: the header picker keeps "Demo House" after an import; roof level labels overlap in elevations; the plan of an imported building is not framed to fit; the WebGL-lost notice has its first line under the window's chips; End and Home do not move within long panels.

### Lost edits

Fixed in 17b. Broken in 16 and 17: in a millimetre or feet-inch project a length field took only its first edit (`site/repro-unit-field-1228.mjs`). On 17b, `site/fields-1228.mjs`: millimetres, feet-inches and metres, six or more values in a row by Enter, Tab and a click elsewhere; a refused value and a valid one after it; undo in between; German decimal commas; four project fields three times each; two edits within 150 to 320 ms in one field and in two. All stored.

### Checks

| Check | Build | Result |
| --- | --- | --- |
| load cold / warm, plan drawn, median of 3 (6347 for comparison) | 17 | 2.34 / 1.43 s (16: 2.38 / 1.89 s) |
| console on boot | 17 | no TRIAGE lines; one `setCamera refused ... cancelled` warning in 1 of 3 |
| IFC import: plans per storey, ceiling plans, one section, four elevations, drawn | 17 | pass (pictures) |
| import and File > New: no old document shown as current | 17, 17b | pass: progress and "updating"; New 10 of 10 on each |
| no length without unit in Properties (millimetres) | 17 | pass: values or labels carry the unit |
| dimension, spot elevation, detail line readable, light and dark | 17b | pass (dimension, spot in both; detail line in light) |
| export right after a drag holds the dragged place | 17b | pass |
| value typed, then a click elsewhere, is kept | 17b | pass |
| outliner below its tabs | 17b | pass |
| file above 64 MiB; unreadable file; File > Open of JSON: message in en and de | 17b | pass |
| WebGL context lost and restored | 17b | pass: notice, view returns, editing goes on |
| long outliner and Properties reachable by keyboard | 17b | pass with arrow keys |
| clicks in 3D do not reach through walls (columns behind) | 17b | pass |
| x3 side by side, 20 m: walls / 3D / one more wall / memory | 17b | 17 to 35 s / 62 s (one run) / 7 s (one run), not stored after 60 s in another, stored in a third by hand / 268 MB |
| the Pages folder served locally: first visit and upgrade | - | not run (memory) |

### Speed, p50 / p95, one Chrome on the GPU, load average 8, 5 samples asked (n = 1 to 7)

| Action | Demo House | Family House | Office |
| --- | --- | --- | --- |
| draw wall, plan | 0.30 / 0.35 s | 1.39 / 2.51 s | 0.15 / 1.21 s |
| draw wall, 3D | 0.62 / 0.67 s | 3.47 / 7.58 s | 1.10 / 1.41 s |
| undo, plan | 0.21 / 0.35 s | 0.40 / 1.85 s | 0.33 / 0.45 s |
| undo, 3D | 0.32 / 0.50 s | 0.62 / 2.29 s | 0.66 / 0.92 s |
| drag commit, plan (one sample) | 0.17 s | 1.01 s | no change seen |
| hover, plan | 81 / 106 ms | 142 / 161 ms | 126 / 141 ms |
| wall preview, plan | 79 / 90 ms | 77 / 126 ms | 61 / 136 ms |
| plan / 3D drawn at load (one sample) | 2.5 / 2.9 s | 6.0 / 14.2 s | 3.5 / 8.0 s |

Build 16 on the Demo House (load 10 to 18, so not the same conditions): draw wall 0.91 / 4.69 s. No build 16 numbers exist for Family House and Office.
