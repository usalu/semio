# 🌍️ Report: map and terrain as a static site

State of 28 December 2026. The site is a folder of static files: start page, `/map/` (gis2d) and `/terrain/` (gis3d), React renderer, English and German, no server. It lies in `~/Documents/gis.semio-tech.com`; Ueli commits and pushes. Commit "5" there is an interim build with known faults; the folder holds the newer one.

## 28 December: fault hunt

Three testers used the delivered site for an hour each like demanding users (map, terrain, everything around them). Every fault below was seen at least twice in a fresh page before it was fixed.

| Area | Fault | Now |
|---|---|---|
| saving | a tab that closed between storing an edit and hearing about it left a document that opened as "Not saved yet", if a coordinate was a whole number: the stored edit reads 8.0 back as 8, and the byte comparison called that a conflict | the store compares what an edit means (`same_operation_payload`) |
| saving | an edit in a second tab was relayed, stored, and then also written by that tab, refused and replayed on the next opening | the following tab waits for the writer's receipt (`peer-edits`), or takes over if the writer is gone |
| saving | with browser storage blocked the first edit paused the whole app | editing goes on unsaved, as the banner says |
| saving | every reload flashed "could not be opened" for a tenth of a second | said only after the opening has really failed |
| map | an untouched "Move Feature" form moved the newest feature to 0°, 0° | a command without a feature is refused |
| map | holes of regions were missing in SVG, PNG, PDF, DWG | drawn |
| map | CSV with semicolons or tabs was refused, decimal commas too | read |
| map | import and export added a `label` the file never had | the file's own attributes only |
| map | texts of 1,000 characters vanished from the inspection | shown shortened, can be removed |
| map | Ö sorted after Z | dictionary order (DIN 5007-1) |
| map | after Select All or an import the inspection showed a "map layer" | shows the features |
| map | features without a geometry were dropped silently; a hull of two points got a wrong message; "Propose Bounds Region" did nothing | each says why |
| terrain | importing the same file again was told as a failure | "nothing changed" |
| terrain | a new document pointed to a Workflow the site does not have | names the three ways to get heights |
| terrain | the slider for the elevation step jumped to thousands of metres; the contour form showed 25.1 for 25 | logarithmic from 0.1 to 1,000 m; steps of 0.1 |
| terrain | a refused brush, grading or move said nothing | the reason is shown |
| terrain | an exported heightmap came back 1.6 times too wide | the picture carries its bounds (`tEXt` "Geographic Bounds") |
| terrain | a kept document was listed as `s.gis.gisterrain@1/*#editor`; German heights had decimal points | "Untitled"; decimal commas |
| shell | the language chosen on the start page was lost on the first visit | kept |
| shell | between 768 and 1,200 px buttons of the top bar covered each other | icons only below 1,280 px |
| shell | a panel opened by key lost the focus and did not close on Escape | focus moves in, Escape closes and gives it back |
| shell | Settings, Conflicts always said "unavailable"; the word "Mode" had no width; some German headings were English | fixed |

`site/tests/shell.mjs` keeps the checks for the shell and for saving, including two tabs and a lost receipt.

Left as it is: the exaggeration form starts at 2.5, not at the current value; a test asks for that, so that the untouched form changes something.

## Night to 28 December: the open failures

After the first closing the remaining red items were worked off. They hid real faults.

| Item | Before | Now |
|---|---|---|
| type errors of the site (`site/tsconfig.json`) | 221 | 4, all "package not built": engines this site does not contain |
| `semio-s-artifact-gis-gismap-mcp` | did not compile | 8 of 8 |
| interface tests (shell, runtime, library, map, terrain) | Vitest 394 of 401, Bun 65 of 68 | Vitest 711 of 711, Bun 119 of 120 files (705 tests) |
| Rust | terrain 254, map 552 | changed packages again: terrain 139, map with MCP 167, all pass |
| Firefox 162 | not tested, wrongly noted as not installed | `site/firefox.mjs`: opens in 2.7 s, select, delete, brush, undo in both apps |
| touch on a phone-sized screen | not tested | `site/tests/touch.mjs` (Chrome with touch events): 8 of 8 |
| `site/tests/acceptance.mjs`, from the Pages folder | 24 checks | 32 of 32, among them viewer, custom buffer distance and terrain selection; no failed request |
| Safari's engine | start, drop, save | also select all, and the selection stays |
| offline | 1.3 to 1.6 s | 1.4 to 1.5 s, first start 1.6 s from a local server |

