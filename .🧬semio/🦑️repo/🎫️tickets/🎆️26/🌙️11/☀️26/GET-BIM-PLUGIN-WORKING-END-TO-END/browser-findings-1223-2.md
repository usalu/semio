# Browser findings, 2026-12-23, after the reboot (continues `browser-findings-1223.md`)

Columns: fixed = in the live tree; retested = seen working in the browser. Kind: S shell/TypeScript, B BIM Rust, F framework Rust. A result reached with slowed input says so and says nothing about the crashes 25 and 30.

## Log

- 19:20 Mac rebooted at 19:07. Server 6322 (`~/.frz/planb-recovery3`, component 1223c, sha `6b04f838…`, fault injection patched into its shard worker) queued for memory in the capacity ledger.
- 19:25 BIM Rust findings 6, 46, 51, 52/53, 56, 57 handed to bim-live (shared notes, `browser-to-bim-live-rust-findings.md`).
- 19:28 6322 server ended by the memory warden (828 MB used of 768 granted, load 54); restarted with 1024 MB.
- 19:55 6322 server and test browser stopped from outside (exit 130 / 0, no warden message, no compile running).

## Crash recovery on 1223c (`planb-recovery3`, 6322, development React, load 20 to 50, injected `WebAssembly.RuntimeError`)

| Case | Result |
| --- | --- |
| Start document, crash on a 3D hover | recovered: windows stay, both walls there, a third wall accepted, no refusal afterwards |
| File > New document, crash on a plan hover | recovered: name "Untitled 4" and the wall kept, a second wall accepted |
| File > New document, crash during a drag in 3D (press, move, release) | **not recovered, 3 of 3**, see 58 |

Not tested: second crash within 30 s ("Try again", "Save a copy"), crash while a program is created, German notice, replay of an edit the journal does not hold yet. The "editor was restarted" notice was not looked for soon enough in the good cases, so it is not confirmed.

| # | Kind | Finding | Cause | Fixed | Retested |
| --- | --- | --- | --- | --- | --- |
| 58 | S | A guest crash during a pointer drag in the 3D window leaves the editor with no windows at all, without a notice; once a band "Loading document: 0 of 1 / Cancel replay" stayed | Probes on the served `guest-recovery` module show the restart runs to the end (`lost` → `restarting` → new instance 3 → document reopened → `restarted`), the dead instance had 0 unwritten edits and an archive of 2350 B. So the windows are lost outside the recovery class: layout or render state of the shell | yes (likely cause, four tests that fail without it, safety net), not seen in a browser | no |
- 19:56 The coordinator needed the memory for the 1223e build: it closed the 6322 server and browser (the exit codes above), I closed 6320. No server or browser until 1223e is ready. Open question to repeat on 1223e: finding 58 (drag during a crash), also with a drag in the plan, and on the start document.

## Finding 58, 20:05

- **Fixed in live, not retested** (details in `guest-recovery-1223.md`). Likely cause, from reading: the trapped turn is answered with a plain `Error` before `trap` arrives, so a panel refresh (started by pointer-down, not by a hover) raises a window fault for a dead instance; the canvas then shows only that paragraph and recovery never cleared it. The hook now releases pointers, ends the dead instance's loads and clears the fault, and restores the default layout with an EN/DE notice if no window is left after 1 s. Tests `guest-recovery/🧪️tests/🖱️shell-restart`: 4 fail without the fix, 5 of 5 pass with it.
- Open: the browser saw no notice, which does not fully match a fault paragraph, so look for its text on 1223e. The "Loading document: 0 of 1" band has no found cause.
- To repeat on 1223e, three times each: crash during a 3D drag, a plan drag and a wheel zoom (`browser-acceptance/recovery-crash.js`).

## Before 1223e

