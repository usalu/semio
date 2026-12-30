# 🚢️ Web shell side of shipping Remodel, 28 December 2026

E = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`. Trees: P `/Users/ueli/.rb/pg`, L live.

**P is consistent and can be bundled.** Nothing was built or seen in a browser.

## Tests (P; `PLAYWRIGHT_BROWSERS_PATH` and repo Bun set)

| Suite | Before | After |
|---|---|---|
| renderer engine, whole package | 135 failed / 4845 | 114 failed / 4853 |
| UI elements | 11 failed / 1914 | 10 failed / 1914 |
| browser-bundle (`bun:test`) | offload 3/3; all 39 files 99 pass, 21 fail | offload 3/3, cores 2/2, clock-binding and wit-lowering 11/11 (full set not rerun) |
| new-document + browser documents | none for New | 284/284 in the narrow config (includes in-source tests) |

The "before" engine run started while the first edits of the shortcut panel were being made. Without browsers and Bun the first run showed 156 failures. The engine "after" run predates the last New document change (forget after success); its narrow suites and the typecheck were rerun after it.

## Fixed

Product code
- QA 25 (P, L): shell controls are named by what they do ("Panel at the top middle", "Next introduction step"), en and de. One button per row shows the keys and records new ones; reset appears only for a remapped key, so labels have room. App chords the shell reserves (tool-run Step, Finalize) and the chord Resume shares with Pause are no longer listed for the app, which removes those false "Conflict" entries. Law: `📌️ChromePanels/🧪️tests/🧫️fixtures/⌨️shortcut-overview`.
- QA 34 (P only; L already has an in-app New): New document no longer reloads. Chosen reset: create a new instance of the app, load the empty document, show it through the existing `publishOpenedProgram` path (the one Import Document uses), which saves the replaced document first. The replaced document is forgotten as "last document" only after the new one is shown. New: `E/🧱️elements/🏛️ShellHost/🆕️new-document` (three functions taken from L, with L's tests), notice `new-document-failed` (en, de).
- `🎛️gesture-bar` (P): server snapshots (6 failing tests).
- Type errors in changed files (same hunk in L where the code is the same): dropped files reached the placement without the pointer position (P); gesture-key narrowing; hosted natural-source `publish` result type; offload `instantiate` cast; `WorldInstanceRecord.label` (P); `documentTransferRef` type lacked `rename` (P).

Stale tests brought to the current source
- settings `offers`, media-clipboard imports, app-navbar and saved-state canvas fakes, menu-bar key text, tool-run "Units:", panel strip `flex-wrap`, document-observer fixture (from L), `replaceSync`/`adoptedStyleSheets` stubs for jsdom, shard-loader and host-shim harnesses.

## Open

- QA 25: utilities (Select, Measure, Sculpt) declare no keys in the plugin manifest (Rust), so none can be listed. Face selection and camera keys are listed. `F` (fit) is a canvas key outside the shortcut table. The tool-run panel (plugin Rust) still announces `mod+shift+enter` on Finalize, a chord the shell takes.
- QA 29: History ids, GCPs and Rig extrinsic come from plugin Rust; `semio · remodeling` is the manifest breadcrumb. Tasks, hub, check-in and driver entries are already hidden by the product declaration.
- **Type error left on purpose:** `📬️document-event-messages` reads `entry.persistence.edited`, which P's `FolderArchivePersistenceV1` does not have (R and L do). The guard "do not reuse the instance if it was edited meanwhile" is therefore inactive in P. Porting it changes how published batches are recorded during restore, the area of the known reload failure; the owner of that work should decide.
- `🧩️driver-stages` line 165 does not typecheck (build tooling, not touched).
- `document-load-effects`: the 5 tests still fail. The fake app was only the first cause: they assert the earlier operation-task design, and L's rewrite of the test needs modules P lacks.
- Other remaining engine failures fail in the same way as in the "before" run (compared by file and message): natural-scope 18, plugin-runtime 24, UiDocumentStore 15, Canvas2d, engagement-pointer 3, time-travel geometry 3 (same with and without the new tab wrap) and others. The two differences are timing or memory limits (`natural-source` 200 MB, time-travel refresh timeout). I did not prove that each of them predates 28 December.
- UI, 10 left: ghost dimming 4, panel stack clip, chip cap, slider width, hover keyframes, light popover contrast 4.25:1, window body padding.
- L: engine suites that import `World3dHost` do not load at the time of writing (`🔲️shot-frame` is imported and not yet written by its author). In L only `ChromePanels` ran (before that; the shortcut laws passed). The L `window-ids`, settings fake, clock-binding and wit-lowering edits were not run.

## Not verified

No browser check of the shortcut panel layout, of New document (instance swap and saving of the replaced document) or of file drop. The typecheck covered files changed since 27 December (temporary `tsc` config, `tsconfig.ship-shell.json` kept in the scripts folder); errors in unchanged files they import were not looked at.

## Second round (after site pack 1)

### The light-blue square after a reconstruction

**The suggested cause does not hold; nothing was changed for it.** `toolRunShowsTrace` is missing in P, but no shell code calls it in any tree: in R and L only the conformance test imports it. The hiding runs in the guest (`tool_run_shows_trace`, `⏯️tool-run/📒️driver-and-ledger`), and `component-1.log` shows the component was built from R, which has it. `World3dHost/⏯️tool-run-trace` is identical in P and R, and its `#clear` drops records, batches and the newest-record outline.