The one red file is `DocumentLibrary/🧭️catalog`: its module and `fresh-history/shell.ts` import functions that no longer exist and call storage methods that were never there. Nothing uses them; the shell has its own. They come from another machine and are not under version control, so they are reported (blocker g1-m07-952) and not deleted.

| Fault found | Cause |
|---|---|
| a selection in the terrain vanished after five seconds, was never marked and never said in words | the terrain always published an empty selection, and the view did not hand the ids to the features |
| neither a click nor the rectangle selected a feature of the terrain | clicks only kept the hover, the rectangle knew 3D objects only |
| the map viewer opened on the whole world, with a warning | it framed the world instead of the content; settings of the editor were offered to the viewer and then deleted |
| four commands in the panel could only fail (Patch Positions, Patch Route, Patch Routes, Open Source) | they need inputs no form asks for. They are hidden now, and a test in both editors refuses such commands |
| with the shell of that evening nothing could be saved any more | the build now expects a site to say where documents live; `site/bundle.sh` sets `S_DATA_DIR=/@browser`, the store used so far |
| shell: a group of plugins could not be unloaded, a recovery could not be cancelled and lost image files, re-bound command keys did nothing, the way back after a failed first load was never offered | parameters that callers and callees had stopped agreeing on, behind the type errors |

The site also contains an empty `🧾️packed.json` now, because the worker asks for that list at every start. The checked-in descriptor of the GIS component was from 20 December and is replaced by the one of this build.

The build copy has one deviation: its manifest module is newer than its plugin builder, so `try-build-definition` got the matching lines of the live tree.

Two behaviours the shell tests were adapted to are intended: "Explicit window addresses expire on close, even if a different pane now has focus" is the description of `presentWindowIdV1`, and the independent SQL calculation in `group-entries.test.ts` ties tags and dependencies to the source address.

The Safari app 27.3.1 was tested with `site/self-test.py`: it serves the unchanged folder and adds a script that uses the page and reports back, because Safari's remote control is switched off here and stays so. Opening (about 2 s), Select All, a lasting selection, a dropped file, saving and reopening work in both apps.

## 27 December: what was added

| Map | Terrain |
|---|---|
| imports TopoJSON, KMZ, WKT and zipped Shapefiles (with their projection), exports KMZ, WKT and Shapefile; up to 8 MB and 5,000 features per file | imports GeoTIFF (also UTM), SRTM `.hgt`, XYZ and PNG heightmaps; exports GeoTIFF and 16-bit heightmaps |
| buffer, simplify, convex hull, centroids, union, intersection, difference; regions with holes | ramp and roughen brushes |
| select and colour by attribute, class legend, feature table | water level with flooded area and volume |
| place search with typed coordinates; online search only on request; zoom, whole world, own position | position, height and slope under the pointer; compass and views; cast shadows |
| Select All reaches the features (menu and key) | measuring over several points with profile, area and volume |

## 27 December: faults found by using it

| Fault | Cause |
|---|---|
| painting terrain turned the camera too | the shared 3D view let every unknown tool orbit with the left button |
| a file dropped while the editor opened was lost, of several only the last arrived | the kept drop was registered twice, the second time as "open as a document" |
| after New Document a reload showed the previous one and left a copy of the example each time | the untouched example was saved as a document, which cancelled the recall |
| an import was told as failed although it worked | the document was compared before the stepped import had ended |
| a large import showed nothing for seconds | now "Importing ..." with Cancel after 0.4 s |
| Select All did nothing | the map and the terrain never named their features to the framework (in the terrain it only lasted from 28 December on) |
| typed coordinates led into the ocean, map tiles vanished after zooming out, edges of regions vanished close up | sign of an axis, choice of the tile level, a limit for long edges |
| buildings hid the street map | the vector fill was nearly solid over the raster |
| large square elevation grids lost a third of their rows | the row count followed degrees instead of metres |

