# 🧪️ Acceptance of the `ccx` version

Written by reading `~/.frz/ccx` and `~/.frz/bim-1223e`. **Never run in a browser.** Verified: syntax of every script; the glTF reader, the BCF writer and the picture judge without a browser.

| Script | Does |
| --- | --- |
| `accept-ccx.sh` | everything, or one group |
| `wall3d.mjs`, `ifc-walls.mjs` | a wall clicked in 3D is stored where clicked, read from the IFC4 export; `bun wall3d.mjs <url> <folder>` |
| `accept-ccx.mjs` | the new scenarios; `GROUP=gate\|features\|values`, `ONLY=placement,keyboard`; `bun accept-ccx.mjs <url> <folder> [en,de]` |
| `first-visit.mjs`, `first-visit-judge.mjs` | `bun first-visit.mjs <url> <folder> [visits]` |

## One command

From the repository root. `FIRST` = the published deploy folder, `SECOND` = the new one (without them the upgrade law counts as failed).

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/site"
FIRST=… SECOND=… sh "$T/accept-ccx.sh" http://127.0.0.1:6332/ "$HOME/.frz/accept"              # gate, features, values
GROUP=gate FIRST=… SECOND=… sh "$T/accept-ccx.sh" http://127.0.0.1:6332/ "$HOME/.frz/accept"   # one group
```

## Which component is judged

`COMPONENT=ccx` (default) owes every check. `COMPONENT=1223f GROUP=gate` judges the hotfix (1223e plus the building placement of the 3D window): the wall drawn in 3D, placement, first visit, upgrade, work and the race run; `keyboard` is printed as `NOT JUDGED` (the keyboard cursor is in `ccx` only). The script is told, it cannot read the component from the page: name it truthfully.

```sh
COMPONENT=1223f GROUP=gate FIRST=… SECOND=… sh "$T/accept-ccx.sh" http://127.0.0.1:6332/ "$HOME/.frz/accept"
```

## Groups, languages, time

Estimates, not measurements. Basis: this machine under load opens a house in about 11 s (ready plus 8 s settle = 19 s per load); the scripts' fixed waits; 10 to 40 s per export or import.

### gate (may the version go to the user?): about 23 min

| Part | Arithmetic | min |
| --- | --- | --- |
| `wall3d.mjs`, EN | under 3 (estimate) | 3.0 |
| `typed-entry.mjs`, EN and DE (points typed with spaces, German decimal comma) | 5 loads × 40 s | 3.5 |
| `first-visit.mjs`, 2 visits, EN | 2 × (2 loads × 20 s) | 1.4 |
| `placement`, EN | model 45 s + placement 20 s + 3D calibration 45 s + 6 3D checks × 15 s + box file, import, restore 75 s + 6 glTF exports × 10 s + delete, copy, move, undo 45 s | 6.0 |
| `keyboard`, EN | new model 35 s + keys 25 s | 1.0 |
| `upgrade.mjs`, EN | 4 loads × 20 s + walls and fixed waits 35 s | 1.9 |
| `work.mjs`, **EN and DE** | 2 × 135 s | 4.5 |
| `race.mjs` 3 runs per crash, EN, mode `fixed` | 6 runs × (load 19 s + setup and provocation 25 s + one more wall 6 s) | 5.0 |
| **Sum** | 3.5 + 3.0 + 1.4 + 6.0 + 1.0 + 1.9 + 4.5 + 5.0 | **26.3** |

German in the gate: `work.mjs` only. 23 minutes are accepted: a crash while drawing weighs more than the minutes.

`race.mjs` in mode `fixed` (the crashes of 1223c are fixed): no crash in any run is the pass, every crash a failure, and each run must have drawn its walls and accept one more. Mode `expected` (default of the script; `RACE=expected` for `accept.sh`) is for a component that still crashes: it must survive, and a crash that never happens proves nothing.

Cut from the gate (in `features`): outliner follows selection (`selection`, 2.5 min); `upgrade.mjs` is EN only (DE in features), `first-visit.mjs` 2 visits instead of 4.

### features: about 31 min

`race.mjs` 1 run DE, `fixed` (1.7); `upgrade.mjs` DE (1.9); `selection` EN (2.5); `keyboard` **DE** (1: the announced words); `site` EN (4); `annotations` EN (5); `millimetres` **EN, DE** (4: unit names, number format); `exports` EN (2); `title-block` **EN, DE** (2: the placeholder text); `mullions` **EN, DE** (6: shown numbers).

### values: about 15 min

`section-updating` **EN, DE** (3: the mark is a text); `stale-s1` to `-s6` EN (12). All three groups: about 69 min.

## `first-visit.mjs` judges by itself

It takes the 3D window's rectangle from the page (`[data-surface-id]` of `bim-edit-world`) and looks for the model's wall tint (`r − g` 18..70, `r − b` ≥ 34, `130 < r < 245`), leaving out the gizmo corner (90 × 130 px).

| Bound | Value | Chosen from |
| --- | --- | --- |
| model free of the edges | no tinted pixel within 6 px of any side | every close-up reaches two or more sides |
| share of the window | 4 % to 45 % | whole-house views measure 9.1 % (1280) and 11.4 % (1600); close-ups 25 to 52 %; an empty view 0 % |
| reload agrees | share within 2 points, each side of the model's box within 2 % of the window | identical saved pairs differ by 0; the tolerance allows antialiasing |

Result on saved pictures (no browser):
- **pass**: `acc/layout/drawn`, `reload1` (1600 and 1280), `reload2-1600`.
- **fail, close-up**: `acc/layout/fresh-1600`, `-1280`, `reload2-1280` (itself a close-up), `site-1223e/shots` `first-en-GB`, `first-de-DE`, `again-de-DE`, `work-drawn`, `online/*`, `l`, `d`, `four`.
- **fail, empty**: `again-en-GB`, `work-again`; also `tabfix-*` (3D window covered).

No saved picture of a good **first** visit exists; the passing views are the same house after a wall was added. The colour is that of the Demo House walls: another start model or tint needs a new rule.

## Checks

Sources are paths under `✏️editor` of the BIM subset in `ccx` unless stated.

| Check | Expected | Source of the expectation |
| --- | --- | --- |
| `keyboard-wall` | keys alone draw a wall with two different ends | `keyboard-cursor-1223.md`; host `📐️Canvas2dHost/🎯️keyboard-cursor`; `🧵️gestures/⌨️cursor` |
| `keyboard-snap` | from 1/10 step beside the end, the next wall starts exactly there; "Endpoint"/"Endpunkt" announced | same; `snap_endpoint`; field `axis` = `x, y → x, y` |
| `keyboard-door` | 2 walls, 1 opening, offset = first wall length − one cursor step (±2 mm) | lattice rule of the cursor; opening field `offset` |
| `selection-plan-scrolls`, `selection-world-scrolls` | 3 picked elements, each row `aria-selected` and in view | outliner `windows.reveal` |
| `foundation` | `foundation` count +1, 3D changes (needs a foundation type first, added in the Library panel) | `🧵️gestures/🏔️site` |
| `terrain` | `terrain` +1, 3D changes | `create_terrain_row` |
| `terrain-point` | survey points 4 → 5 | 4 corner points of a new terrain; field `point_count` |
| `building-pad`, `scope-box`, `revision-cloud` | count +1; the latter two change the plan | `🧵️gestures/🏔️site` |
| `dimension-angle`, `-radius`, `-diameter` | `dimension` +1, plan changes | `🧵️gestures/📏️annotate/🌀️curved` |
| `spot-elevation`, `-coordinate`, `-slope` | `spot` +1, plan changes | same; slope needs the slab the scenario draws |
| `detail-line`, `hatch-filled-region`, `insulation`, `break-line` | `detail` +1, plan changes | `📏️annotate/🖊️drafted` |
| `callout` | `view` +1, plan changes | same (no view selected → detail view) |
| `hatch-cut-material` | plan changes with the material category | `💡️inferences/🪵️material-hatches` |
| `section-view-drawn` | `view` +1, section window changes | `armDrawSection` |
| `section-marked-then-current` | after undo "Section · updating"/"Schnitt · wird aktualisiert" seen (MutationObserver), then gone, drawing differs | `🖥️play-app` `section_body`, `status_updating` |
| `ifc-millimetre-file` | wall `0, 0 → 5, 0` | `📥️import/🏗️ifc/📏️units` fixture, `expected.wall.end` |
| `ifc-export-in-millimetre-project` | re-imported end x = 5 m (or 5000 if units survive) | **the exporter writes metres only** (`🧰️writer` `units()`); there is no millimetre export to test |
| `sheet-dxf-export` | `SECTION … EOF` with lines | `wired-1224.md` §3 |
| `ifc-colours-and-quantities` | `IFCSTYLEDITEM`, `IFCCOLOURRGB`, `IFCELEMENTQUANTITY` present | `wired-1224.md` §4 |
| `title-block-follows-project` | SVG of A-101 prints the new project name; placeholder "From the project: …"/"Aus dem Projekt: …" | `inherited_line`, `family-profiles-and-title-1224.md` |
| `mullion-section-quantities`, `mullion-family-quantities` | area, volume > 0; a family HEA 300 equals the inline I-section (±0.01), also after reload | audit C1; office asset parameters 300×290×8.5×14 mm |
| `stale-s1-spot`, `stale-s1-revision-cloud` | edit alone changes the plan; reload shows the same | `model-graph-dependency-audit-1224.md` S1 |
| `stale-s2-sheet-revision-cloud` | same on the sheet | S2 |
| `stale-s3-glass-density` | glass railing mass rises with density 2500 → 5000; same after reload | S3 |
| `stale-s4-type-tag` | renaming the type changes its tag; same after reload | S4 |
| `stale-s5-finding-storey` | unknown-code finding moves to Upper Floor; same after reload | S5 |
| `stale-s6-hidden-sweep` | Hide in view on a sweep changes the plan; same after reload | S6 (tests an element override, not a view filter) |
| S7 | **not run**, printed as `NOT RUN` | needs a material created under a chosen id |
| `placement-*`, `section-box-*` | see "The placement scenario" | |

## The placement scenario (`placement`)

Faults: `world::shows` compared building coordinates with the world section box; 3D presses were taken as building coordinates, the preview marks and the working plane stood at building heights, and column dragging compared the camera (world) with the column (building). Sources: `section-box-placement-1224-ccx.patch`; `ccx` `🪟️windows/🧊️world` (`to_plan`, `to_world`, `engaged`, `preview_items`, `shows`), `🧵️gestures` (lines using `to_plan`), `🎯️select` (`column_in_world`).

Model: 10 × 6 m walls in an empty model; site elevation `542`, building origin `6, 9`, rotation `30` (degrees in `ccx`, radians in 1223e; either rotates it). Typing and drawing in the plan are right in both versions and are the reference. The 3D top view (orthographic) maps plan to page as a similarity, found from two columns typed in the plan and proven by a third, so no camera is assumed.

| Check | Expected | Published 1223e should report |
| --- | --- | --- |
| `placement-3d-calibrated` | third column within 6 px | **ok** (typing and meshes are right there) |
| `placement-3d-draw-wall` | clicks at 2, 1.5 and 8, 1.5 store that wall (±0.15 m); the plan picks it there | FAILED: the plan finds no wall at 5, 1.5 (stored world coordinates) |
| `placement-face-{door,window}-{perspective,orthographic}` | a click on the face of the wall turned to the camera makes that opening there (±0.15 m along the wall) | 1223e and 1223f: nothing (fixed in `ccx`, `ccy`); `COMPONENT=1223f`: `NOT JUDGED` |
| `placement-3d-pick-door` | door clicked on the south wall: 1 opening at offset 5 (±0.2) | FAILED: `0 openings` |
| `placement-3d-preview-mark` | the typed point 5, 4.5 changes the 3D picture at that place | FAILED: `changed false` |
| `placement-3d-move-column` | column 7, 3 moved by two clicks to 7, 4.5 (±0.15) | FAILED: stored elsewhere (the step is rotated with the building) |
| `placement-3d-working-plane` | perspective: a column clicked on the floor stands under the click | FAILED: nothing or a column far from the click |
| `placement-3d-drag-column-top` | height up by > 0.2 m, position unchanged | FAILED: height unchanged (the column may move instead) |
| `section-box-setup` | box from a BCF file restored; 3D changes; world z > 500 | **ok** |
| `section-box-select-all-delete` | removed ids ⊇ visible, ∩ (hidden ∪ other storeys) = ∅ | FAILED: `affected []` (heights about 0 never meet a box at 540) |
| `section-box-undo` | same ids, same places | ok (nothing changed, no undo pressed) |
| `section-box-copy` | each visible element copied, no hidden one; undo restores | FAILED: `0 copies` |
| `section-box-move` | each visible element moved > 1.5 m, no hidden one except a hidden wall joined at both ends to moved walls, which follows so the joins stay closed (decided 2026-12-28); undo restores | FAILED: `affected []` |

The box is set through a BCF file written by the script (Import Issues, then "Restore the viewpoint"); ids and world boxes come from glTF exports (`extras.id`), independently of the editor's visibility rule. It spans the model up to a split in the widest gap between the western edges of the elements; elements within 0.5 m of the split are listed, not asserted; openings and other hosted elements follow their host and are not asserted. A step that stored a stray element takes it back, so one failure does not cause the next.

The column **drag by the mouse** is the height drag in perspective; moving a column in plan view of 3D is done with the move tool (a mouse drag on a column in the top view is taken as a height drag, which has no height from straight above). That the published bundle equals `bim-1223e` is not confirmed, and the 1223e column is a prediction from its source.

## Not confirmed in the sources

A failure in one of these may be the script, not the editor. Check the picture first.

- DOM: menu rows carry `window-action.<id>` / `command.….<id>` (read in the shell); command and argument forms use the driver's selectors. Outliner, library, Issues and diagnostics rows are found by their text and `aria-expanded`; diagnostics nesting by `aria-level`; Properties and diagnostics rows are told apart by their ids.
- Click points and sequences: annotation, detail and site tools; arc wall as start, end, point on arc; picks in 3D and in the sheet; the typed move `0, 0` then `0, 3` in the 3D window.
- Keyboard: that the surface keeps focus and the cursor between the three checks, and that the camera does not reframe after the first wall.
- Picture checks assume a change is above the driver's 0.0005 pixel share (type tag, sweep, spot) and that reload frames the same.
- Create Entity offers Terrain, Sheet and Revision cloud (not library kinds). A foundation type is a library kind, so it is added with the Library panel's row `bim-library.add.foundation-type` (read in `📌️panels/🛍️library`; its DOM key is assumed). This is the one step of `foundation` not driven through the menu bar, because the menu cannot offer it.
- JSON variants (`mullion`, `stale-s3` to `s6`) rely on JSON export having the snapshot's shape and on an imported document surviving a reload.
- `stale-s2`: a revision cloud created with a selected sheet lands on that sheet (`create_revision_cloud_row`), assumes the selection is passed as parent.
- `section-box`: that 3D is the addressed window for Mod+A, Delete, Mod+D and the Issues row.
- `placement`: that an empty model creates column and door types on first use; that the outliner's first two rows are the site and the building; that 3D picture differences are large enough (threshold 96 per pixel) and that the view does not reframe between the three calibration columns; that a column's top can be grabbed 5 px under the top of its silhouette; that the third outlier column at 3, 20 always leaves a gap over 1.2 m.
- Family House scenarios choose it in the header's example list (the page starts on the **Demo House**) and assume a reload keeps that document; `reload` fails by name if the Demo House comes back.
- Race (mode `expected` only): whether the two crashes still happen. `race.mjs` fails when a crash kind never happens, so a component that no longer crashes fails there with "nothing proven", which is not a defect.

## The wall drawn in 3D (`wall3d.mjs`, first in the gate)

Demo House. Exit 0 stored as clicked (within 0.3 m), 1 elsewhere or not at all, 2 nothing proven. Run in a browser on 2026-12-24: 1223f 0.00 m, published 1223e 91.9 m.

## 3D input

A tool key reaches the 3D window only after one click on its empty ground (`driver.focus`); a click on the window's tab leaves the focus in the search field. A large input layer lies over the 3D canvas, so the element at a point is not the canvas. `placement` and `section-box` use `driver.focus` before every 3D key.
