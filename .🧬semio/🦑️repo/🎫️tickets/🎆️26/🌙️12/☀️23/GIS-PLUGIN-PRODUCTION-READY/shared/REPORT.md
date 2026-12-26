# 🌍️ Report: map and terrain as a static site

State of 26 December 2026, 11:22 (engine of 11:04). The site is a folder of static files: start page, `/map/` (gis2d) and `/terrain/` (gis3d), React renderer, English and German, no server. It lies in `~/Documents/gis.semio-tech.com`; Ueli commits and pushes. `HANDOFF-2.md` has the course of 25 and 26 December with every measurement.

## What it can do

| Map | Terrain |
|---|---|
| draw, move, duplicate, delete points, routes and regions; edit, split and join routes; snapping | sculpt, smooth, flatten; slope, aspect, hillshade, contours, profiles |
| attributes: add, change, remove, also for foreign ones | overlays with names from GeoJSON |
| import and export GeoJSON, GPX, KML, CSV; export SVG, PNG, PDF, DWG | import ASCII grids up to 16 MB (degrees or metres, any size, resampled to 129 x 129), OBJ, STL, PLY, glTF, LAS and more; export the same |
| several imports in a row, undo and redo, also after a reload | the same |
| place search, focus, fit to selection and import | fit to import |
| view, layer order and visibility, style and all other window settings are put back when a document is opened again | the same (colouring, display, render quality), with its last picture at once |

Both: work without a connection after one visit (the background map only shows tiles the browser still has), several documents per browser, backup and restore, viewer and editor, keyboard, phone layout, clear refusals in both languages.

## Speed (this Mac, release engine)

| Case | 24 Dec | 26 Dec |
|---|---|---|
| engine code / download | 208 MB / 35 MB | 149 MB / 33 MB |
| ready to use, empty browser cache, local server | - | Chrome 1.5 to 2 s, Safari engine 2 s, Firefox 2.5 to 5 s |
| reopen a map with 900 imported points | 13 s | 4.1 s, with other builds running |
| reopen a map with 1100 single edits | refused | 6.6 s |
| reopen a terrain (65 x 65 / 129 x 129) | 2.4 s / - | 2.4 s / 3.9 s |
| undo / redo an import of 900 points | 1 to 2 s | 0.6 to 1.0 / 1.7 s |
| import an ASCII grid 1000 x 1000 (12 MB) | refused | 8.9 s |

## Faults found by using it, and their causes

| Fault | Cause |
|---|---|
| a map with many edits or a large undo could not be opened again | history rows above 128 changes, more than 128 dependencies, a refused retirement step counted as progress |
| undo and redo dead after a reload | the author got a new identity |
| two quick imports, or an import into a new document, got lost | the first save moved the document while it was changed |
| opening took 13 s | every single value made its way through all nested receivers from the top |
| Duplicate, Join, Delete missing for several features | commands were added as actions and silently dropped |
| real elevation files refused | only degrees, at most 129 samples, 256 KB and exact millimetres were accepted |
| Fit Selection and imports showed the wrong area | the engine calculated with a window of one pixel |
| the first import did not move the map | the resize by the status bar sent the old camera back |
| a cancelled export could break the program | the framework booked a reserved return twice |
| a refused work loan blocked the next turn of a job | the outcome stayed checked out (framework) |
| after a reload the map showed the whole world | no window view was ever stored |
| the language of the start page did not reach the app | it kept its own setting |
| layers, style and colouring were lost after a reload | nobody stored the window settings (`💾️kept-view/🪟️window-configs` does now) |
| restoring the map's window settings never ended and blocked the app | ordered maps inside a window config got no original work permit, and a refused receiver could not be driven to its end (framework) |
| "The last change was not made" once in a while after a reload | every overtaken attempt was reported, although it is given again |
| Firefox stood still for up to 10 s at the start | it compiles the whole engine first; the optimizer now runs in six short steps (`SEMIO_WASM_OPT=steps`), merging similar functions brings the most |
| on slow machines a saved document could come up empty | the faster loading took many steps per unit; a phase starting late in a unit found too little allowance and refused for good. Another step now only starts while at most an eighth is spent. Found by the other session (3 of 42 openings with its document, 0 of 42 with maps before and after) |
| nothing worked without a connection | there was no service worker; `start/offline.js` asks the network first and answers from the kept copy only when that fails |
| credits of the terrain tiles hidden behind a button on phones | the 3D view did not know the height of the button rows |

## Tests

