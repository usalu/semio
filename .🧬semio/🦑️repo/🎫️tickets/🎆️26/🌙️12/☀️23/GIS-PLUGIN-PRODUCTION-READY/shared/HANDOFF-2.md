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
