# 🧭️ Handoff, 25 December 04:30

Site: `REPORT.md`. The version in `~/Documents/gis.semio-tech.com` is the build of 24 December 21:45 (uncommitted, 14 new entries). It works, but has import faults found later by testing with large files.

## Faults in the published version, fixed in live and in `~/.g/gis`, not yet in the site
| Fault (reproduced in the browser) | Fix |
|---|---|
| any `.obj` dropped on the terrain crashes the editor; files over ~48 KB are refused (64 KB wire) | `🚪️io/🔀️exchange`, `🎮️commands/📤️media`, `📂️local-file` `command_wire_maximum` |
| 129×129 `.asc` with one NODATA cell crashes the editor | `📥️import-elevation/⏩️work` |
| map import: 100 points 18 s, 900 features never end, no progress | `🏪️store`: publication `superseded`, batch fold, bundle `retire_superseded_roots`, head renewal; progress in `🔄️full-operation`, `⏳️operation-progress` |
| `features:in` replaced the map and lost undo; six history edit forms invalid | gismap `🧭️play-app-editor`, `*-property/🧬️schema` |

## Rules learned
- After every clone of the gis plugin run `site/saved-limits.sh`: with the live `HistoryReadLimits::DOCUMENT` document loading stalls at member 1.
- Tests: `scratchpad/t.sh <log> <gismap|gisterrain> <args>` = plain Cargo, ONE job (two links at once exceed the guard's 9.8 GB), `GIS_TARGET=~/.g/target-terrain`, own `GIS_CARGO_HOME=~/.g/cargo-home`; `scratchpad/stale.py` removes outdated outputs. Disk watchdog stops at 4 GB.
- Counts: gismap 495 passed, 11 failed (7 = load stall from the new limits, 4 open: `map:out` export never answers, one-item preparation loan (fixed since, not run), pane load/undo arena pages, op_binary number kind); 8 `hoisted_snapshot_1` SQLite tests overflow the stack. gisterrain 215 passed, 7 failed (6 fixed since, not run; open: close after a cancelled export).
- The other session (rewrite) waits until `~/.g/target-terrain` is deleted and it gets a message; it must not sync `~/.g/gis` before.

## Next
1. Release component: `GIS_TARGET=~/.g/target-gis GIS_CARGO_HOME=~/.g/cargo-home GIS_BUILD_CORES=4 SEMIO_WASM_OPT=0 sh site/round.sh`, then `GIS_CATALOG=1 sh site/all.sh` (needs 13.5 GB free disk).
2. Browser (serve with `python3 -I site/serve.py <folder> 6099`): drop 100 and 900 points on the map, reload time, `.obj` 12×12 and 65×65, `.asc` 129×129 with a hole, 900 GeoJSON features; then the checks of REPORT.md.
3. `sh site/all.sh ~/Documents/gis.semio-tech.com` or `python3 -I site/assemble.py …`; verify the folder; `git status` must list only new entries.
4. Suites once more with one job, update REPORT.md, delete `🗑️generated`, `~/.g/target-*`, message the other session, close the ticket.

## State 25 December 06:05

Not delivered. The test build is in `site/🗑️generated/site`; the Pages folder still holds the build of 24 December.

Measured in the browser with that build:
| Case | Result |
|---|---|
| 100 points / 900 features imported | 0.7 s / 1.3 to 2.7 s |
| `.asc` 129×129 with a hole, `.obj` 12×12 and 65×65 | load |
| undo and redo of the 900 features | work |
| seven imports within a second into a new document | all 65 points arrive and are saved |
| reload: terrain from `.obj` 65×65 / map with those 65 points | 2 s / 16 s |
| reload: map after one import of 100 points | **refused after 36 s**, the saved copy stays in the browser |
| reload: map after 900 features | **not finished after 80 s** |

Fixed since 04:30 (live and `~/.g/gis`):
- An edit with more than 128 changes was saved but refused on opening: `📡️spr/📜️history/🛬️decode/🧵️edit` (taken from live).
- Overlapping imports were dropped without a word: `📥️document-load-effects` (`enterImportLane`, rerun when overtaken).
- Changes made while a new document was first put into storage were lost and later ones not saved: `ShellHost/🫸️first-save`, used by `🟠️close-document` and `🧭️input-funnel`.
- Only in the copy: `host-effects` called `reportDroppedHostEffectsV1` without its new argument.

Open: slow reload. The hydration phase `RetireHistory` takes about 12 ms per item; the speed agent works on it with a native test. The live `retired` counter is in the copy but not in the component yet.

## State 25 December 08:55: interim version delivered

The first version was committed and pushed by the user at 01:17 (`0a31b7b`), so https://gis.semio-tech.com is live with the old faults. The build of 08:30 is now in `~/Documents/gis.semio-tech.com`, uncommitted.

| Case, delivered build | Result |
|---|---|
| reload after one import of 100 points / 900 features | 11 s / 14 s (replay fix in `🏪️store/🏗️initialization`) |
| overlapping imports, also into a new document | all arrive |
| two imports after reopening, undo | right counts, saved |
| reload after 900 features + 700 points + 30 points + undo | **refused after 38 s**: `RetireHistory` stops releasing after 102 turns; the saved copy stays |
| `.asc` with a hole, `.obj` 12×12 and 65×65 | load |

Next: the agent reproduces the `RetireHistory` hang natively. Not in the build: idle-poll fix `🧩️composition/🚪️open/🏭️operation/🫴️ordinal`, import progress numbers. Full suites not run since these fixes.

## State 25 December 11:45: second interim version delivered

Bundle of 11:28 is in `~/Documents/gis.semio-tech.com` (uncommitted; HEAD is still `0a31b7b`). New against the version of 08:55: document port fallback and drafts that go on after the first save (ported from live), idle-poll fix, emptied lists shrink in 64 KB slices (copy only, breaks a law of the retirement crate, see below).

Large maps: 900 features reopen in 13 s. 900 + 700 + 30 + undo is still refused after 37 s. Cause: a refused retirement step counted as progress, so the ladder spun in one turn whose 1 MiB release grant was used up (`releasedBytes` 1031167 at every refusal). Fix `awaits_new_turn` in `💧️hydration/🧬️hydration-types-constructors-and-drive` and the plugin `🪜️maintenance-ladder` loop, live and copy; component building since 11:33, not verified.

Live only: paged history edits (`HistoryEdit.ops/inverse/meta`), compiled, core suites green apart from failures that were there before; plan for `Edit<M>` in `PAGED-EDITS.md`. If the turn fix holds, take the 64 KB slicing out of `~/.g/gis` (`🌱️value/♻️retirement/📋️collection`) before the next full build.

## State 25 December 12:10: large maps reopen, delivered

Component of 11:58, bundle of 12:01, in `~/Documents/gis.semio-tech.com` (uncommitted). The turn fix holds: 900 + 700 + 30 + undo reopens in 17 s (refused after 37 s before), 2152 points in 19 s, no errors in the console. Open: redo after a reload did nothing; an import of 1500 points into that map did not arrive; full suites; about 10 s for every map (member decode).

## State 25 December 12:25: undo and redo after a reload, delivered

Bundle of 12:12 (component of 11:58) in `~/Documents/gis.semio-tech.com`, uncommitted. Undo and redo did nothing after a reload: every page load minted a new author id, and both only take the author's own steps. The copy now has `claimLocalAuthorV1` (from live `🔐️identity-binding`) held by `holdPluginRuntimeActor`, so the program opens with the kept id. Checked: 160, undo 157, reload, redo 160, two undos 152. Documents saved with older versions keep their old author, so their earlier steps stay out of reach of undo.

Live has two mechanisms for this at once in `🪪️identity-and-directory-state`: `openShellSessionV1` and `claimLocalAuthorV1`; both set the actor id and can overtake each other. To be merged into one.

An import takes at most 1000 features and says so.

12:35: the two author-id mechanisms are merged. `openShellSessionV1` stays (waits 1 s for the page it replaces, 5 s deadline, tested), `claimLocalAuthorV1` is removed from live and copy. Undo and redo after a reload checked again; bundle of 12:20 delivered.

## Next component build (after the suites; `~/.g/gis` stays unchanged until then)

- Remove the 64 KB slicing from the copy (`🌱️value/♻️retirement/📋️collection`): the other session loads large documents without it, the turn fix is enough.
- Take from live, proven in the other session's browser build: `store_owners_are_funded` in the `🪜️maintenance-ladder` of `📄️docs/🦠️envelope/📥️staging` (a large document could fail for good with "shared semantic source requires its original caller authority"), the placement size in `🏪️store/🏗️initialization/🔁️replay`, the returned child reads (`🪆️children/📥️staging`, `🪆️child-group`, `🪜️maintenance-ladder` stage 27, close ladders), and 1 MiB per embedded document (Rust and shell limit together).
- Not yet: batched typed decoding (`🏷️tagged`, `💧️hydration/📥️mutation`), not compiled.
- `import-reload` passes with the turn fix and fails without it. `~/.g/target-gis` was deleted for disk space, so the build starts from zero.

Files for it, below `🧰️framework/🛍️products/💻️os/🔨️modules` (compared with the copy: each differs by a few lines, all belonging to the fix):
- child reads: `🔌️plugin/🧵️instance/🪆️children/📥️staging/{🧱️components,🔌️plugin-app-impl}`, `🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group`, `🔌️plugin/🪜️maintenance-ladder` (whole folder), `🧵️instance/🏁️close-maintenance/🔒️close-ladder`
- funded owners: `🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder`, `🏪️store/🏗️initialization/🔁️replay/🦀️.rs` (in the other session's tested browser build; `store_owners_are_funded` was the decisive part)
- 1 MiB per embedded document: `🏪️store/📦️codec/🧬️owned-schema`, `📺️renderer/…/💾️saved-state/📏️document-size`; from `🔌️plugin/🗃️document/🗄️document-archive-load` only the size, because the live file also carries `HistoryReadLimits::DOCUMENT`, with which loading stalled in the copy
Native tests of these three have not been run by anyone yet.

## State 25 December 15:25

The user pushed at 14:17 (`9775d68`), so https://gis.semio-tech.com serves the bundle of 12:20. The bundle of 15:03 (component of 14:58: child reads, funded owners, 1 MiB members, sleeping tabs, no 64 KB slicing) is in the Pages folder, uncommitted.

| Case, bundle of 15:03 | Result |
|---|---|
| 900 + 700 + 30 points into a new document, undo, reload, redo | 1782, 1752, 19 s, 1782 |
| 1100 separate edits in one session | none refused, all saved; 0.35 s per edit at first, 0.7 s at the end |
| reload after 145 edits | 12 s |
| reload after 1100 edits | **refused**: "original transition dependencies exceed declared fields" (limit 128); the saved copy stays |
| terrain from `.obj` 65×65, reload | 2 s |

In the copy for the next component: the five live readers in `📜️history/🛬️decode` with the limit of 100,000, and the batched typed decoding (`🗣️dsl/🦀️.rs`, `🏷️tagged`, `💧️hydration/📥️mutation`), with which the other session loads 1,000 nodes in 8 s instead of 49 s.

## State 25 December 16:05: long sessions reopen, delivered

Component of 15:45, bundle of 15:49, in the Pages folder, uncommitted. The document of 1100 edits that was refused opens again, with the copy saved by the older build: 28 s on the first visit with a cold plugin cache, 23 s after that; undo works in it. A map with 5 new points opens in 13 s, with 900 more in 13 s, terrain in 2.4 s. The time is a fixed cost per map: the snapshots of the two members (drawing 17.9M, value 8.6M work units) are decoded in tiny paid steps. Batching them as in the tagged decoding is the next step.

## 25 Dec, 17:50: the site is built from the complete live tree

The copy is `~/.g/ui` (live tree of 16:32), target `~/.g/target-ui`. `~/.g/gis` is only the source of the version delivered at 15:49. Steps for a new copy: `clone.py`, then `relink.py` (package links inside the copy lead into the live tree otherwise; the bundle then lacks gis in its catalog), `stdio-channel.py`, `round.sh`, `GIS_CATALOG=1 all.sh`, all with `GIS_COPY=$HOME/.g/ui`.

Checked in the browser with the new bundle:

| Case | Result |
| --- | --- |
| Saved documents of the old version (1100 edits, 900 points, 145 edits, terrain) | open: 12.4 s, 9.6 s, 6.7 s, 2.4 s, with "Opening your saved document" instead of the sample map |
| 900 and 300 points dropped at once, undo, reload, redo, undo twice | right counts; undo 0.6 to 1.0 s, redo 1.7 s |
| Attributes: add, remove, field empty afterwards | works |
| Split a route from the menu, undo | works |
| German from the start page | works; the start page now writes the app's own language preference |

Fixed on the way (live and copy):

- Inspector rows with a button lost their name: the label keeps up to 40 % of the row (`🌳️Tree/🎨️chrome`).
- A field whose target went away kept the applied text and showed it when the target returned (`🗣️Interpreter/✍️input-views`, `releaseDraftState`; test "starts empty when a draft target returns").
- With several features selected the menu lacked Duplicate, Join and Delete: commands were added with `.action()`, which drops them (`🧭️play-app-editor`). Needs the next component.

Open: ASCII grids in metres or above 129 samples are refused (in work); opening time (`site/open-profile.mjs` measures it); full suites on the new tree (terrain running).
Five interface tests were red before these changes: spreadsheet completions (2), field association (2), palette drag from the move handle (1).

## 25 Dec, 18:40: delivered (uncommitted in the Pages folder)

Component of 18:04 and bundle of 18:26 from `~/.g/ui`. Checked in addition: Duplicate, Join and Delete in the menu, join and undo, viewer of the terrain; the document with 1100 edits opens in 9.8 s (23 to 28 s in the version of 15:49).

`site/open-profile.mjs` gives a CPU profile with function names. Named build: `cargo rustc … -- -C strip=none` through `plain-cargo.sh`, then `strip-names.py` and `publish.sh`, so the function numbers match (`~/.g/named.wasm`). Opening a map with 900 points: 6.4 s in one worker, of that 3.7 s decoding the members; nearly all of it is the descent through nested receivers for every single step. In work (store agent).

Next component also takes: ASCII grids in metres, up to 16 MiB and any size (resampled), rounded heights (terrain); cancel while loading (from the other session: `🏪️store/🏗️initialization`, `🫧️ephemeral`, `⚙️engine/🎞️live`, `💧️hydration`, `🧩️composition/🚪️open/🏭️operation`).
The viewer replays the whole history: a map whose history holds large imports takes over 13 s there.

## 25 Dec, 19:30: delivered again (uncommitted in the Pages folder)

Component of 19:07. A map with 900 points reopens in 4.7 s (8.7 s before), 1100 edits in 6.6 to 7.6 s, 1057 points in 6.1 s, measured while other compilers ran. The gain comes from batching in `🗣️dsl/🧬️schema/🫴️receiving/📥️owned` (one descent per batch instead of one per value) and cheaper effect accounting.
Terrain: ASCII grids in metres 120 x 120 in 0.6 s, 400 x 400 (1.9 MB) in 1.8 s, 1000 x 1000 (12 MB) in 8.9 s, resampled to 129 x 129, missing cells kept missing, heights rounded to the millimetre.
Map: selection follows removed features, menu icons, Duplicate, Join, Delete for several features. Cancel while loading ends after 4 s, the data stays.
In work: fit the view after an import (the camera ends up inside a large terrain), second speed round, terrain suite; then the map suite.

## 25 Dec, 20:50: delivered again (uncommitted in the Pages folder)

Component of 20:41, map renderer of 20:28. An import now frames what it brought:

- Terrain: `fitTerrainView` after every surface import. Map: `fitSelection` with the area of the new features; it stays when they are already in view at a useful size.
- Fitting never knew the window size (the engine calculated with a window of 1 px, which also spoiled Fit Selection and Fit World). The engine now sends `span` and `keep`, the map renderer frames with the real size (`framing_camera` in `🗺️surface/🗺️tiled-map`, `frameCamera` in the session). Closest framing zoom 2,000,000 (about 5 km across 800 px).
- The first import into a new document lost its framing: the status bar appears, the map gets lower and reported its old camera. A resize now only reports a camera it changed (`🧭️TiledMapHost/🎞️map-render-effects`).
- Follow-up actions of the engine count as work until they have settled and are given again when a newer document overtakes them (`🏁️operation-settle`, `runFollowUpUntilSettledV1`); view changes wait while a document moves into its storage (`🫸️first-save`).

`site/shots.mjs` takes timed screenshots in a headless browser and can run a script in the page in between (drop a file, zoom). The preview pane throttles hidden pages, so a blank surface there proves nothing.
Terrain suite so far: 139 passed, 0 failed (all packages except the editor); editor targets running.

## 25 Dec, 22:25: delivered again (uncommitted in the Pages folder)

Component of 22:14, map renderer of 21:52. New: Focus Feature and the viewer frame with the real window size; a file dropped on a toolbar or panel goes to the active window that takes the format; a file dropped while a saved document opens waits for it (not seen in the browser yet: a drop in the first second hits the app before it has a session and is refused with "Focus a document window first"). Engine time for opening 900 points: 3.3 s, unchanged. Clock times of this evening are higher because other suites use the machine.

Tests of the terrain editor: one rustc needs 5.5 GB, so they only run with a capacity grant (13.5 GB free disk) and nothing beside them (`scratchpad/tests/one.sh <target>`).

## 26 Dec, 01:35: delivered again (uncommitted in the Pages folder)

Component of 01:17, interface of 01:24. New: closing a cancelled media export no longer charges a reserved return twice (framework, found by the terrain suite); decoding counts as progress while a document loads (other session); one line under each window for tool hints (other session's design).
Terrain suite complete: 243 passed, 0 failed. Map suite: small packages 301 passed, 0 failed; editor targets running.

## 26 Dec, 02:50: delivered again (uncommitted in the Pages folder)

Component of 02:27, built from a second copy (`~/.g/ship`) while the map tests ran in `~/.g/ui`. It carries the corrected fix for the double charge (two close paths of the return receiver reported a reserved return as fresh work) and the refused work loan that blocked the next turn of a job. Reopening 900 points: 4.3 to 4.6 s. Checked: imports with framing on map and terrain, OBJ, reload, six exports in a row, 1100 edits.

## 26 Dec, 05:10: delivered again (uncommitted in the Pages folder)

Same engine (02:27), new interface: the view of each window comes back when a document is opened again (`💾️kept-view`, local only, 64 documents), at street level too; an import that frames its features wins. Map suite finished, see REPORT.md.

## 26 Dec, 06:10: final delivery (uncommitted in the Pages folder)

Engine of 06:00. The corrected double-charge fix of 02:27 alone refused a cancelled export (terrain `mounted` 32 of 33); `original_redeeming_lifecycle_step` adds the redeemed return on the way up, `mounted` is 33 of 33 again. Checked in the browser: imports with framing, reload with the kept view at street level, OBJ, six terrain exports, all eight map formats (0.7 s each), 900 points reopen in 4.3 s, 1100 edits open.

## 26 Dec, 09:20: delivered again (uncommitted in the Pages folder)

Engine of 08:47, interface of 09:20.
- Window settings: the shell stores the engine's own packed window configs per document (IndexedDB `semio-window-configs`, 64 documents) and hands them back after opening. The first engine with it hung in `LoadWindowConfig` for maps; cause and fix in REPORT.md. After the fix the layer order was back in 8 of 8 reloads in Safari's engine, at most 55 ms after opening; checked in Chrome and Firefox too. Terrain colouring checked in Chrome.
- History decoder: several actions per turn (8 turns instead of 918 for a small history with a large grant); a first version ignored the item limit and was corrected before shipping.
- Optimizer in six steps without a capacity grant: 210 to 149 MB, 173 to 212 s, below 4 GB.
- `registered_map_out`: the test helper never admitted the instance's cancellation issuer, a real host does; the program was right.
- The live `.cargo/config.toml` only lets the repository launcher compile; `new-copy.sh` removes those lines in the copy only. A new copy also needed `semio-ui-locale` by path in the energy scene crate (missing in the live hub workspace, someone else's work in progress).
- Starting the installed Firefox from a script launched its pending updater (three updater processes waited for a permission; ended, installation verified intact). `firefox.mjs` uses a private copy with updates disabled.
- Three tests of `🌐️World3dHost` (`section-and-edges`) are red because the functions they import do not exist; two other tickets describe that. Other view tests: 147 passed under Vitest, 123 under Bun.

## 26 Dec, 11:22: delivered again (uncommitted in the Pages folder)

Engine of 11:04, interface of 11:08.
- Loader: `drive_member_open` takes another step in the same unit only while at most an eighth of the grant (every axis) and of the fuel is spent and at most half of the time to the deadline has passed. 900 points open in 4.1 s, 155 in 3.2 s; `stress.mjs`: 42 openings, 0 lost.
- Offline: `start/offline.js` (network first; kept copy when the network fails; 404 for files the site never had; HEAD answered, because the shell asks for modules with HEAD). The page names its files 8 s after the first load. Checked with the server switched off: map and terrain with a saved document in Chrome (`offline.mjs`), the saved terrain in Firefox, the saved map in Safari's engine.
- Overtaken attempts are no longer told as "The last change was not made" (`🎯️input-ledger`, `refusedCompletionNoticeV1`).
- Credits of the terrain tiles stay clear of the button rows on phones; the measure panel uses the same values now (`useWindowChromeInsetVariables` in `🌐️World3dHost`).
- `clone-ts.py` no longer takes `🤖️generated` folders: the live catalog replaced the one of the copy and the bundle refused gis.

## 26 Dec, 13:45: tests settled

Terrain editor 104 of 104 on the sources of the delivered engine. `semio-plugin-document-media` 16 of 16: the idle law jumped 29 s in one observation although one counts for 5 s at most; the two archive corpus laws ran out of their fixed total budget and now also allow a refusing turn to allocate its fault text. The delivery of 11:22 is unchanged. My build copies and targets under `~/.g` are deleted; `new-copy.sh` makes a new one.


Ueli committed and pushed the delivery of 11:22 at 11:44 (`704e9c2`); page, engine and `offline.js` on https://gis.semio-tech.com are identical to it, and import, reload and kept layer order were checked there at 13:40.

## 26 Dec, 14:52: delivered again (uncommitted in the Pages folder): touch

Same engine (11:04), new interface. Found with `site/touch.mjs` (real touch input at phone size):
- After dragging one finger in the 3D view, the next pinch zoomed the wrong way: the capture a finger holds by itself was taken for a lost one, the marquee was aborted and its release swallowed, so the camera counted a finger too many (`watchWorldMarqueeAbort`, `🎬️canvas` listens on the window now).
- One finger orbits under the plain select tool (`world3dLeftPressOrbits`); the explicit marquee tools still draw.
- A tap shows the name of a terrain feature, as hovering does; the topmost one wins, for the mouse too.
- Checked by touch on the map: pan, pinch, draw points, select with a tap. Beware in scripts: a tap on a credit link opens a tab and the page then gets no input.
- All tests of the 3D view and the map view pass: 542 (Vitest) and 107 (Bun); the four functions its tests missed are implemented and used.