| Suite | Result |
|---|---|
| terrain editor on the sources of the delivered engine | 104 passed, 0 failed (mounted 33, windows 15, history 9, commands 14, unit 33) |
| terrain, small packages, from before the last framework changes | 139 passed, 0 failed |
| map, Rust tests with everything but the last loader change | editor laws 61 of 61, root 94 of 94 (stack depth apart), viewer 18 of 18 |
| map, Rust tests from before the last framework changes | small packages 301, features 22, panels 17, editor unit 13, active example 1, load units 1, stack depth 1, framing 1: all passed |
| map config package | 2 passed: a saved window loads with 0 to 4 changes, a damaged one ends in a refusal |
| document loading package (`semio-plugin-document-media`) | 16 passed, 0 failed, with the new law for the loader; three of its tests were outdated or had too small a budget and are corrected |
| history decoder | 67 passed, 2 failed (`taken-owner`, `cold fold`, failed before too) |
| window pair loader | 2 passed, 2 failed in their own setup ("funded fixture pair admission"); the same two fail without this work |
| map view, React | 205 passed |
| 3D view, React | 147 (Vitest) and 123 (Bun) passed, 3 failed: `section-and-edges` imports functions that do not exist, described in two other tickets |
| shell: first save, follow-up actions, dropped files, kept view and settings, notices | passed |
| slow machine (`stress.mjs`: three browsers, processor 5 times slower) | 42 openings, 0 lost |

The map suite ran before the last loader change (nearly fresh units), the terrain suite after it.

The two map tests that were open this morning pass. `gis_map_window_ownership...` showed a real gap (see the table of faults). `registered_map_out...` was a gap in the test helper: it never admitted the instance's cancellation issuer, which a real host does.
The job crates of the framework had 29 failing tests before this work; none was added. Five interface tests were red before too (spreadsheet completions 2, field association 2, palette drag 1).

## Known limits

- A window setting changed less than half a second before a reload is lost. Two tabs with the same document keep their own settings; the last one wins the next time.
- A map whose history holds large imports opens slower (over 10 s after several thousand imported points), and the viewer replays that history too.
- The first visit loads 33 MB; the engine has 149 MB of code. In Safari's engine the page takes 1.4 to 1.6 GB of memory for a few seconds at the start (map 0.4 to 0.5 GB afterwards, terrain 1.2 GB). Phones with little memory may end the page; this was not tried on a real one.
- The size comes from 554,000 small generic functions of the framework, spread evenly (`site/sizes.py`); there is no single part to cut.
- Terrains have at most 129 x 129 points; larger grids are resampled. The coordinate system of a metric grid is not read, the terrain is placed around the current one, with a message.
- The `stdio` component is not part of the site: foreign formats beyond the map's and the terrain's own do not open; the console shows one 404 for it.
- Tested in Chrome, Firefox and Safari's engine (WKWebView, also at phone size). Not tested: the Safari app itself, real phones, touch in Safari, WGPU.

## How it is built

`site/` holds the whole chain; the copy is `~/.g/ui`.

| Step | Command |
|---|---|
| new copy | `new-copy.sh` |
| engine with names | `named-build.sh`, then `ship.sh` (strips the names, optimizes, publishes, bundles) |
| map renderer | `engine.sh "semio-framework-surface-component:🧰️framework/Cargo.toml"`, then `engines.ts` |
| Pages folder | `python3 -I assemble.py 🗑️generated/site-gis2d 🗑️generated/site-gis3d ~/Documents/gis.semio-tech.com` |
| look at it, measure | `serve.py`, `stress.mjs` (slow machine), `offline.mjs` (server switched off), `shots.mjs` (Chrome), `firefox.mjs` (a private copy of Firefox), `webkit.swift` (Safari's engine), scripts in `page/`, `open-profile.mjs`, `readable.py`, `sizes.py` |
| editor tests | `tests/one.sh <target>` (terrain) and `tests/map-one.sh <target>` (map) under `repo capacity run`: one compiler needs 5.5 GB, nothing may run beside it |

## Accident with the Pages folder

At 21:41 the folder `~/Documents/gis.semio-tech.com` was emptied, including `.git`. The copy script was called `copy.py`, the name of a Python standard module; the web server next to it imported it by accident, and it ran with the Pages folder as source and target at once. Both commits were on GitHub (`83fc7d8` on `⛳wip`, the commit the folder was on), so the repository was cloned again and the site written again; `git fsck` is clean and `git status` lists the same 14 new entries as before. Local git settings of that one repository, if there were any beyond the remote, are gone. The script is now `clone.py`, refuses every target outside `~/.g`, absolute prefixes and being imported, and the server runs with `-I`.
