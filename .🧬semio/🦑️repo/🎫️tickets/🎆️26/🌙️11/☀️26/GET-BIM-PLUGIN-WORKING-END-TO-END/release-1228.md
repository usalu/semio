# 🏙️ BIM release of 28 December 2026

## What is in it
The full-feature tree (`~/.frz/ccy*`, written 23 to 26 December, never compiled before) plus the fixes below. New against the site of 24 December: underlays (DXF, PDF, picture) with calibration, DXF model import, IFC insert under undo, foundations, terrain and building pads, wall profiles, detailing (lines, regions, break lines, components), callouts, revision clouds, keynotes, angular, radial, diameter and slope dimensions, spots, view templates, filters and graphic overrides, line and object styles, material hatches, scope boxes, pinning, tag all, fillet, stair turns, sun and shadows, schedule formulas, project units and information, templates, loading types from a file, help (F1), PNG and JPEG, OBJ, STL, COBie and DXF sheet export.

## Route
Plain cargo in private copies under `~/.sbct` (the queue-bound release pipeline had not finished in two days). Scripts: `release-1228/`. `go.sh N` = sync, optimised component (opt-level 2, `wasm32-wasip2`), site; `publish.sh` = verified copy into the Pages checkout, beside the committed release, without any git write.

## Defects found by running it, all fixed
| Defect | Cause | Fix |
| --- | --- | --- |
| Editor died at start | over 32 rows in one fixed node list | windowed sections for every BIM panel list |
| No example opened | example texts lacked new fields | texts blessed from the JSON snapshots |
| Plan died after three long walls | one record per hatch stroke, over 8 MB | one path per element; cut masonry is the 45° hatch of DIN 1356 |
| App never started again after opening Properties | one missing surface aborted the boot | treated as a fault of that window |
| Panic after reload and undo | two handles of one registry in one owner, released in turn | `#[retire_owned(laddered)]` on four owners |
| First typed key lost | entry line mounted late | line owned by the window, mounted with the key |
| Click beside a handle bent the wall | no click tolerance from the press | clicks on any handle write nothing |
| Empty editor on a busy machine | starved initialiser judged a failure | retried (ported from live) |
| Editing blocked without browser storage | writes refused | documents live in memory until the page closes |
| glTF export missed an element | a window that took over the id of an undone door was wiped when the door node was retracted a second time | a hidden node is retracted once, and every retraction comes before every arrival |
| Reload showed the Demo House instead of the opened example, or named the wrong one | a chosen example was never written, nor where a document came from | both are kept per program; not covered: a second tab on the same document, and the name after undoing a choice made before a reload |
| Import of a model file above 64 KiB killed the editor | file text travels inside one command limited to 64 KiB | the three commands that carry a file take up to 64 MiB |
| Slope and elevation spots missed the floor | the pick saw outlines only | the floor or roof under the click is taken |
| Refused commands killed the editor; refused drags said nothing | custody of a refused command stayed; refusals of gestures were never told | ported from live; told once per gesture in English and German (build 16, seen in Chrome) |
| Only the first edit of a field was stored (units, trimmed text, refused values) | the field waited for exactly the typed text to come back and held every later edit | a field without a revision is acknowledged by its own send; seen in Chrome on 17b |
| An imported IFC file showed no plan | IFC holds no views | every storey gets a plan, a building without views also a section and four elevations |
| Lengths without unit in Properties of a millimetre project | texts written in metres | every length and coordinate follows the project unit; stored values stay in metres |
| Properties refused elements the plan does not show | the rule for moving and deleting unseen elements hit typed values too | value edits always reach the listed elements (build 18) |
| The previous model stayed on screen after an import or File > New | a late refresh of the replaced document overwrote the new one | windows show loading from the replacement on |
| An edit could be lost on a quick switch of programs | a document was dropped before its history had arrived | the program is asked first, and the document is kept if it does not answer |
| Export right after a drag missed the last step | the document was read before the release was applied | reading waits for the release |
| Beams and columns with a profile family lost their shape in IFC, then vanished on the next save | only the family id was written | the family travels with the type, and an element without a body is written with its record (second half not in build 18) |
| Models of more than about 100 walls stalled the editor | energy compared every room with all rooms and solids of a storey, rooms and drawings were built in one piece | linear energy, rooms and solids, drawings sent in chunks (build 18 and later, being measured) |

## Builds

| Build | Port | State |
| --- | --- | --- |
| 16 | 6347 | all functional checks passed; superseded |
| 17b | 6349 | in the Pages folder since 28 December, 23:59; known gaps: large models, IFC profile families, Properties on other storeys, File > Open of JSON |
| 18 | 6350 | test build only: carries debug output (CLIPDIAG) and the first version of the new room calculation |
