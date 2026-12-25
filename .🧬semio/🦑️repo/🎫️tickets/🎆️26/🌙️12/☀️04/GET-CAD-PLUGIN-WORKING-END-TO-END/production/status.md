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