- Overwritten framework files merged back into live; left: `🎞️media/🦀️.rs` (two differing names, for bim-live). `tsc` on the touched files: 5 errors left (`restartPlugin` label, `uninstallPlugin` types, `renameCurrentDocument`); live also imports a missing `🧭️TiledMapHost/🔎️place-search` (another machine's work), so three test files cannot load.
- Full run in one command: `sh browser-acceptance/run-acceptance.sh <component.wasm>` (drawing race 5 times, finding 26, recovery crashes 3 times each, scenarios, documents, gap checks EN and DE, speed with production React). Written, syntax checked, **not run**. Copy the live shell fixes into `~/.frz/planb` first.

## Open shell findings, state 20:35 (all without a browser)

| # | State | Fixed | Retested |
| --- | --- | --- | --- |
| 9 | row labels wrap instead of being clipped; test on the compiled CSS only | yes | no |
| 19 | was fixed earlier and survived the overwrite; no test covers the hook that records the last document | yes | no |
| 20, 21 | the reset had unmounted the document list and the title hook; mounted again (two of the tests only read source text) | yes | no |
| 22 | the autosave still held the start document while the shell wrote the kept copy under the same id; the unnamed document now shows the name saving would give it | yes | no |
| 29 | the executor called `reportDroppedHostEffectsV1` with old arguments after the overwrite | yes | no |
| 39 | not reproduced, cause unknown | no | - |
| 42 | likely cause only: Escape and Enter from the typed line overtook queued pointer moves | yes | no |
| 43 | `top-workbench` compiled to no CSS | yes | no |
| 55 | sender correct; live BIM `set_camera` now has the sheet arm | live | no |
| 40, 54 | 3D camera framing after opening a kept document: not looked at | no | - |

Type check 20:35 (`tsc --noEmit`, six shell files including the restart and label types): no error in them, 182 elsewhere.

## Recovery with other states open (unit tests only, `guest-recovery` 24 of 24; nothing seen in a browser)

| # | Finding | Fixed | Retested |
| --- | --- | --- | --- |
| 59 | A dialog, menu, palette or find field of the dead instance stayed open, over a stopped editor too | yes | no |
| 60 | Every restart reset the window layout to the default (the new instance id read as a new session) | yes; the refresh pass itself is stood in for in the test | no |
| 61 | "Retry" on a failed import or export notice still points at the dead instance after a restart | open, being fixed | - |

Typed text, a waiting load, a streamed export, unwritten edits and a crash during Save behave correctly in the tests. Not covered: the Tasks rows of a running import or export, Escape during a window drag while restarting. To repeat on 1223e with a real trap: open dialog, typing, window drag, export, Save.
- 40 and 54 are Rust (persisted `framed` flag stops the fit on reopening; from reading only), handed to bim-live. Confirm on 1223e: draw, orbit, save, reopen.
- bim-live (uncompiled, unseen): 46 and 40/54 fixed; 6, 51, 52/53, 56, 57 already fixed in live by reading (centring of 6 not checked). Re-verify each on 1223e or the first component that holds them.
- 61 fixed (a successor registry; "Try again" on export, media export and import acts on the new instance, the notice hides while there is none). `notice-retry` 5/5, the three retries fail without it. Not type-checked, not seen in a browser.

## 3D view, 20:55 (audit in `3d-view-audit-1223.md`; unit tests only, not type-checked, not seen)

- Done in the shell: depth-tested outlines, blended glass for vertex alpha below 1, section caps in batched scenes and no picking of cut-away parts, hover and selection tinted over the material colour with a halo, soft sun shadows with a shadow ground, tone mapping off, grid height from the scene, render quality Auto/Low/Medium/High (EN, DE). `world3d-interaction` 38 of 38 after telling the shadow ground apart.
- Still open: BIM sends alpha 1.0 for library glass (stays opaque) and never enables the sun; marquee and lasso still select cut-away elements; no tint on GLB and box instances; shadows ignore the section cut; no mesh merging (office about 4000 draw calls); no ambient occlusion.
- Browser steps: `browser-acceptance/visual-3d-steps.md`.

## Accessibility and languages, 21:00 (audit in `a11y-audit-1223.md`; unit tests only)

- Shell A1 to A6 fixed (one tab stop per canvas, window name on the surface, tables readable, element ink contrast, notices pause on hover and focus, reduced motion); A7 partly (menus and tab names done; a few language fallbacks left, listed in the audit report of the run). The theme editor showed a false contrast warning on every paint (fixed). 3D view takes its window's name (test added).
- Rust items (section B) are with bim-features. 2D keyboard cursor: host side being built, design `keyboard-cursor-1223.md`.
- Keyboard cursor, host side: done in React (`📐️Canvas2dHost` 322 of 322), wgpu twin parses but is uncompiled; no browser, no type check. Open: wgpu speaks no announcement and keeps one cursor for all canvases; a gesture cancelled by Escape while the keyboard holds the button may still count as held; the introduction tour takes Left, Right and Enter on a focused canvas. BIM side (publishing the record) is with bim-features.

## Large models, language, 21:45 (unit tests only, not type-checked, not seen)

- Above 512 instances the 3D view merges meshes into chunks: 2,000 distinct 8-vertex elements 2 draw calls (two per element before), 50,000 elements 20; editing one writes 608 B, hover or selection 128 B, an unchanged document nothing. Marquee, lasso, click and context menu ignore cut-away parts. Frame rate on the office is still to be measured (`visual-3d-steps.md`). Open: selection change and parsing still walk all elements on the CPU; repeated and textured meshes use the old instanced path; wgpu unchanged.
- Shell fallbacks to one language removed; left: an invalid locked locale still falls back to "en" (an existing test asks for it), the wgpu slim view still sends "en" to the guest (needs Rust), `resolveWorld3dText`, two kernel modules, two dev HTML pages.
- `🔎️place-search` has arrived. Blocked suites rerun: `shell-option-locks` passes after adding `shading` to its stale fixture (field from today's commit); `dialog-origin` keeps its one old failure (deferred dispatch, Grid 2D).
- 43, corrected 21:50: another machine's newer work moved notices to the top edge below the navigation bar, which settles the covered "Execute" button differently; the pause on hover and focus is kept. Not seen in a browser.
- 62: a `fatal` notice was announced as a polite status instead of an alert (found by the merged test). Fixed, `transient-notice` 14 of 14.
- Ambient occlusion added to the quality levels (own screen pass, only with a still camera; High on, Auto only with frame-time headroom, Medium and Low off). Its suite 5 of 5; the shaders have never compiled on a GPU. While on, every redraw draws the scene twice, and Auto does not measure those still frames.
- 63 (from bim-features): on macOS, Option+letter app shortcuts (Alt+X, Alt+W, Alt+Y, Alt+D) did not match, the event carries the composed symbol. Fixed in the chord matcher (physical key with Alt), three new rows failed before, `tool-shortcuts` 76 of 76; Rust twin uncompiled; not seen in a browser.

## Static site, 24 Dec

- 63b. 1223e interface (6332): the autosave attached before the initial example was in, so the empty start state was kept and restored (PUT 706 B at 1.6 s, example at 8.5 s); on a reload the same order can replace kept work. Fixed in live and in `~/.frz/site-1223e/src` (attach waits for the example, `useAfterInitialExampleV1`, test added). Verified on the patched sources with the dev server: 1476 B kept after the example, a drawn wall saved, two reloads keep 4 then 5 walls. 6332 itself not yet rebuilt.
- 64. 6331 (component 1223c), German: wall, door and reload work, no console error; **undo after the reload does nothing** (door stays). Open.
- 65. 6331, English: one run ended in a guest panic (`live original page`, `typed-operation`, as findings 25/27/30 on 1223c) and the reload then lost the last wall and door.
- The live interface refuses component 1223c: it reads `contributions.ioEntries` expecting `from`/`into`, the component sends `owner`/`counterpart`. `site/descriptor-check.mjs` (in `component.sh`) catches it.
- 66. Undo after reload (6332 and 6331): the shell sends the same `undo` command and the guest answers `done` with no change and no refusal; before the reload the same step removes the wall. History lists the entries and Undo looks enabled. Handed to bim-perf (guest/store); no shell sign possible from the answer. Open.
- 67. Crashes 25 and 30 reproduce on the site (component 1223c): 3 of 3 runs of `site/race.mjs` (presence while wheeling and typing, cold quote while drawing). The `a140` interface then shows no notice and takes no input; work since the last save is lost.
- 68. `[object Object]` as tree search placeholder and rename name: the interface printed a `{normal, beginner}` label pair; copied live's two files into `site-1223e/src`, needs a rebuild.
- 69. `site/work.mjs` on 6332, English and German: example, wall, door, reload, redo, IFC export and import (same counts; views are not in the file), no console error, no failed request: pass. Fail: undo after reload (66) and labels (68). Export timeouts in earlier runs did not repeat; two of them followed a component crash or the label scan run before the export. The German run shows "Fehler: 1" in the model before export, not looked at.
- 70. Guest recovery ported into the site interface (`site/recovery-1223e.patch`, 35 files, note `recovery-1223e.md`; 47 of 47 tests in a clone), built into `deploy-next` (6334). First browser proof: after a guest death the program restarts, windows and walls stay, the notice shows. Crash 30 often happens while setting up, so two deaths within 30 s stop the restarts by design ("Try again", "Save a copy"). `race.mjs` provokes one crash per run and checks it.
- 71. After a restart no further wall was accepted: the dock layout's and the window's type-to-search took the tool key before the shell shortcut. Live's "typing" stage backported into the site sources (`recovery-1223e.patch`, 38 files). Fixed; retested on 6334 with `race.mjs` (en, de): crash 25 survived 4 of 4; one other crash survived. Crash 30 was not provoked as a first crash in that run: not proven.
- 72. Redo fails (66 follow-on): one Ctrl+Z sometimes undid two steps (one key press, handled once). The component reports `interactive-job.stale` for an `undo` it applied, mostly as the thrown answer of the invocation, and the shell reran it. Shell fixed on both paths (law in `operation-fault-settle`, 38 of 38; live and `site-1223e/src`; `site/history-stale-1223e.patch`). Proven on a hand-patched copy of the 1223e bundle: 6 of 6 German runs undo one step and redo it, 3 of them with the stale report. Needs a site rebuild; plan B copy is read-only. Rust cause open, sent to bim-perf.
- 73. Component panic in the English visitor run: `🖼️wire-turn/📬️typed-operation/🦀️.rs:128` "retained source original authority is closing or transferred". Rust, for bim-live. Open.
- 74. On a freshly loaded site the first wall typed right after the start is sometimes not created (3 of about 14 probe runs). Cause not looked at. Open.
- 75. Menus after a restart, component 1223e (trap injected into the shard worker of a site copy), English and German: File to Help complete before and after, Create and Tools included; 5 walls kept, a sixth accepted, notice shown. Not reproduced.
- 76. Times with component 1223e on the site (6332, React production, 10 repeats, energy compiling, load 8 to 17: not final). Family House open cold: usable and complete 10.9 s median (targets 3 s and 10 s); warm 11.1 s. Add material 360 ms (target 200). Tool key 478 ms at load 17 (target 100). Wall draw and delete: no valid sample (drawn after 1.5 to 5.6 s; the plan picture did not return to the one before after delete). Repeat on an idle machine. Harness fixed in `targets.ts`: it now recognises the packed component (`.wasm.gz.bin`) and clicks empty drawing area instead of the Actions button.
- 77. Undo and redo on the patched 1223e copy, English: 6 of 6 (4 with the stale report skipped). Menus after a restart: 6 of 6 runs complete (3 EN, 3 DE), walls kept, a further one accepted.
- 78. Root of 72: `canvasEscape` starts an operation; the undo job's completion call adopts that operation's first page, its stale fault, and undo is answered with it (3 of 4 instrumented runs; bim-perf's guess). Live's router has `noteStartedOperationV1` without a production caller yet (bim-perf). The history guard stays.
- 79. 78 fixed at the cause in live (bim-perf, `handle-turn-drive`): the command's own reply is noted as a started operation (`noteStartedOperationV1`) before the reserved job is driven; my second call in `performInvocation` is removed, so a later call no longer adopts its first page. Law in `operation-fault-settle` (failed first, 41 of 41). Proven on a 1223e copy with this behaviour patched in and no history guard: 6 of 6 German and 6 of 6 English undo/redo, no stale rerun. Not in `site-1223e/src` (frozen for the coordinator); to ccx by bim-live.
- 80. Family House times, component 1223e on 6332, React production, 10 repeats, machine busy (not final). Cold open, plan and complete both 10.5 s median (quartiles 9.8 to 11.6 s; load 8 to 21, median 12; targets 3 s and 10 s). Warm 11.7 s. Tool key 622 ms (load 22; target 100). Wall drawn after the click 2.7 s median over 20 kept walls (first change 2.4 s; load 17 to 22; target 200); `targets.ts` counts them invalid only because its delete check fails.
  Largest shares (one traced run, load 14 to 20, tracing adds time): open 15.9 s: guest worker busy 13.5 s, 12 s of it under the component's wasm calls; main thread 3.0 s; component downloads finished by 1.4 s. Tool key 0.5 s: main thread 0.33 s, guest worker 0.23 s. Wall edit: guest worker busy 4.5 s (4.2 s under the component), main thread 0.66 s. The component's computing is the largest share of open and edit, the shell's main thread of the tool key. Function names are unresolved (stripped component).
- 81. 3D window in front of one wall (6332): a race between the one-shot auto-fit and arriving meshes, seen on a fresh load too; not the restored camera. Proposal to bim-live (browser-to-bim-live-camera-tabs.md). Open.
- 82. Inspection tab strip (560 px) sticks out of the 300 px panel and is see-through; override `flex-shrink:1; max-width:100%` verified at 1600 and 1280. "Rows Actions" is the floating panel covering the schedule. Proposal to bim-live. Open.
- 83. Times on 6332 (provisional, 10 samples): plan and complete 11.4 s, tool key 452 ms, wall drawn 1.57 s. Table, shares and what ccx already improves in the shared note browser-times-1224.md.

## 2026-12-24, 18:30–18:50: placement checks against 1223f on 6332

- **84 (editor, proven):** Space empties the plan's entry field. Typing `7, 3` key by key into the clicked field: `7` → `7,` → `""` → `3`. The hint in the field shows `x, y` with a space. `7,3` is held. `site/typing-probe.mjs`, pictures `~/.frz/drag-1223f-b/typed-*.png`. Stored result of `x, y`: a point at (y, 0).
- **85 (editor, seen once):** after select all + Delete, redrawing the outline left walls missing and showed "The document changed while this action was being applied — try again" (`~/.frz/placement-1223f-b/en/placement/placement-setup-failed.png`). The script typed `"0, 0"`-style points, so finding 84 also applied.
- **86 (observation):** the File menu of the published site offers no "New".
- Proven on 1223f, building at origin 6,9, rotation 30, site elevation 542: section box select all + Delete (7 visible removed, hidden wall kept), one undo, select all + Mod+D (7 copies of the 7 visible, hidden wall not copied, read from `model-5.glb`); a column lands under a 3D click in perspective, is picked by a click, and dragging its top raises it 3 → 5.3 with position unchanged (`site/drag-probe.mjs`).
- Not proven: section box move (the typed `0, 0` / `0, 3` met finding 84; not rerun after the script fix), wall by two clicks in the top view, door picked in 3D, preview mark, column moved by clicks (calibration third column 40.7 px off, cause not examined; the Properties tab was not opened for reading). 1223e not run.

## 2026-12-24, 19:25–19:55: findings 84–86 followed up

- **84, cause and fix (shell):** `site-1223e/src` lacked the separator condition of `searchSpaceConfirmsLine` (`ui/🔍️WindowSearch`): in a tool session Space after `7,` submitted `7,` and cleared the line. Live, ccx and ccy have it. Fixed in the site sources (`site/space-hint-1223e.patch`); law "Search keeps every written form of a coordinate hint…" in live and site sources, failed there first; runner `site/typed-hint-1223e.vitest.mjs`. Not built. Browser with the fix substituted on the fly (`site/space-probe.mjs`): plan `7, 3`, `7; 3`, `@1, 2` arrive as typed (served: `3`, `3`, `2`), paste works in both, `7,3 ` submits the point, `7 3` commits 7 at the space in every version (Space confirms a number). 3D and section have no tool session in the field: Space is text, served too.
- **85, restated:** no wall is lost. Six runs (select all + Delete, then four typed walls after 0, 1, 8 s): all four stored (`site/redraw-probe.mjs`, first version). The notice "The document changed while this action was being applied — try again" is raised by the typed point that completes a wall, with or without a Delete before, also 6 s apart; two walls clicked in the plan raise none. The wall is stored despite it (`site/notice-probe.mjs`), so a person who retries draws it twice. Nothing is logged. Likely, not proven: `site-1223e/src` has neither the line-turn ordering (`🚦️input-order`) nor started-operation adoption (`noteStartedOperationV1`) that live and ccx have. Whether ccx shows it is not tested.
- **86:** `site-1223e/src` has no File ▸ New at all (no `NEW_DOCUMENT_COMMAND_V1`). ccx and ccy have it; ccy also has "new from template" (`newFromTemplate`, "Replace this document?"), ccx does not. Read only.

## 2026-12-24, 19:55–20:25: finding 85 settled, typed entry in the gate

- **85, cause:** the notice depends on how fast the keys follow each other: Enter sent while the line's earlier keys still run commits under their feet. Key gap 0 ms: notice on 2 of 3 points; 30 ms: 1 of 3; 80 and 200 ms: none. All walls stored every time (`site/notice-probe.mjs`). The earlier "also 6 s apart" was between points; the keys inside each were sent with no gap. Key-gap runs between 19:56 and 20:11 are void: the probe clicked the windows' Close buttons.
- **85, fix (site sources, not built):** line actions (`engagementInput`, `engagementSubmit`, `engagementPossibleSelect`) wait their turn in the lane stale reruns use (`site/line-turns-1223e.patch`); law in `operation-fault-settle`, failed before, 30/30 after. Substituted into the served script (`LINE_TURNS=1`): no notice in 4 runs at 0 and 30 ms. Live has the same ordering in `🚦️input-order`. Cost: a submit that starts a long calculation holds later typed actions until it settles; Escape is not held.
- **87 (guest, open):** German decimal comma is not read. `7,5; 3` is refused; by reading `⌨️typed`, `7,5` alone becomes the point (7, 5). Sent to bim-live.
- **Gate:** `site/typed-entry.mjs`. On the site built 20:15: EN and DE `7, 3` with space ok; `at-once` fails by the notice (finding 85); `decimal-comma` fails (87).

## 2026-12-24, 20:25: adoption ported into the site sources (asked by the coordinator)

- `site/adoption-1223e.patch`: `noteStartedOperationV1` with its bounded set in `📬️typed-result`, the observer call in `🚚️handle-turn-drive`, law `started-operation-owner.test.ts` (failed before the port, passes after; bun). Only this from ccx. The history guard in `program-dispatch` is untouched.
- Also in the site sources: `site/line-turns-1223e.patch` (above), applied before the request arrived. Line turns are proven in the browser by substitution; adoption is not.
- In the site tree 8 tests under `🔌️PluginRuntime` fail with and without the port (config `site/typed-hint-1223e.vitest.mjs`); four of them are stale-fault settle laws in `fault-notices.test.ts`, newer than the site's `typed-result` source.

## 2026-12-24, 20:57–21:14: finding 85 proven in the browser, site sources final

`site/notice-proof.mjs`: each fix substituted into the served script of the 20:15 build; six walls typed with no key gap, each with one undo and one redo (`~/.frz/proof85/run*.log`).

| Run | Notices on typed walls | One wall each, undo, redo |
| --- | --- | --- |
| EN as served | 6 of 6 | 6, 6, 6 |
| EN adoption only (48 foreign pages refused) | 5 of 6: not sufficient | 6, 6, 6 |
| EN line turns only | 0 | 6, 6, 6 |
| EN both | 0 | 6, 6, 6 |
| DE line turns only | 0 | 6, 6, 6 |

The adoption port is taken out of `site-1223e/src` again (`site/adoption-1223e.patch` stays as record). The sources hold `space-hint-1223e.patch` (84) and `line-turns-1223e.patch` (85): final.

## 2026-12-24, 22:07–22:23: the open 3D checks in the placed building (served bundle 86c34ddd40552fcd)

- **Calibration 40.7 px: the test.** "Orthographic" is a tilted view, not a top view; the script assumed a top view. With the 3D window's own camera matrices, three typed columns are within 2, 4, 3 px.
- **Wall by two 3D clicks: proven**, stored `1.96,1.52 → 8,1.52` for `2,1.5 → 8,1.5`.
- **Section box: proven** (select all + delete, undo, copy, move by 3 m; the hidden element stays). The earlier move failure was the test: `driver.enter` typed into the plan's field whatever window it was given (fixed, `<window>.entry`).
- **Column in 3D: placed, picked and moved by clicks.** Placed at `2.86,1.96` for `3,2`; moved to `2.86,3.81` for a 2 m move: 0.19 m short, cause not examined.
- **Door in 3D: placed, position not proven.** A click on the floor point under the axis at 5 m gave one door at 4.71 (presumably the ray meets the wall face beside it). Two clicks aimed at the face instead placed no door (`door-b/door.png`: tool armed); not examined.
- **Not proven:** preview mark of a typed point in 3D (ran only with the entry-field fault), the working-plane check (its picture comparison saw the whole view change), column height drag not repeated (proven earlier).
- 1223e not run.

## 2026-12-25, 20:11–20:42: browser acceptance of the merged 1223f build (`~/.frz/site-1223f-merged/deploy`, port 6340), 6332 as comparison

**No difference caused by the merge was found.** `site/guarded.sh` (stops the browser under 3 GB available), logs in `~/.frz/merged/`.

| Script | Merged build | Note |
| --- | --- | --- |
| `work.mjs` en,de | pass | |
| `race.mjs` 3 en fixed | pass, no crash in 6 runs | |
| `wall3d.mjs` | pass | |
| `typed-entry.mjs` en,de | 1 failed: DE `decimal-comma` | the known failure, nothing else |
| `first-visit.mjs` 2 visits | pass | |
| `upgrade.mjs` EN | pass | |
| `upgrade.mjs` DE | every check on the merged build passed, but **no single clean run** | run 1: all passed up to "drawing goes on", then stopped by the memory guard. Runs 2 and 3: no wall was made on the **first** (old) deployment, before the merged build was served; the later checks passed (run 2, run 3 of that pass stopped by the guard). The same script on 6332's build passed EN and DE once. |

Startup, Family House cold, new browser each, `?example=house`, `site/startup.mjs`; plan and complete appeared at the same moment in every open. **Indicative only:** energy building, load 3 to 13.

| Pair | Load | 6332 | merged |
| --- | --- | --- | --- |
| 1 | 3.3 / 3.1 | 9.2 s | 9.0 s |
| 2 | 4.2 / 4.8 | 8.7 s | 9.0 s |
| 3 | 4.1 / 3.0 | 9.0 s | 8.6 s |
| 4 | 9.9 / 9.3 | 10.6 s | 9.8 s |
| 5 | 11.6 / 12.8 | 11.5 s | 10.4 s |
| **Median** | | **9.2 s** | **9.0 s** |

The document shown was read ("Family House") in pairs 4 and 5 only. The two builds also differ in their shell bundle hash, not only in the component core.

## 2026-12-25, 20:45–21:03: stale-camera prediction of `placement-3d-causes-1225.md`, on 6332

**It held.** `readCameras` (`site/wall3d.mjs`) now also takes a turned parallel camera (`p[11] === 0` with a view that is not straight along z; a flat overlay is, so it is not recorded. A true top view would be left out too; the editor's "Orthographic" is tilted).

| Aimed | Before | Now | Predicted |
| --- | --- | --- | --- |
| column by one click 3, 2 | 2.86, 1.96 | 3, 2 | within 0.15 m |
| column moved to 3, 4 | y 3.81 | 3, 4 | within 0.15 m |
| door by a click on the floor at 5, 0 | 4.71 | 5, 0 | within 0.15 m |
| wall 2, 1.5 → 8, 1.5 | 1.96, 1.52 → 8, 1.52 | 2, 1.5 → 8, 1.5 | |

Calibration passes (1, 1, 1 px); `wall3d.mjs` passes (0 m).

- `accept-ccx.mjs` placement has four new checks (`placement-face-{door,window}-{perspective,orthographic}`: click on the face of the wall turned to the camera, ±0.15 m). On 6332 (1223f) all four place nothing, the known product fault; `COMPONENT=1223f` prints them `NOT JUDGED`.
- **Seen, not examined:** after a wall was drawn and undone in the orthographic 3D view, switching to Perspective left the camera inside the house (walls fill the window; `~/.frz/camera/faces-c/en/placement/placement-face-door-perspective-failed.png`). The checks run before the wall step so they do not meet it.
