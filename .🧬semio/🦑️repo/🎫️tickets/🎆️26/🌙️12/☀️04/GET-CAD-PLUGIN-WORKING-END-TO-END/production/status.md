# 🧭️ CAD production status, 2026-12-24 (state at 09:05)

Everything below names how it was seen: **browser** (driven by hand in the running editor), **test** (executed), **read** (only by reading).

## Run it
`production/boot-live.sh` builds and serves the live tree natively: `cargo cad` (22 to 47 min), `modules cad`, `catalog`, `serve` (http://127.0.0.1:6020). Heavy steps through `production/granted.sh <MB> <cpu> …` (capacity grant, or native fallback when the fleet share hangs). `SEMIO_NATIVE_TRANSPILE_BIN=~/.sbc/tools/semio-native-transpile` when the cache collector removed the tool. Own folders: `~/.sbc` (frozen sources, targets), scratchpad `ct` (native check and test target).

## Works (browser)
Four linked windows, House example, grouped Actions panel with 94 tools, search line, box and cone with live preview, values, area and volume, three fast clicks, commit by click, camera stays, select, undo and redo of one object, dimension edit in the inspection, display modes, X-ray, section with caps, edge hover, readable notices, step prompt, fillet prompt.

Seen with the last guest build (08:52): first start with empty storage opens House; box drawn; **page reloaded, the box is there**; fillet of a solid edge started from the search line, edge picked, radius with live preview, largest radius and volume, applied, undone and redone.

## Open, most important first
1. 15 native test failures of 399 executed (`compile-tests.md`, 08:35); the driver fixes the product ones (Demo example does not parse, first step of cone and shell, direction of an extruded wire, STEP names, one label, repeated point). These fixes are NOT in the served guest unless they were copied before 08:45.
2. Creating an object without any connected backbone (`a_commit_made_offline_…`): test setup or product not settled. In the browser a backbone was always connected.
3. After a reload undo stops at the reopened state: a box drawn before the reload cannot be undone. Decide whether history shall survive a reload.
4. Start takes 8 s with a warm cache and up to 30 s right after a build (prototype build, 352 MB guest, busy machine). No release build was made or measured.
5. Not executed: BREP kernel tests, whole-editor suites, repeat run of `backbone_commits` after the redo and reopen fixes, IfcOpenShell and OpenCASCADE checks of our exports.
6. Not seen in the browser: most of the 94 tools (box, cone and fillet were), layers, annotations, construction planes, clipboard, import and export, light theme, German, two real users.
7. The four extensions compile natively, no wasm was built; the app runs without them.
8. Missing: PDF export, surface extend, sub-object picking in the wgpu viewport, sync of nested changes made by time travel. A nested change that fails on a receiver leaves the parent edit applied (reported and retried).
9. Another machine (g1-m20) is publishing a feature in halves: missing files were fetched with `fetch-lost.py`; if the page breaks again run `boot-live.sh imports` and `missing-imports.py`.

## Reports
`audit-*.md` (morning state), `landing.md`, `tools.md`, `layers.md`, `annotations-planes.md`, `window-commands.md`, `ux.md`, `ux-2.md`, `speed.md`, `io.md`, `viewport-snaps.md`, `typescript.md`, `review-store.md`, `review-geometry.md`, `lost-files.md` (180 files another machine never published), `boot-live.md`, `compile-tests.md`.

## Guards
`check-reverted.py <frozen>` (files a sync set back), `check-module-paths.py`, `check-workspace-inheritance.ts`, `check-seams.py`, `fetch-lost.py`, `check-cad-readme-tools.py`, `repo limits`.

## Order of the user, 09:04: static site
"Finish cad end to end and return a build under `/Users/ueli/Documents/cad.semio-tech.com` that I can commit and deploy from the branch", served at `cad.semio-tech.com` (GitHub Pages, repo `usalu/cad.semio-tech.com`, branch `⛳wip`, holds `CNAME`, `README.md`). The user commits and pushes; we never commit there. Keep `CNAME`, `README.md`, `.git`.
Facts: guest module 352 MB, gzip 68 MB; Pages: 100 MB per file, no custom headers. Precedent: `static-site-1224.md` of ticket 26/12/14 GET-XLSX (packer `browser-bundle/distribution/packed`, `distribution script … site <folder> github-pages`, both newer on g1-m20). Owner: agent a95cf3afe453e6d10. Then: rebuild the guest with the driver's last fixes, publish again, test the folder with a plain static server.

## Site, state 17:52
Deployable version in `~/Documents/cad.semio-tech.com` (1523 files, 106 MB; copy in `~/.sbc/site-good`), built by `site-release.sh` from `~/.sbc/w` (clone of the frozen tree of 09:18, NOT the live tree: the live shell is mid-change on several machines and refuses every input there: "Cannot read properties of undefined (reading 'current')"). Release guest of 09:37. Tested with a plain static server and empty storage: usable after 3.6 s, box drawn, saved, there after a reload, no failed request, no console error.
Left out on purpose (`SITE_WITHOUT`, `SITE_WITHOUT_PACKAGES`): graph, spatial-session, flow engines.
Next version needs a new guest from `~/.sbc/s` with: boolean box minus sphere, random loss of a created object, export rows per format, smoother curved display, then `cargo cad` (GUEST_MODE=release, no REFREEZE) and `site-release.sh`.
Seen but open: undo stops at the state after a reload; the first click on a panel button right after selecting was swallowed once.
## 19:50 published site-v3 (guest 19:01, input order, booleans, 12 export rows, SVG, panel). Known: importing files with several objects stops the plugin (fix in ~/.sbc/s, guest building).

## 23:50 site-v6 (guest = ~/.sbc/s + id fix, page of 23:20): NOT publishable
Works: draw after reload (25/25, 20/20 boxes with undo and redo), 150 edits without a lost one, undo+redo about 0.4 s.
Defects: (1) DATA NOT READABLE after about 128 edits: reload after 150 edits shows the start document, no message; reader limit 128 in five history decoders (a61a proves and applies). (2) Shape window limit 4,097 items: reached after about 20 boxes and 2 spheres (finer tessellation, inline meshes): needs a57's step 1. (3) object appears 1.3 to 1.5 s after the last click in a document of 65 to 165 objects. (4) JS heap 115, 189, 454 MB after 50, 100, 150 edits. (5) reopen with 65 objects 12.7 s.
Next guest: ~/.sbc/s + five decoder limits + a57 step 1. NOT: other files of af25 and a96 (a box is lost after reopen natively).

## 25 Dec 01:55 site-v8 published into the folder (guest 01:15: id fix + 5 reader limits + packed scene; page with load safety)
300 edits: about 1.1 s per object from 50 to 300 edits, JS heap 82 to 195 MB, 3 of 300 draws lost. Reopened whole after 100 (13 s), 150 (21 s), 200 (21 s). After 300 (312 objects) refused: member envelope 262,144 bytes, about 1 KB per box in one pane model member, measured by a6d: bites at about 205 edits (320,518 B at 250, 510,485 B at 400); the panel offers the backup, the stored bytes stay (af25: 03-member-envelope.patch).
Phases after a reload (v7, same guest) of 20: box 20, sphere 19, difference 19, delete 20 (redo 0!), import 20.
Next: member envelope, redo of delete, search line Enter, loading speed (a96), 5,000 limits (02 patch).

# HANDOFF 25 Dec 02:22 (read this first)
User orders: (1) goal: CAD production-ready; (2) static site in `/Users/ueli/Documents/cad.semio-tech.com`, the USER commits and pushes (branch `⛳wip`), we never do. State there: site-v8, not committed by the user at 02:10. Told the user: fine for a trial, not for a public launch, keep below 200 edits per document.
How to build: guest source `~/.sbc/s` (frozen 09:18 + chosen fixes, NEVER refreeze: the live tree does not compile), page source `~/.sbc/w`, build state `~/.sbc/i`, engines/fonts/transpiler `~/.sbc/tools`. `S/guest9.sh` = guest (GUEST_MODE=release boot-live.sh cargo cad) + site into `~/.sbc/site-v9`, retries on lack of memory. Publish: `SITE_TREE=~/.sbc/w SITE_STAGE=~/.sbc/site-vN publish-site.sh publish`. Fallback copy of what is published: `~/.sbc/site-good` (= v8).
Tests in real Chrome: `long-session-run.mjs <url> <edits> <reopen,…>`, `after-reload-phases-run.mjs <url> 20 3` (15 min), `after-reopen-run.mjs <url> 10 3`, `input-order-run.mjs`. Serve with `python3 -I -m http.server <port> -d <folder>`.
In guest v9 (building): id fix, 5 reader limits, 01 packed scene, 03 + 04 member envelope 64 MiB. Next patches: 05 dictionary, 02 limits 5000 (after loading is fast).
NOT in any guest: af25's safety check / damaged history / one source, a96's load lane (one of them loses a box after reopen natively; a61a bisects).
Owners: a61a4575d9650d7e2 the only native test target (`~/.sbct`, one author at a time); af25dc1c6c47cdaf1 store limits (its context is nearly full: start a fresh agent with `long-session.md` for new store work); a96589f17c6c7ec91 loading speed (`open-speed.md`; about 100 ms per object, plan stages 1 to 3); a57f16826189d63b4 many objects (`many-objects.md`); a6d026a51b2c2ca5f page (`input-order.md`); acbf8c7c606b92e0a import/export (`io.md`).
Open defects: undo/redo of a delete after a reload (core, silent); search line Enter starts an outdated suggestion; about 1 of 100 fast draws lost; JSON import trap (copy counter overflow); STEP with 200 boxes to re-test with the packed scene; opening 13 s at 115 objects; refused inserts reach the page without a fault; 21 editor suite failures not yet sorted; `cad_mounted_runtime` cannot be built here.
Acceptance for v9 before publishing: a6d's saved sessions of 250 and 400 edits open whole; long session 500 with reopen at 150, 300, 500; phases 20.
At the end: 01 update README limits, delete `🗑️generated`, free `~/.sbc*`, ticket_close with files, wrap_up.
v10 = v9 + 05 + 06, function names kept (measuring only); to return to the v9 source: patch -R 06 then 05 in ~/.sbc/s

## 25 Dec 03:40 site-v9 published into the folder (guest: 01 + 03 + 04, 5 reader limits, id fix; page of 02:47)
Acceptance: 500 edits, 511 objects; reopened whole after 150 (18 s), 300 (33 s), 500 (63 s); 1.0 to 1.3 s per object; heap 106 to 255 MB; 4 of 500 draws lost ("startTool refused: completion-unconfirmed" once). Saved sessions of 250 and 400 edits (refused by v8) open whole. Phases of 20 after a reload: box 20, sphere 18 (search line still started "surface" twice), difference 20, delete 20 with redo 0, import 20.
New: the guest reports linear memory 325 MB = 60 % of its 512 MB budget at 511 objects after a reopen: the next hard limit (perhaps 800 to 900 edits). Fallback copy: ~/.sbc/site-good = v9.
v10 (05+06): edits400 opens whole in 29 s (v9: 44 s). 09-guest-memory.patch ready (2 lines). v11 = v9 + 05 + 06? + 08 + 09.
v11 building 04:30 = v9 + 05 + 06 + 09 + 10-load-speed-2 (names stripped), page w. 08 (undone frontier) follows. The time-paced percent was rejected: it would climb during a stall.

## 25 Dec 05:00 DEFECT IN THE PUBLISHED v9
After opening a large saved document (150, 250, 400 edits) the first command takes more than 60 s and blocks input (undo; Shift+B starts nothing); small documents are fine. Cause: the first command re-folds the whole log. Cure: 08-undone-frontier.patch (green natively), in v11 = v9 + 05 + 06 + 08 + 09 + 10-load-speed-2, building since 05:00.
Acceptance of v11, new: `first-command-run.mjs` on copies of edits250 and edits400 (each command below 1 s), `undo-then-reload-run.mjs`, long session 500, phases 20, 200 and 500 box import.

## 25 Dec 06:00 v11 (v9 + 05 06 08 09 10) built, acceptance running (`S/accept11.txt`)
edits250 opens in 14 to 24 s (v9 36 s). After opening: draw 1.6 s, 1.1 s, undo and redo of new steps 0.3 to 0.6 s. No hang any more. Undo of a step from BEFORE the reload does nothing, without a notice (240 s waited): either the history has to be undoable across a reload or say so.

## 25 Dec site-v11 PUBLISHED into the folder (guest v9 + 05 06 08 09 10; fallback ~/.sbc/site-good)
Acceptance: 500 edits, 515 objects, 0 lost, no message; reopened whole after 150 (10 s), 300 (17 s), 500 (23 s; v9 63 s); 1.1 to 1.3 s per object; undo+redo 0.4 to 0.9 s. Phases of 20 after a reload: box, sphere, difference, import 20/20 with undo and redo; delete 20 with undo 20, redo 0. Undo before the reload, then drawing: fine.
Open: redo of a delete and undo of a step from before the reload do nothing in the BROWSER, also with 4 boxes, but pass natively (a61a): so the page or its history state; a6d. edit-phases-run.mjs not yet reported.

## 25 Dec: guest v12 building = v11 + 11 13 14 15 16 17 (all applied to ~/.sbc/s; cargo check --tests clean by a61a; laws not all run)
Edit table of v11 (a6d, edit-phases-run.mjs): WORK gumball move and rotate, tool scale, typed move, layer, hide, lock, fillet, chamfer, duplicate, delete menu, arrays. NOTHING HAPPENS: inspector width/position/label/colour, delete key, copy-paste, group/ungroup, marquee, gumball scale handles, arrow keys. 15 = guest side (acbf), marquee/scale handles/arrow keys = page (a6d, ~/.sbc/w).
Undo across a reload: page (new actor id per load), fixed in w. Redo of a delete: 16.
Acceptance of v12: first the edit table with reload, paste between two windows and after a reload, then S/accept11.sh with the new port.

## 25 Dec 09:45 site-v12 built (~/.sbc/site-v12, port 8785), NOT published
Edit table (S/edit-v12.txt), before a reload: all inspector fields (Enter, blur, German comma), paste to Building, move, rotate, tool scale, arrows, typed move, layer, hide, lock, fillet, chamfer, duplicate, copy-paste, delete key and menu, arrays work with undo and redo. Open: group/ungroup ("Unknown: group"; ungroup-three is a false pass), inspector colour, menu hide/lock (submenu hover timeout), marquee-move; gumball scale handles are off by design. With a6d.
Next: S/accept12.sh starts after the table. Next guest: 18, 19 (JSON import spin; both uncompiled).

## 25 Dec: site-v12 will NOT ship; guest v13 building = v12 + 18 19 20 21 + escape binding
v12 holds the first version of 16, which breaks redo of a step undone before a reload (20 corrects it), and lost CAD's `escape` -> `engagementAbort` binding (restored by hand in ~/.sbc/s app-manifest). 19 = JSON import, producer tests pass, not seen in a browser.
~/.sbct/s (tested tree) and ~/.sbc/s differ only in tests, fixtures, Cargo.lock and debug counters, plus the escape line and 21.
v12 edit table, before a reload: all inspector fields, paste to Building, move, rotate, tool scale, arrows, typed move, layer, hide, lock, fillet, chamfer, duplicate, copy-paste, delete, arrays fine. Open, with a6d: group/ungroup ("Unknown: group"; ungroup-three is a false pass), inspector colour, menu hide/lock, marquee-move.
Acceptance of v13: port 8786, edit-phases-run.mjs with reload, JSON import, Escape during a tool, undo -> reload -> redo, then S/accept13.sh.

## 25 Dec: remaining native tests -> agent a3ba57b90dc531cea (a61a and acbf contexts are nearly full); patches from 22 on
Decisions: open meshes stay importable as a surface, with a notice instead of a refusal; "Export Selected" with nothing selected refuses with a notice; Escape ends the running tool, otherwise clears the selection. The gumball sends once, at release (checked by the agent); streamed ticks over child content are a framework fault, not visible in CAD today.

## 25 Dec 10:20: Group crashes the guest (v12, v13); v13 is a TEST version only
Cmd+G and the menu: "child emission preparation dropped before its exact typed owners ... retired" (likely the mix of child edits and artifact mutations in one emit). Fix = patch 22 by a3ba57b90dc531cea; v14 ships with it. Found by a6d: inspector colour was the page (fixed in ~/.sbc/w); menu hide/lock and marquee were the test; the window search takes only tool words, not commands (guest gap); a click on a group member selects only that member (guest gap).
v13's first build attempt stopped itself at < 12 GB free disk, second attempt running.

## 25 Dec 10:45: guest v14 building = v13 + 22 (group crash); candidate for the folder
Cause of the crash: group and ungroup checked `emit.child_emits`, which is always empty (the edits are `child_preparations`), always refused and dropped the unpublished emit, which asserts. NOT the mix of child and parent edits, as assumed above. 22 also lets a dropped unpublished child emission retire itself, so a refused command cannot stop the editor. Laws pass natively; not seen in a browser.
Export Selected has no data loss: the old law had nothing selected. Nothing selected now refuses with a notice.
Open: meaning of a group (click selects all, move, delete, duplicate, copy act on all), being sized by a3ba57b90dc531cea.
v13 (port 8786), short run: phases of 5 after a reload all fine incl. redo of a delete 5/5; undo, reload, undo, redo fine. a6d continues: JSON import, redo first after a reload, Escape, edit table, every action once.
v14 acceptance: port 8787, S/accept14.sh.

## 25 Dec 10:55: JSON import still crashes in v13 (and so in v14)
The editor's own export (house, 13.7 KB) imported: about 128 s silence, then "retained clone byte progress overflow", editor stopped. Patch 19 is in; its native tests pass but evidently do not drive the browser's route. New owner (fresh agent), patch 30. Not a regression: v11 has it too. Repro: json-import-run.mjs.

## 25 Dec 11:00: v13 browser results so far (a6d)
Redo as the first key after a reload: works. Escape ends a tool and drops typed inspector text: works; without a tool it does not clear the selection: open, patch 25. Redo with nothing to redo is silent: patch 25 (notice). Edit table with reload running, then every action once.
Plan for a3ba57b90dc531cea: 24 (copied group is a new group), open-mesh notice, 25, then 23 (click selects the group: framework, `Flat` domain with an optional table of closed groups proposed). a89847cf2ad7707a8: 30 (JSON import).

## 25 Dec 11:15: Escape clears the selection only halfway (v13, so also v14)
After Escape without a tool the panel shows no selection, the Shape window still does, and arrow keys still move the object. Clear Selection in the menu clears both. Guest fault, patch 25 (a3ba57b90dc531cea), with a check for other writers of only one copy. The second Escape closes the visible inspection panel: right.

## 25 Dec 11:50: v14 (port 8787) - grouping no longer crashes, but undo after it takes the wrong step
group-undo-run.mjs: group, move, undo x3: first undo splits the group step (node reference dangles), the move goes back only at the third. group/undo/redo alone is right. Patch 26, a3ba57b90dc531cea; also checks parent-only steps (layer, plane, annotation) mixed with drawing. v13 edit table after a reload 48/50 without the group rows (scale handles off by design, marquee = test framing). a6d: every action once, 48 of 247 done, no crash, nothing silent. S/accept14.sh running.

## 25 Dec 12:20 site-v14 PUBLISHED into the folder (not committed; fallback ~/.sbc/site-good)
Acceptance: 500 edits, 515 objects, 0 lost, no message; reopened whole after 150 (12 s), 300 (15 s), 500 (22 s); 1.0 to 1.3 s per object. Phases of 20 after a reload: box, sphere, difference, delete, import all 20/20 with undo and redo. Edit table: v13 48/50 after a reload; group rows and colour on v14.
Known in v14: undo takes the wrong step after a group step, probably also with layers, planes, annotations (patch 26); the document reopens whole after it and drawing works (group-undo-reload-run.mjs, with control). Escape clears the selection only halfway (25). JSON import stops the editor (30). A click selects one group member only (23). Undo and redo with nothing to do are silent (25).

## 25 Dec 12:30: guest v15 building in two steps: first 26 (framework, slow), then 24, 25, open-mesh notice, and 23 and 30 if ready, on top (CAD crates only). Acceptance: port 8788, S/accept15.sh, group-undo-run.mjs, layer/plane/annotation mixed with drawing.

27 (24 + open-mesh notice + Export Selected refusal) applied to ~/.sbc/s at 12:33, during the framework part of the first v15 pass. The 27 subset was not compiled alone. 25 only after a3ba says green.

## 25 Dec 12:45: undo across layers, planes, annotations is wrong in v14 (a6d, structure-undo-run.mjs, 12 of 12 cases)
The box always goes and comes first: (a) add item, box: undo right, redo wrong; (b) box, add item: undo wrong, redo right; same with a reload. 26 (in v15) must turn all 12 green. Every action once on v13: 247 entries, nothing silent, one crash (Group, fixed in v14). Open: Window > Artifact/Catalogue/Inspection/History answers "This app does not declare that action." (a6d). Double click on v14 is harmless.
25 touches the framework: v16, with 23 and 30.

## 25 Dec 13:35: v15 (port 8788): structure-undo-run.mjs 12 of 12 right (v14: 0 of 12). guest v16 building = v15 + 25 (Escape, nothing to undo or redo) + 23 (click selects the group). 28 (dead ids after delete) and 30 (JSON import) later. Not covered by a law in 23: marquee, select all, second window.

## 25 Dec 14:05 site-v15 PUBLISHED into the folder (not committed; fallback ~/.sbc/site-good)
500 edits, 515 objects, 0 lost, no message; reopened whole after 150 (10 s), 300 (15 s), 500 (23 s); 1.0 to 1.3 s per object. Phases 20/20 with undo and redo. structure-undo 12/12, group-undo right at every step, Window menu 4/4, edit rows touched by 26 and 27 10/10 after a reload.
Known in v15: JSON import stops the editor (30, a89847cf2ad7707a8); Escape clears half the selection (25, v16); a click selects one group member (23, v16); deleted objects stay selected (28).
Next: v16 on 8789, a6d runs group-pick-run.mjs. Then speed: about 1 s from release to object.

## 25 Dec 14:10: speed work started (fresh agent, patches from 40 on, report speed.md): goal < 300 ms from release to object at 500 objects, undo < 150 ms; today 1.0 to 1.3 s and 0.2 to 0.45 s.

## 25 Dec 14:25: JSON import: stall reproduced natively (a89847cf2ad7707a8, law cad_editor_json_import)
CadPickedImportWork (picked-import-job) yields forever BEFORE the producer; about 17 KB of yield bookkeeping copied per turn, about 250k turns = the 32-bit overflow in the browser. Patch 19 fixed a stage that the import never reached. 28 (dead ids) written, one rerun open. v16 on 8789 under test by a6d.

## 25 Dec 14:45
JSON import, cause PROVEN (a89847cf2ad7707a8): only the JSON route copied its pages with SpatialPagedVecPreparation (cad-io pages-copy); OriginalContiguousJobBytes::take_into never settles its source loan in a plain job step and consumes nothing for ever. Patch 30: JSON reads like STEP and OBJ, pages-copy deleted, stall guard with a notice (not compiled yet). 31: take_into itself (framework; other user: wgpu native-io).
v16 in the browser (a6d): group rows fine; Select All does nothing (older fault, also v14): patch 29, framework + CAD + flow + draw. v17 = 28 29 30 (31, 40+ if ready), one framework pass.

15:05: patch 30: the first stall is fixed, a SECOND one sits behind the job (producer or document archive load, never run before). v17 goes without 30. Suggested: JSON through the STEP/OBJ route instead. ae195d6a2966c353c: speed.md, 57 guest turns per calm click, 127 per fast click, 90 % of the time in the guest.

## 25 Dec 15:20
v16 (8789): groups all right (a6d), undo order 12/12, "nothing to redo" notice; Escape still wrong for ONE selected object (escape-run.mjs; two objects and groups clear): patch 32 (a3ba57b90dc531cea) for v17 with 28 and 29. Edit table running, then S/accept16.sh, then publish if clean.
30: new design: JSON goes the way paste goes (insert, one step), archive chain unused. 33: the JSON export has NO layers, groups, planes, annotations: extend schema, writer, reader. 34: remove the archive chain.

15:40: Escape: the guest is right, the PAGE brings the pick back (World3dHost pick cover counts as answered only while the guest lane differs from its value at the pick; one box: []). Patch 32 = page + guest hover. Speed: "show first, save later" rejected (every visible object is already saved in v15; the order stays); 40 (all scene segments per render), publication turn, saving the difference = v18.

## 25 Dec 15:45: v16b = guest v16 + page with patch 32 (port 8790), candidate for the folder
Escape right for one, two, and with the inspector open (escape-run.mjs). Long run going (S/accept16b.txt). Then a6d: boxes that did not appear at 600 ms click spacing (seen by ae195d6a2966c353c; snap or lost click?), rows group-three, menu-group, marquee-move, lost-input check. Speed: 41 (page) beside w, 40 (guest) written, neither live; goals not met.

15:50: 28 and 29 applied to ~/.sbc/s; v17 (28 29, page 32) builds as soon as S/accept16b.txt says ACCEPTDONE. 30 and 40 are not in it.

15:55: 22 to 29 are only in ~/.sbc/s, NOT in the live tree. New agent carries all applied patches over by content (report live-carry-over.md, no builds). a3ba57b90dc531cea next: compile 40, the rest of the failing tests, commands in the 3D command search.

## 25 Dec 16:06: v16b long run: 500 edits, 515 objects, 0 lost, no message; reopened whole after 150 (10 s), 300 (19 s), 500 (22 s); phases 20/20 with undo and redo. Publishing waits only for box-height-run.mjs (a6d): snap or lost click.
30 (JSON import) green natively: 13.7 KB in 0.2 s, 200 objects 3.6 s debug, cancel, round trip, undo; joins v17 if CAD only and in by 16:22. Browser to check: import twice in one tab. Command search in the 3D window: page only, a3ba57b90dc531cea.

16:20: LOST CLICK confirmed (a6d, box-height-run.mjs): at 600 ms spacing the second click of a box reaches the window, but the page sends no worldPointerDown/Up; the third then counts as the second. 5 of 10 boxes near the bottom of the view on v16b; v15 has it too. The long runs do not show it (other rhythm and places). v16b is held back; a6d looks for the branch (held-input, active-utility, double click). NOT the prompt strip (pointer-transparent).

16:15: 30 applied to ~/.sbc/s during the framework part of v17. Laws for the import are green; commands_engagement and import_progress with 30 still running natively (a89847cf2ad7707a8). Lost click: a value button in the tool prompt appears under the pointer (window-tool-value) and takes the click; page fix by a6d.

## 25 Dec 16:32: fixes carried into the live tree (live-carry-over.md), NOTHING compiled there yet
Not carried: 03 and 05 (live has its own 1 MiB member limit; by arithmetic reached near 800 boxes; NOT shown by a running law that > 205 edits stay editable). Open: check the CAD crates of live with nc.sh (command in the report), three page tests to be listed in the vitest config, section-and-edges.test imports world3dHitBehindSurface that live no longer exports.
Order of heavy jobs: v17 guest (until about 16:50), full run with 30 (a89847cf2ad7707a8), 40 (a3ba57b90dc531cea), then the check of live. v16c on 8790 (same guest as v16b, page with the value button fix) in acceptance by a6d. 42 (command search) in live, into w after that acceptance.

## 25 Dec 16:50: v17 built (port 8791; 28 29 30, page 32 and the value button fix)
JSON import works in the browser (json-import-run.mjs: house 15 in, small 17 in, broken: notice). Empty file gives the wrong text ("exceeds the 8.0 MiB limit"): a89847cf2ad7707a8. Open before release: commands_engagement and import_progress with 30 (two runs cancelled by the memory warden, no result), a6d on Select All, dead ids, two imports in one tab, 247 entries, then S/accept17.sh.
v16c: boxes at 600 ms 30/30, 0 lost; other speeds running.

16:58: boxes on v16c under the prompt strip: 30/30 at 300, 450, 600, 900, 1500 ms, 0 clicks lost. SECOND cause of missing boxes: the second corner snaps so that the base has no area; the height click then does nothing, silently (2 to 4 of 30 near objects at 300 ms; v15 too). Patch 43, a3ba57b90dc531cea. For w after v16c: 42 (command search), next-guest/32-empty-file.patch (page).

## 25 Dec 17:05: native run with 30: commands_engagement 85/0 (13 ignored), json_import 3/0, spatial-archive 5/0, import_progress 25/1 (many_objects, red before 30 as well)
Now: a3ba57b90dc531cea 43 (joins v17 if green), then 40, streamed ticks. a89847cf2ad7707a8: import of 500 and 1,000 objects with notice. Fresh agent: 33 complete JSON export (export-design.md). Later: 31 take_into, 34 remove the archive chain, check of live.

17:50: v17b building = v17 + 43 (guest) + 42 command search and 32 empty file (page). Port 8792, S/accept17b.sh.

## 25 Dec 17:45 site-v16c PUBLISHED into the folder (not committed; fallback ~/.sbc/site-good)
Guest v16: 500 edits, 515 objects, 0 lost (on v16b, same guest); undo order 12/12; groups; Escape. v16c: boxes under the prompt 150/150 at five spacings, 0 clicks lost; short run: phases 5/5, undo across a reload, Escape for one and two objects. strip-accept (other tools), three rows and lost-input check still running (a6d).
Known: JSON import stops the editor (fixed in v17), Select All does nothing (v17), a snapped second corner can leave an empty base silently (43, v17b), deleted objects stay selected (v17), more than 512 parts of OBJ/STEP are merged into one object (35), JSON export without layers, groups, annotations and only of one window (33), 1 s from click to object (40 ff.).

## 25 Dec 17:55: THE SITE IS LIVE. The user committed and pushed v15 at 14:30 (https://cad.semio-tech.com serves it).
From now on real visitors may have saved documents: before every publish run version-change-run.mjs from the LIVE version to the new one (same address, one browser). v15 to v16c: 40 objects back in 6 s at the same places, two old steps undone and redone, 6 of 6 drawn, reload whole. A build that cannot read documents of the live version must not be published.

## 25 Dec 17:55: v17b on 8792: opens v15 documents (version-change-run.mjs), empty-base-run.mjs right. Leftover: a repeated click makes a 0.1 m sliver (same-point-run.mjs; patch 44). S/accept17b.sh running, a6d on v17-checks, command search, edit table, 247 entries.

18:15: VIEW JUMP (v17b, so also v16 and probably v15): after a reload the Shape camera stands at the unfitted default (12,-12,8 to 0,0,0) and jumps to the fit at the first click; the next clicks hit something else. view-jump-run.mjs, group-after-reload-run.mjs. Explains group-three, menu-group (2 of 3) after a reload. Fix: ae195d6a2966c353c (page).
v16c table (a6d): boxes under the strip 150/150, lost-input check 0 lost, circle, line, fillet fine; misses at top and over objects = empty base (43).

v17b long run (S/accept17b.txt) done, see the numbers there.

18:35: CORRECTION: the view does NOT jump at the first click (data-camera-json is the stored camera of the guest, not the one on screen: data-viewport-camera-json). Real fault: the view was not kept across a reload; fixed by ae195d6a2966c353c (page, in w and live, view-stay-run.mjs). The 2 of 3 of the group rows is unexplained again; my sweep read the hover 12 ms after the move and lagged. group-after-reload-run.mjs now waits 350 ms.
v17b long run: 500 edits, 0 lost; the browser vanished during the phases (memory pressure from several Chromes and a site build?), repeated with KINDS=difference,delete,import.

## 25 Dec 18:35: v17c = guest v17b + page with the view kept across a reload (port 8799; 8793 is an old site-test!). Long run and phases of v17b clean; groups after a reload fine. 44 (repeated click) green, for v18.

19:10: 46 (save the difference) design approved: the stored archive stays the same, only the transfer guest to page shrinks (speed.md). 45 needs a trace: build v18 with GUEST_NAMES=1. 40 corrected, not compiled.

## 25 Dec site-v17c PUBLISHED into the folder (not committed; fallback ~/.sbc/site-good)
500 edits 0 lost; phases 20/20; edit table with a reload 54/55 (scale handles off by design); undo order; lost-input 9 blocks 0 lost; Escape; Select All; JSON import also twice in one tab; view kept across a reload; v15 and v16c documents open. Not yet: 247 entries with EXPECT=1.
Known: more than 512 parts of OBJ/STEP merged into one object (35, not green), 500 objects, JSON export incomplete (33), a repeated click can make a 0.1 m sliver (44 ready), search: umlauts typed out, other language, tools of another window (a6d), speed (40, 41, 45, 46).

## 25 Dec evening: patch 33 ready (next-guest/33-complete-export.patch against ~/.sbc/s): JSON export is the whole document, import inserts it in one step; see io.md round 12. Laws green in ~/.sbct/s; wasm and browser not checked.

## 25 Dec 20:20: 41 is in ~/.sbc/w (ae195d6a2966c353c): fast clicks 1119 to 912 ms median at 150 objects, rested and undo unchanged; input-order clean. Split of the save: encoding in the guest about 95 of 143 ms. 33 written (af140f78b8a0eac7f), result pending.

20:35: guest v18 building = v17c + 44 (repeated click) + 33 (complete JSON export, schema revision 2; revision 1 files are refused with a notice); page: 41, search in every language. Port 8801 (free, checked), S/accept18.sh. Acceptance also: version-change-run.mjs from v15 and v17c, export and import of a document with layers, groups, planes, annotations.

20:55: numbers: 36 refused publication (a89847cf2ad7707a8), 38 exports say what they drop and 39 inline importCadFile (af140f78b8a0eac7f), 50 cleanup asserts never stop a release guest (new agent, own clone ~/.sbcd/s). Page: a stopped editor restarts by itself from the saved document (a6d, beside w).

21:00: restart after a stop: live keeps guest-recovery alone (lacks: reaction to a trap, New document button); w gets the tested page reload plus Restart / Keep waiting after 20 s without an answer, for v19, once v18 is bundled.

## 25 Dec 21:15: UPDATES CAN BREAK RETURNING VISITORS (found by ae195d6a2966c353c)
GitHub Pages: max-age=600 for all files; the guest parts have fixed names. For 10 minutes after an update: old start page with missing scripts, new page with old parts, or mixed parts. Fix (content hash in every name, one fresh reload, message) = ae195d6a2966c353c, REQUIRED for v18. 41 is in w; undo at 500 objects 786 against 386 ms in one run each: repeat before release. Save at 150 objects: encoding 95, copying 25, writing 20 ms.
af140f78b8a0eac7f: 33 patch corrected, live too; 38 exports, 39 drop of a file (today only up to about 36 KB). a93f483273e171ef9: 50 and 51.

## 25 Dec 21:50: v18 (port 8801): opens v15 and v17c documents, JSON import, empty file notice fine. NOT published until updates are safe.
Release layout (ae195d6a2966c353c): everything in r/<content hash>/, start page recovers once past the cache, previous release kept (must be the PUSHED one, origin/wip), check-site.py enforces it; site about 204 MB. 39 proven necessary: a 64 KB OBJ dropped on a window fails. 500-object run queued with 2,300 MB.

## 25 Dec 22:40: v18b in the browser (a6d): restart after a stop (drawing, twice, opening, change in flight, two tabs, no answer), input order 0 lost, full copy round trip, Export Selection, repeated click: all right. v15 and v17c documents open.
Before release: undo at 500 objects with and without 41 (ae195d6a2966c353c), then last page bundle (search in every language, wording of the second stop), S/accept18b.sh long run. For v19: 52 notice for an old JSON revision, named construction planes, default names (af140f78b8a0eac7f); 500 OBJ objects: the reactor turn fails on receipt accounting (a89847cf2ad7707a8).

## 25 Dec 22:50: v18c (port 8803) = guest v18 + last page: long run 500 edits, 0 lost, phases 20/20; 0.9 to 1.2 s per fast click (v17: 1.0 to 1.3). Last gate: short check by a6d (search, input order, forced stop, Escape).
38 (exports say what they lack; names in STEP, IFC, glTF, OBJ; layers in STEP, DXF, DWG) and 39 (drop of a file, guest + page) green, for v19. Build lock: a3ba57b90dc531cea (40, ticks, 45, 46e, 47, 46d, 46c), then a89847cf2ad7707a8 (500 objects, diagnosis), then a93f483273e171ef9 (50, 51).

## 25 Dec 23:15: own cargo home ~/.sbc/cargo (963 crates)
The live .cache/b/r/m/cargo/home was pruned while builds used it (a3ba57b90dc531cea lost its baseline run). boot-live.sh and nc.sh use ~/.sbc/cargo now; the guest resolves offline. The next guest build compiles everything once (v19 changes the framework anyway).

## 25 Dec 23:40 site-v18c PUBLISHED into the folder (not committed; online is still v15; fallback ~/.sbc/site-good)
Folder = v18c in r/98f795a4d7b0 + every file of the pushed v15 (214 MB, 2643 files, check-site clean); tested from v15 to exactly this folder.
500 edits 0 lost, phases 20/20, input order 0 lost, search in both languages, Escape, restart after a stop, full JSON copy, documents of v15 and v17.
Next, v19: 38, 39 (guest and page), 40 if green, 50; 52; 35/36 and 500 objects; speed 46e, 47, 46d; strip in the head line. Guest build with ~/.sbc/cargo, about 50 minutes.

## 26 Dec 00:15: order of builds: a89847cf2ad7707a8 (500 objects, 35, 36), a93f483273e171ef9 (50), then the v19 guest (38 39 40 50 35 36 if green), then speed. w already has: 40 page half, 41. For w: next-page/39, strip A (a6d). Speed: ae195d6a2966c353c handed over (speed.md "Start here") to a fresh agent.

## 26 Dec: opening measured on v18c (a70bbb51e112ff8cd): 165 objects 10.9 s, 265 14.3 s, 415 22 s; reading = guest CPU, about 40 ms per saved EDIT (history, not objects), turns up to 2.1 s. Direction: open from the head snapshots, history afterwards (est. 22 to 8 or 9 s), design first in open-speed.md; before that the last scene as a picture (page, under 1 s).

## 26 Dec 00:20: opening: cause found by reading (a70bbb51e112ff8cd): the revision digest of every saved edit is computed by encoding its canonical JSON twice with a 1-byte buffer, one call per job step (about 14,500 units per edit). 54-record-digest-units.patch (64 bytes, 64 per unit, same hash), expected 415 objects 22 to 11..14 s; joins v19.
v19 is built with GUEST_NAMES=1 for a named profile; strip-names.py removes the names from the shipped core (tested). 60 = last picture while opening (agent aa05ef996a8ba7357, page).

## 26 Dec 00:55: 38a green (STEP PRODUCT names, read by OpenCASCADE) goes with 38; 35 in next-guest, check with 54 pending (law: one body of 600 parts); 55 = silent menu commands (draft, after v19), 52, 53 = open-mesh law. The 500-object receipt fault did NOT recur natively: cause open; many-import-run.mjs tests the real guest (v18c).

w (for v19 page): 40 page half, 41, 42, 52 search names, 39 dropped file (needs guest 39). Still to come: strip A (a6d, live only so far), 60 last picture (v20 unless tested).

## 26 Dec 01:15: imports in the REAL guest (v18c, many-import-run.mjs, OBJ of separate boxes, machine under load)
200: all arrive after 101 s, one undo and redo fine, RELOAD 84 s. 300: all arrive after 203 s, redo not within 60 s, reload NOT within 200 s. 400: nothing within 300 s. 500 and 600: refused after about 200 s with the general notice ("advanced 4096 publication units without moving its ladder"); the editor does not stop, nothing is merged into one object.
So: quadratic time; each imported solid is its own brep child store, while drawn boxes share one member. A document with 300 imported solids can hardly be opened again: worse than a refusal. 54 (digest) may take a large part, since brep edits are large; measure on v19 before the limit in 35 is chosen (512 is too high today).

## 26 Dec 01:40: many imports (af7fa6d3bd534ed26, many-imports.md), v18c: 25 boxes 11 s / reload 13 s; 50: 18 / 19; 100: 37 / 34; 200: 86 / 73. Cost = one child store per imported solid (about 0.25 s per box, drawn 0.05). Approved: one brep child per import, elements name their solid; old documents unchanged; copy on write for fillet and boolean. Limit for v19: what reopens in about 30 s (80 on v18c), set in 35 after measuring v19.

## 26 Dec 01:50: 60 last picture is in ~/.sbc/w for v19 (aa05ef996a8ba7357): first picture 0.11 to 0.18 s at 20, 165, 415 objects; real scene 4.6, 9.3, 17.8 s; 41 KB at 415. To check on v19 (a6d): changed window layout, other browser size, narrow window, second tab saving, real import, side panel open, cold cache, does it slow the load.

56 import reasons in ~/.sbc/w for v19 (af140f78b8a0eac7f). a6d to check on v19: an old JSON revision (v17 file), 600 OBJ boxes, a file with rubbish, each by picker and by drop: which text, and not two notices for one fault.

## 26 Dec 02:30: v19 built (names, port 8804): opens v15, v18c documents. 247 entries on v18c done (a6d): no stop; silent ones go to 55. Laws of 54 running. Stripped core: ~/.sbc/named/v19.stripped.wasm.

## 26 Dec 02:55: named profile of the opening, v19 (a70bbb51e112ff8cd), exclusive seconds at 415 / 165 objects, of 19.5 at 415
initializer replay 3.6/1.4; retire and close of loaded data 3.6/1.6; member open 2.8/2.0 (byte by byte, one turn of 2.0 s); store replacement 1.6/0.6; render and publish 1.7/0.9; BOOT parsing interaction specs from JSON 1.27/0.75 at every start; wasm compile 0.9/0.4; parent load 0.8/0.25. Leaf: ledger and grants 19 %, clock 4 %. The revision digest is 4 ms: patch 54 was the WRONG explanation (harmless, laws green). v19 opens 165 in 12.9 s (v18c 15.9), 415 in 20.2 (21.8), one run each.
Release of v19 waits for: Shift+B after a redo (lost key?), 35 with its number, last picture, import reasons, long run.

## 26 Dec 03:35: A DOCUMENT THAT NO LONGER OPENS (v18c 3 of 3, v19) - blocks every release
edits400 session drawn on to 500 objects in v18c (none lost, saved, 1,281,546 bytes): "This document could not be opened completely", plugin.document-load.failed: parent hydration stood still for 30 s in RetireHistory while its turns spent fuel (guest ceiling DOCUMENT_LOAD_IDLE_CEILING_US). Stored bytes intact. Kept: ~/.sbc/saved-sessions/edits500-fails. Owner: a70bbb51e112ff8cd (57). Long runs (515 objects, one session) opened every time.
v19 against v18c, medians: open 165: 11.6 / 12.8 s; 415: 19.6 / 19.9; release to object calm 424 / 385 ms, fast 1166 / 1108 (SLOWER); undo 256 / 263; redo 296 / 340. Patches 40 and 54 bring no gain.
Receipt fault reproducible: one body of 600 parts (native); 72 (af7fa6d3bd534ed26).

## 26 Dec 03:55: REPRODUCED on v18c alone (two-authors-run.mjs): 390 boxes in one tab, 100 more in a NEW tab (second author): 505 objects do NOT open ("could not be opened completely" after 15 s). 55+10 and 165+40 open. One author with 515 opens. So second author AND size; the live site may have it (author per tab since v14). First aid to consider: same author for the next tab when no other is open (page). 57a: releasing the history alone is finite (0.09 s).
04:00 CORRECTION: claimLocalAuthorV1 reuses the author of a closed tab, so probably ONE author. All cases fit a bound on STEPS of the parent history (undo and redo records count): 468, 520, 560 open; 588 and 645 do not. Suspected edge about 576. If true, every document stops opening after about 570 steps, also on the live site.
04:00 REAL GUEST TRAP: OBJ with one object of 600 parts (124 KB) on v18c: after 296 s plugin.actor-trapped (native-return-refused, InvariantViolated = receipt fault); the page restarts it. 72 is required for v19. 61: window layout survives a reload (aa05ef996a8ba7357); the last picture jumps after a closed window until then.
04:20 IMPORT, measured by profile (af7fa6d3bd534ed26): two thirds of an import is decoding each new brep child from the genesis just encoded; turns of 4.6 s (Cancel unheard). 74 = hand the typed snapshot over. 70 alone would be slower (100 boxes as one topology 58.8 s, as 100 41.3).

## 26 Dec 04:15: SECOND LIVELOCK, reproducible on v18c (steps-edge-run.mjs)
After about 145 undo/redo records in one session a redo has no effect and nothing answers until a reload (dead at 299 after opening at 150, dead at 444 after opening at 301). Page: "command stalled ... LocalInteractionQuery, continuation 19433/16 (guest status more-work ...)": the guest spins. Probably the same family as the document that does not open. To a70bbb51e112ff8cd (native: 10 inserts, 200 pairs). Then 75 (long unit), 74 (typed genesis): af7fa6d3bd534ed26.

## 26 Dec 04:20: PROVEN (v18c, 24 objects only): 580 parent steps open, 600 do NOT ("stood still for 30 s in RetireHistory"). Undo and redo count as steps. EVERY document that reaches about 590 steps can no longer be opened; stored bytes intact. No release before this is fixed; the live site has it unless proven otherwise.

## 26 Dec 04:26: v15 (LIVE) opens 560 AND 600 steps (12.7 s); v18c does not open 600. So probably a regression of v16, v17 or v18, or a higher edge in v15: being measured (v15 at 660 to 900, v17c at 600). v18 must NOT go online until this is solved. Native step law passes to 1,200 (other path than the app's). Guest v19b (57, 58, 35, 35b) building. The session hang (undo/redo) is in v15 as well.

## 26 Dec 04:32: CAUSE of the document that does not open (ae1a632581bc29ee8; computed and measured, law still to come)
The retirement of a decoded history draws on ONE turn's release budget (1 MiB). When it is used up the next release is denied, but the driving loop neither ends the turn nor asks for a new budget: one host turn of 31.3 s, 2,483 bytes left, then the 30 s watchdog faults the load. So the edge is the total bytes released in one turn (about 590 steps on v18c). Very probably the same for the hang after many undos. 59 = a denied charge ends the turn (real fix); 58 (64 MiB, in v19b) moves the edge about 60 times.
04:37: v15 (LIVE) fails too: 600 steps made in one session (0 hangs) NOT opened; the earlier run with four reloads opened 600. v17 opened 561, 601, 661 (four reloads). All versions have the fault; sum of bytes, not a count. 59 written (spent turn ends), laws run right after v19b.
04:50: the undo/redo hang depends on SPEED: only seen with two or three browsers at once; none on a quiet machine (v15 600 steps, v19 300 steps). a6d repeats with CPU throttling 4 and 6 and records. 76 (stall counts progress, not fuel) written, not compiled.
04:58: UNDO HANG RECORDED (a6d, undo-hang-v19/): named v19, 25 boxes, 163 steps, not ended after 187 s: plugin_step_live_cleanup_cell 47 % under drive_self_waking_ready, clock reads 27 %; the save (ReadDocumentArchive) waits as "ingress command-pending", continuation 10761/16. So cleanup never ends AND goes before a waiting command. 77 = commands first (ae1a632581bc29ee8).

## 26 Dec 05:07: THE FAILING DOCUMENT OPENS on v19b (57 + 58): 500 objects whole after 22.8 s, undo and redo of an old step, a new box, reload 501 whole. Control v18c: NOT OPENED after 37 s, same fault text. Cause confirmed. Next: 600 to 1,500 steps on v19b (8805), undo hang; v19c = 59, 76, 77, 78 once ae1a632581bc29ee8 reports that they compile.
05:14: v19b step test: hang at 176 and again at 325 steps (149 after the reload), both "continuation 10231/16"; a6d: 163, 170, 176. Looks like a count per session, not chance and not machine speed.
05:22: candidate for the undo hang (ae1a, read, not proven): WORKER_JOB_SESSION_SLOTS = 256; full table = pending for ever; parked sessions drained one per call and only the FIRST, so a blocked first holds all. 79 names it. v19c = 59, 76, 77, 78, 79, starts when their tests are green (S/start-v19c.sh).
05:26 v19b browser table (a6d): last picture stored/handed over in the default layout, none after closed, maximised, moved: OK. Import reasons German by drop OK. Limit: 99 imported in 45 s, 101 refused in 7 s, 150 + 99 refused, documents unchanged. Undo hang still there (176). 79 now also lets the drain pass a blocked session.
05:32: import of 99 boxes shows nothing for 45 s and cannot be cancelled (a6d). v19: band "Importing ..." by page (62, aa05). Cancel = 71, v20. "No example" after reload is by design.
05:38: 62 (import running band) in w, unit tests green, browser open; older failing test: document-load-effects "signed chooser stops at its first refused import chunk" (fails without 62 too)
05:55: v19b opens 901, 1,200 (run passed on) and 1,500 steps (25.1 s). accept-v19.mjs ready (one command, 15 min, exit 1 on a bad verdict); on v19b only the hang and the import band are bad, as expected. Store laws of 59 ran 0 tests twice (cargo kept a 04:07 binary as fresh): being rebuilt; S/start-v19c.sh starts the guest only on real passes of all five groups. After the guest: check the core for the texts of 78 and 79 (stale build?). a6d tests 61 meanwhile.
05:58: 59 PROVEN natively on a fresh build: 500-object parent hydrates in 690 turns, 36.7 MB released (58 alone would run out about 1.7 times later). NEW FAULT: cold HistoryLog::fold() fails from 560 edits ("same insufficient grant repeated"), callers: kept-document text route, spr materialize, mcp. a6d checks the full JSON copy at 600+ steps on v19b; ae1a writes 80. v19c waits only for `slots`.
06:05: BACKUP FAULT (a6d, v19b): full JSON copy of 500 drawn objects exports complete (530,815 B) but its import adds nothing ("could not be shown in time", 14 s). Size edge being measured; af140 owns the cause (81). The user must be told: not a usable backup for long documents until fixed; exported files are complete.
06:08: all five test groups green; v19c (59, 76, 77, 78, 79) COMPILING, log S/v19c.txt. 80 written, not in it. 81 cause: import-media, publication stall guard at 4,096 units, probably private child group with a piece above its grant (af140).
06:20: 81 written whole (af140), not compiled; edge of the full copy import on v19b: 450 import, 500 fail. Native queue after v19c: 81, 80, fail-before of 59 (ae1a).
06:42: v19c BUILT (all exit 0, check 0 problems), core contains the texts of 78 and 79 (v19b does not), served on 8809 (named guest). a6d: hang first, then accept-v19.mjs. Native chain w59/chain81.sh runs (81, 80, fail-before of 59). v19b at 500 objects: duplicate all 9 s, delete all 22 s (too slow), undo ok; full copy re-import 100 to 450 ok, 500 fails (v18c too).
06:50: UNDO HANG STILL THERE on v19c, but NAMED: stood at `resume` for 2,048 turns, all progress 0, grant maximum_copy_bytes 222, fuel untouched; job-slots line absent = the 256 slots are refuted. ae1a follows the 222 (82). Shipping build ~/.sbc/site-v19s ready (r/5bd0fd78a3e9, 110 MB, 0 problems), same guest stripped; not in the user's folder until accepted. 81-owner green.
07:00: undo hang, reading of ae1a: the actor's Source has a FINITE stock, renewed only by a kernel succession the HOST page starts by its own accounting (below a quarter), never with an unsettled job or held output; the starvation fallback needs command ingress idle. A pending command that starves therefore waits for ever. Not shown yet: which layer holds the 222. Next: a6d reads the host's half in the page; ae1a writes 83 (guest reports its stock, renewal also while a command is pending), 82 = axes in the stall line.
07:05: UNDO HANG CAUSE PROVEN (main + ae1a): the guest's copy stock (1 GiB) runs dry (216 bytes left, 608 wanted; items, capacity, release far from it), the host's figure does not see it, and its starvation rescue counted only idle turns. Run on 8810 with the rescue widened: 555 steps instead of 170, three renewals, then a trap on a closing path. Fix, page side only, no guest build: 63 (a pending command starves too) + 65 (a successor every N commands; N = 256, not 32: the kernel pool has 4,096 successors per page and gets nothing back). In ~/.sbc/w; bridge generated with S/gen-bridge.ts (diff = the two patches only) and put into ~/.sbc/i. Shipping build site-v19t (8812), 1,000 steps running. WHICH copy the guest charges but does not report is open (82, v20).
07:06: 63 ALONE: 601 STEPS, 0 HANGS (8811). Probe: host stock 2^31 per axis, the guest's Source only 2^30 (half); host renews at 1.5 GiB spent, the guest's half is dry at 1 GiB: no leak, a threshold in the wrong place. 67 (renew when a quarter of any axis is spent) replaces 65 (command count). About 7 MB copied per undo step (115 KB per turn): a speed topic for v20.
07:12: 67 + 66 applied to ~/.sbc/w (16/16, 8/8); bridge regenerated (diff = 63 + 67 only). FINAL shipping build = site-v19t on 8812 (being built). a6d: complete accept-v19 there with 1,000 steps. 59 fail-before done: without the idle limit both store laws fail ("one turn does not end", items axis), with it they pass. Where the guest's half comes from is not found in the code (v20).
07:16: a6d on 8809 (v19c): OK failing document, limit, last picture, Restart band, updates from v15 and v18c. BAD: import band vanishes before the objects (99 arrive): aa05 fixes as 62a. Full acceptance on 8812 (v19t) running, 1,000 steps first.
07:22: RELEASE RUN 8812 (v19t): 1,001 undo/redo steps in ONE session, 0 keys without effect (342 s). Rest running. v19u (8813) = v19t + 62a, to be handed over. Open gates: rest of accept-v19, band on 8813, laws of 35 + 35b.

## 26 Dec 07:47: v19 HANDED OVER (folder contains site-v19u, r/98657457f84b, plus all files of the pushed v15; not committed, the user commits)
Accepted: accept-v19 10/10 on 8812 (v19t), band + smoke on 8813 (v19u = v19t + 62a). mounted-owner laws 26/26 on the exact v19 source (the three red ones come from 81 in ~/.sbct/s).
Guest = s-v19b + 59, 76, 77, 78, 79 (named core ~/.sbc/named/v19c.core.wasm); page = ~/.sbc/w with 62, 62a, 63, 66, 67.
Known, not in v19: full JSON copy import fails at 500 objects (450 ok): 81; one object of 600 parts stops the editor: 72; import limit 100 per file, 200 per document: 70 to 75; import cannot be cancelled: 71; opening 500 objects 22 s, 1,500 steps 25 s; delete all of 500 22 s, one colour 17 s. Laws of 35b not yet run (test did not compile, fixed), the limit itself verified in the browser.
07:55: debug probe RETAINED_BYTE_SITES (copied bytes per call site) was a leftover in ~/.sbct/s only: kept as speed-tools/copied-bytes-per-call-site.patch (use it for the 7 MB per undo step), removed from the tree; it caused the three red mounted-owner laws. 81 on the native laws: 100 and 500 import, 1,000 refused; rerun with 81b, 81c.
08:05: decision: gumball shows on selection by default, switchable (84, af140); until now only with the Dislocate utility on.
08:15: 61 (window layout, rebased, the default layout re-seeded 4 s into loading is fixed; seen in the browser) and 84 page half applied to ~/.sbc/w for v20; v19 page source kept as ~/.sbc/w-v19. 263 vitest suites of renderer + ui are run by no config (a6d).
08:20: unlisted-tests.md: 263 suites = 167 green, 26 red, 67 parts, 3 cannot run; 151 added in w, 149 live; guard passes in both. Real faults: (a) no-WebGL notice not wired, (b) every surface re-renders when one changes: a6d repairs both (68, 69) with numbers before and after.
08:23: import + reopen on the shipped v19 (8813): 100 -> 115/115 after a reload 2 s later without undo; 100 more -> 215/215 twice. Native law red on the v20 tree only so far (a_file_of_many_objects…reopens); a3ba runs it on a v19 clone. v20 blocked until green. Reopening 215 objects takes 71 to 74 s (74, 75, 70 pending).
08:35: LIMIT found by reading (af140): a CAD edit command holds 8,192 bytes; gumball and arrow nudge name every id: refused above about 200 selected? a6d checks on 8813. 85 (selection without ids) being completed. 81d = law fix for editing at 520.
09:00: v19 with 500 SELECTED (a6d): arrow nudge and gumball: nothing moves, nothing said (command above 8 KB; 85 fixes). Layer change in the panel: ACTOR TRAPS (ae1a looks for the cause: 72, 81 or a new 86). Colour ok; duplicate, delete, Move tool ok (v19b). Edge and state after the restart being checked.
09:15: layer trap line: "InvariantViolated: job child receipt exceeds original remaining retained grant"; after the restart 500 of 500, nothing lost, change never landed, undo right. Gumball/nudge ok at 165, silent at 265 and 500. PLAN v19.1 (small, on s-v19c): 86 (cause of the layer trap), 72's net (one command never traps the actor), 85 (selection without ids). Then v20.
09:25: v19.1 = 72 (net) + 85v19 (written) + 87 (layer trap cause, open). v20: 86 = too-large notice; 81 at 1,000 needs bounded portions (stalls "waiting", capacity 1 byte).
09:35: reload comparison, v20 tree: the archive holds all members; the LOAD is refused (Cancelled; rejected-member-retirement-made-no-progress), nothing silently lost. v19 run follows. New agent (sonnet) takes over v19.1 / layer trap from ae1a (context full; handover-turns-and-stock.md).
10:00: 68 (surfaces, tree widths) right but NO measurable gain: per undo ~42 commits / 4,100 components / 134 ms (house), 184 ms (500 objects) before and after. a6d now lists the 42 commits by trigger. Layer trap edge between 465 and 500; also "Move selection here"; other panel edits ok at 500. 87c = net (OwnershipLimit instead of InvariantViolated).
10:20: disk cleaned (old trees and sites v16 to v19t removed; kept: s, s-v19c, w, w-v19, site-v15, site-v18c, site-v19u = site-good). Reload laws red on v19 too: harness, not a regression; a3ba repairs. chain191 (v19.1) next in the queue, started by a2da.
10:50: STORAGE (a6d, v19): quota exceeded = told, lasting band; NO IndexedDB = SILENT LOSS; open refused = document never opens. 71p (band + in-memory) goes into v19.1. v19.1 PAGE = ~/.sbc/w-v19 + 71p + 69. v19.1 GUEST = s-v19c + 72, 85v19, 87, 87c, 88 (load given up after 64 host polls without `completed` moving: slow machines; test running on the efficiency cores).
11:20: v191-large (1,000 selected): "staged batch read lease registry is busy, saturated, or exhausted": candidate ROOT of the layer trap (edge 465 to 500), the full copy import (450/500): a2da checks (87e).
11:30: BUG IN v19 (a6d, 8813): "Download backup" in the storage-full band does nothing (exportDocumentArchive not returned by useDocumentTransferAndTabs; the type check had shown it). Fix in w-v19 (71p). File > Export Document works. New gate: type errors in bundled files; press every failure-only button.
11:45: SLOW MACHINE (efficiency cores, 3 to 4 times slower), v19: 115 of 115 in 3 of 3 reloads, 89 to 102 s, no fault: 88 is a precaution, not urgent. ROOT of the 500 edge (a2da, law reproduces it): snapshot read lease registry 1,024; returned leases are pumped only for the PARENT store, not the composed member: 87e. v19.1 laws: receipts 4/4, too-large notice ok, view 15 ok / 3 red (being checked against s-v19c).
11:55: v19.1 = PAGE ONLY (w-v19 + 71p, 69, dead backup button) with the v19 guest: site-v191, 8814. First build stopped: w-v19's links pointed at w (relink.sh applied). GUEST fixes (72, 85v19, 87*, 87e, 88?) = v19.2. The user has not published v19 yet.
12:10: ROOT MEASURED (a2da): 1,022 of 1,024 read leases returned but never pumped for the composed member; may ADD UP over edits (contradiction: 1,001 undos passed). 87e building. a6d tests repeated medium edits on 8814 after the acceptance. 3 red view laws: old (2 outdated, 1 expects silence).
12:35: accept on 8814 (v19.1): hang, failing document, limits, band, smoke, picture OK; BAD: duplicate of 500 not whole (v19b did it in 9 s): a6d runs it fresh / after edits; suspects: leases add up, or 76/78 ends it. Type check of the bundled page: 205 errors, most from a stale copy of shell state types; reachable: theme warning always red (72p).
12:55: REGRESSION, RELEASE BLOCKER: duplicate of 500 in a fresh session traps on v19/v19.1 ("job child receipt exceeds original remaining retained grant", as the layer change); v19b did it in 9 s. Suspects: 77, 59, 78 (guest) or 63 + 67 (bridge). Experiment: site-oldbridge on 8815 = v19.1 with v18c's bridge (without 63, 67). User told not to publish.
13:25: NOT a regression: the 500 trap is INTERMITTENT (same guest bytes in v19u and v19.1: v19u whole 1 of 2, 8815 old bridge traps too). Rate being measured; comparison with LIVE v15 ordered (edits400, duplicate twice). 87e draft: lease refusal gone at 1,000. Named guest v192n building (S/v192n.txt; 72, 85v19, 87 + bridge 63/67), to be served on 8816; first "job receipt refused" line counts.
11:00 (clock): SITE OF THE 500 TRAP (named guest 8816, S/diag.txt): ledger:241 consume_receiving_retained: posted copy 156,199, left 155,967 (232 short), held 2/211, reserved_items 32. A receiving scope's issued share is not reserved, others post beside it; intermittent because it depends on the remainder. a2da fixes (87g), laws in the job-context crate. v15 cannot select many at all (Select All selects nothing), so v19.1 is not worse there. FINAL candidate v19.1 = site-v191b (8817, with 72p).
11:25 (clock): v19.1 HANDED OVER: folder = site-v191b (page w-v19 + 71p, 69, 72p, dead backup button; guest = v19c stripped; bridge 63 + 67) + files of pushed v15. accept 8814 all OK but known: copy500/1000, duplicate at 500 (intermittent). 8817: smoke, Restart, buttons, theme OK. Diagnosis guest v192p (72, 85v19, 87, 87c, 87h) building.
11:28 (clock): after a trap (8817, 830 objects) the editor restarts by itself: read-only last view, editable after 36 s, all 830 + a new box after a reload; the command is not applied and NOTHING says so: 73p for v19.2. User told that v19.1 can be published.