Seen: a light-blue square inside the camera ring while dense stereo runs (`ship/qa/explore/shots/17.png`, `ship/qa/run-e/shots/recon-live-5.png`). I found no screenshot of a finished run of this build that shows it (`qa/shots/b6-finalized.png`, an older build, has none), and I did not run a reconstruction. The cause is open. Next step: in a finished run, read the Model canvas trace data attributes (`toolRunTraceDataAttributes`) to see whether any trace record is still resident; if none, it is another layer (`points_json`: motion, pick or control points, all plugin Rust).

### Triage

Counts in P: renderer, the previously failing suites rerun: 112 failed before, 72 failed of 1470 now (whole package not rerun; 114 before this round). UI 10 → 8 during a token trial that was reverted, so 6 expected (the reverted state was not rerun as a whole). Browser bundle 18 open (16 in the 38 files rerun, 2 `two-checkout` not rerun). Many groups were judged from the assertion message, not by reading both sides.

Fixed product defects (P; L already has each)
- Media export had no stall deadline: the code read `maximumStallMs`, the P policy declared `maximumDurationMs`, so the comparison was never true. Policy files and the agent export route now use the 120 s stall limit.
- Right click on the Frames canvas threw: the context menu called `gestureTakesSecondary`, which P's layers session lacks. Law: `📐️Canvas2dHost/🧪️tests/🖱️context-menu`.
- The "Keyboard shortcuts" palette entry named an icon that does not exist.
- Edit while a saved document opens: see the note below.

Stale tests fixed: plugin runtime 24 (registry fake), canvas/frame-sampling floor, actor job completion, ghost dimming 4.

Renderer, 72 open
- Stale, or ahead of what P has (about 27): document-load-effects 5, Canvas2d 6, natural-scope 4, engagement-pointer 3, time-travel geometry 3, actor-window-actions, more-work, embedded-mount, settings layout, document-observer, actor-backbone hostile vectors.
- Hosts Remodel does not use (about 20): procedural 3, hidden-tab (flow graph) 3, editable spreadsheet 2, node graph 3, renderer twins 2, icon render 2, echo pack, dialog origin, surface idle, extension, wgpu.
- Environment or missing file (about 25, plus 2 suites that do not load): UiDocumentStore 15 (timeouts, wrong paths), natural-source 5 (jsdom `slice().arrayBuffer`, memory limit), package-integration 3, `file:` URL suites, a missing draw import, the import-cycle check.