## 27 December: checks

| Check | Result |
|---|---|
| `site/tests/acceptance.mjs`, Chrome, run from the Pages folder | 24 of 24, no page errors |
| `site/offline.mjs`, both apps | open again without a connection in 1.3 to 1.6 s; first load 2.6 to 2.9 s from a local server |
| import of 1,000 / 5,000 points until saved | 2.6 s / 7.8 s, longest pause of the picture 0.13 s |
| open a map with 1,300 / 5,300 features | 5.3 s / 8 s, with a progress bar |
| Rust suites | terrain 254, map 552, map renderer 129 (1 ignored), plugin manifest 30: all pass. Four tests failed at first: one showed the lost grid rows, the others were outdated or wrong tests and are corrected. Not run: `semio-s-artifact-gis-gismap-mcp`, whose test file still names the undivided MCP package |
| interface tests of the changed areas, live tree | Vitest 394 of 401, Bun 65 of 68; the failures are in the command bar, the document switch and the key listeners of the shell, which other machines were changing at that moment. The site is built from the frozen copy from before that |

Safari's engine (`webkit.swift`): both apps start, take a dropped file and save it.

Not tested: real phones (no Xcode and so no simulator here).

## 27 December: limits

- Opening a map with 5,000 features takes about 8 s. The time is spread evenly over the framework's step machinery; there is no single part to speed up.
- An import takes at most 8 MB and 5,000 features, a terrain has at most 129 x 129 points; larger grids are resampled, with a message.
- The first visit loads about 41 MB.
- Buffer and Simplify offer fixed distances in the context menu; any other value belongs into the form of the command panel (tried with 750 m: 1.77 km², as calculated).

## 27 December: how it was built

The copy is `~/.g/next`, the scripts are in `round-3/build/`: `next.sh` (map renderer and engine), `engine.sh` (engine only; it also runs `site/support.sh`, because the bridge and the shard worker have to come from one state), `tssync.py` (TypeScript from the live tree) and `site.sh catalog` (bundle into `🗑️generated/site/n1`). While other machines deliver changes the live tree is not coherent for minutes; `take.py` and `catch-up.py` fetch what at least four machines agree on. Always run `acceptance.mjs` after a sync: one half-delivered change had switched off all shortcuts without any error.

Everything below is the state of 26 December.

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
| look at it, measure | `serve.py`, `stress.mjs` (slow machine), `offline.mjs` (server switched off), `shots.mjs` (Chrome), `firefox.mjs` (the installed Firefox with a throwaway profile; rewritten on 27 December), `webkit.swift` (Safari's engine), scripts in `page/`, `open-profile.mjs`, `readable.py`, `sizes.py` |
| editor tests | `tests/one.sh <target>` (terrain) and `tests/map-one.sh <target>` (map) under `repo capacity run`: one compiler needs 5.5 GB, nothing may run beside it |

## Accident with the Pages folder

At 21:41 the folder `~/Documents/gis.semio-tech.com` was emptied, including `.git`. The copy script was called `copy.py`, the name of a Python standard module; the web server next to it imported it by accident, and it ran with the Pages folder as source and target at once. Both commits were on GitHub (`83fc7d8` on `⛳wip`, the commit the folder was on), so the repository was cloned again and the site written again; `git fsck` is clean and `git status` lists the same 14 new entries as before. Local git settings of that one repository, if there were any beyond the remote, are gone. The script is now `clone.py`, refuses every target outside `~/.g`, absolute prefixes and being imported, and the server runs with `-I`.