UI, 6 open: popover text 4.25:1 in light (a real but small contrast defect; the test pins the token pair and L's fix is its wider paint-ink theming), hover keyframes, panel stack clip, slider width, chip cap, window body padding.

Browser bundle, 18 open: environment (git listing, script invocation authority, `cargo --locked`, missing fixture, fleet) and stale tests (job signal, operation-completion strictness, staged budget list, codegen manifest, `preparedFactoryV1`, drive-yield export). None found that a user hits.

### Note for the reopen-documents agent

The instruction to leave the "edited meanwhile" guard to you arrived after I had already put it in P (20:18): `edited` and `published(edit)` in `🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts` plus the merge-instead-of-load line in `FolderReadBackRouteV1`, the edit kind in `🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`, and a law in `🗃️browser-documents/🧪️tests` (`🧫️opening-edits.json`; bun tests 13/13, folder read-back 5/5). It is R's and L's behaviour. Without it, a change published between binding the port and the first load is replaced by the saved document. It is **not verified in a browser**; if the guest publishes a mutation on its own while binding, a remembered document would detach instead of opening, so keep or revert it knowingly. I will not touch these files again.

## Third round (build served on 51801)

**P is consistent and can be bundled.**

The blue square was solved by the coordinator in the plugin (current photo's camera marker); my earlier "cause open" stands corrected.

### Rows without labels (Parameters, Mesh)

Cause: both. The plugin sends each row as `treeItem(label, description = help)` with two children, the control and a text that repeats the help (`⚙️parameters`, `✂️mesh`). The shell put every non-row child into the control column, so the sentence sat beside the field and squeezed the label out.

Fix in the shell (P and L): a text child that repeats its row's description becomes the row's `caption` (`node-tree`), drawn muted on its own full-width line below, hidden from screen readers because they already hear the description (`Tree`: `TreeDataItem.caption`); the label of such a row hyphenates and may break inside a long German word. Law with Chromium at 300 px, en and de: `🗣️Interpreter/🧪️tests/🗨️row-caption`. P: label left, control right, explanation below. L keeps its own design, which moves the control under the label when both do not fit; its law allows that. Screenshots: `🗑️generated/28/ship-shell/shots/row-caption-300-{en,de}.png` (L in `shots/L`). The screenshots use the fallback serif font and bare number fields.

Align and Export: their plugin rows send no visible help text (Align has the description only), so nothing changes there; if labels are missing there it is a different cause and was not reproduced.

### "More" menu

It is a native select (P only; L has arrow buttons instead). Checked on the served build: at 1024x768 it is on top at its own centre, takes a click and opens the chosen panel; at 390x844 it sits in the Panel sheet and does the same (`shots/more-1024.png`, `more-390.png`). Choosing an entry was driven through the select, not through the operating system's popup. Keyboard: on a closed native select Windows and Linux change the value per arrow press, so the arrows could only ever reach the first panel; arrows now open the list (`overflow.test.tsx`). The popup itself cannot be driven headless, so keyboard choice is not verified in a browser. Not in the served build.

### Close dialog with an internal id

The dialog now names the listed document name, else says "your document" / "Ihr Dokument" (P and L; `close-guard`, `close-document`). A program without a title is no longer kept or listed under its app id either (P; L already did this). Laws in `🧪️tests/💾️saved-state`: P 39/39, L 37/39. The two L failures are folder-custody tests and do not touch names.

### Tests

UI elements 1909 of 1915 (the same 6 as before). Tree windows, table, tool-run panel, ChromePanels, row caption: 66/66. `tsc` over the Remodel entry: 119 errors, the same count as before this round. Nothing of this round was seen in a new build.

## Fourth round: layout and file drop (QA new-d, new-e)

**P is consistent and can be bundled.**

### 1. Top bar covered (1440, 1024, 768) — real
With a top panel open, the bar kept the empty places of the parked tab strip (278 px at 1440), so the app controls were cut and hidden behind the menus. At 768 there is not enough room even without them.
Fix (P `🔝️Navbar`, chrome CSS): empty and parked strip places take no room while a panel covers the band; where the controls still do not fit, they keep their icons and their words stay for screen readers and as tooltips (mode and role buttons, example picker, app name). I did this instead of an overflow menu: everything stays one press away. Law: `Navbar/icons.cases.json`.
Verified on the served 51801 build by injecting the same DOM changes and CSS: nothing covered at 1440x900, 1024x768 and 768x1024, closed and with Export open (`shots/emu-{1440,1024,768}-export.png`). This emulates the logic, it is not the built code. L's navbar is a different, older implementation and was not changed.

### 2. Phone panel tabs — partly a QA script error, but worth changing
`📜️ship-qa.mjs` looks only for `select[data-slot="panel-tab-menu"]`; on a phone the slot is `mobile-panel-tab-menu`. On 51801 at 390x844 with touch, the More control was visible without scrolling, took a tap and opened Export (20 rows). It was easy to miss and the active tab stayed hidden behind it.
Fix (P and L): the sheet's strip now wraps, so all tabs are in view and there is no menu. Law in Chromium with the whole `Layout` sheet: `PanelTabBar/phone.test.tsx`, screenshot `shots/phone-tabs-390.png` (17 tabs, three rows). Run only in P.

### 3. Drop on the 3D view — real
The World3d catalogue drop handler called `preventDefault` on every drop, so the shell's file drop ignored it. It now takes catalogue entries only (L already did). The window highlight was already drawn on drag-over. Law: `World3dHost/🧪️tests/🛬️file-drop` (highlight, files reach the shell, catalogue entry stays). Not checked in a browser build.

### Tests
UI elements 1915 of 1921 (the same 6). App navbar, menu bar, ChromePanels, window ids: pass; time-travel geometry 3 failures, as before. `tsc` over the Remodel entry: 119 errors, unchanged.

QA script follow-up: use `[data-slot$="-tab-menu"]`, and after this build the phone has no menu at all.

## Fifth round (QA of build 51802)

**P is consistent and can be packed.** P only, apart from the product declaration, spacer and shortcut names (also L; not tested there).

- Top bar at 1024 and 768: panel tabs got only what the app controls left over. The strip now claims up to 380 px before the controls keep their words, and empty strip places take no room. Emulated on 51802: 1024 shows Run, Media, Results, Export, Artifact, Mesh, Align and More; 768 shows Run, Media and More (all eleven listed).
- German shortcuts help: the manifest JSON of `faceSelection` carries no arguments, so the step names never reach the shell. The product declaration now names the six shortcuts (`shortcutNames`, en and de).
- "View with…" / "Edit with…": the declaration hid `os.open-artifact-with-*`; the menu carries `open-artifact-with-*`. Corrected.
- "⋯" over History: the footer keeps a 2.5 rem empty place at its end. Not seen in a browser.
- Measure's tool picking in `World3dHost`: left alone. Its suites pass except two engagement-pointer drag-axis tests, which failed before it (three did then).
- Tests: World3dHost, saved state, ChromePanels, app navbar, menu bar, window ids, row caption, file drop 432 passed, 2 failed (those two); product 8/8; Navbar and PanelTabBar 39/39; `tsc` over the entry 119 errors, unchanged.

## Round 6 (21:45-21:54)

P is consistent for a bundle. All three changes are also in L. Nothing was checked in a browser against a built site.

1. Interrupted-run notice. A run of the same tool that is seen again, running or ended, now removes the older notice, whichever document it was filed under. The panel was already read while hidden, so a changed document id is the likely cause of the stale notice; this is not confirmed in the app.
   - Wording: the Remodel product declaration carries the requested English and German text (`interruptedRunNotices.reconstruction`). The shell default is domain-neutral.
   - Journal law: 21 pass in P and L; new vitest suite `ShellHost/🧪️tests/🧯️interrupted-run-band` (4) pass in P and L.
2. Opening cover. It now stays until the document's persistence is writable again, which is after load, history and view refresh, with an upper bound of 30 s. Test in the browser-documents component suite (P: 285 pass with it; L: the new case passes). The wiring in `ShellHost` has no test of its own.
3. Tree rows with buttons. Below 26rem the buttons show the icon only (name stays as tooltip and accessible name), and the description shrinks before the label. Test in `row-caption` renders real Chromium at 300 px in both languages (6 pass, P; 10 with the notice suite in L). UI Tree and ActionGroup: 116 pass (P), 205 pass (L).

Typecheck of the Remodel entry in P: 119 errors, the same count as before.

## Round 7: false "could not be opened" after a reload (29 December, 03:24-03:26)

Cause (from the code, not reproduced in a browser): P showed `unopened` whenever a folder was remembered for the program's document and that document was not attached (`browserShownStateV1(state, remembered, followed)`). Right after a reload this is true for the 1-2 s between reading the program's identity and the end of the reconnect attempt. The 120 s limit plays no part.

Fix (P only; L already had it, so L is unchanged): the reconnect attempt is tracked as `pending` or `missed` (`nextBrowserReopensV1`). `pending` shows the opening state, `missed` shows the message as soon as the attempt ends without the document.

| not attached, remembered | before | after |
| --- | --- | --- |
| no attempt yet | unopened | fresh |
| attempt running (the transient) | unopened | opening |
| attempt ended without the document | unopened | unopened |

State table and late-result law ported from L: 11 pass. Browser-documents component suite: 285 pass. `embedded-mount`, `local-folder` and related filters: 49 pass, 1 fail (mount options now include `pageBindings`; not touched by this change). Typecheck of the entry: 119, unchanged. The wiring of the attempt in `close-document` has no test of its own.
