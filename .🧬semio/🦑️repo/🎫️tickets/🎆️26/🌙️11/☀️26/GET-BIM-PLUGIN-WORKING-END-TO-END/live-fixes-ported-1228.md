# 🩹️ LIVE fixes ported into NEXT (2026-12-28)

Source list: `live-fixes-missing-1228.md`. Each claim was checked in both trees. "BIM" = a user of the BIM website can hit it. Paths are under `~/.sbct/next/🧰️framework`; `E` = `…/📺️renderer/🧑‍🎨engine/🧱️elements`, `P` = `…/🔌️plugin`.

| # | Verdict | Files | Tests | Risk |
| --- | --- | --- | --- | --- |
| 1 | other agent | | | |
| 2 | skipped (pencil) | | | |
| 3 | **ported**, confirmed | `E/🗣️Interpreter/🎛️control-port/🟦️.ts` | 5 new cases in `control.test.ts` (LIVE has none); 17 pass | low; the refusal is returned to the caller and logged, like LIVE |
| 4 | **not ported, claim wrong** | | | LIVE keeps the same count rule in `status()`; it only adds earlier removal by exact id from new worker events. Porting it would not prevent a loss |
| 5 | **ported** (the reactor runs in the component) | `P/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`, its `🧪️tests/🩹️live-fault/🦀️.rs`, `Cargo.toml` (+`semio-plugin-abi`) | LIVE's law copied, not run | medium: fault handling of every live turn |
| 6 | **not reachable** | | | only meshes loaded by URL; BIM sends inline mesh data only |
| 7 | **ported as a small own version**; claim partly wrong | `E/🌐️World3dHost/🫗️context-loss/🟦️.tsx` (new), `E/🌐️World3dHost/🟦️.tsx`, `E/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` | 2 new suites (registered), 4 + 1 cases; LIVE's version depends on its status rail and view-environment module | low |
| 8 | **not reachable** | | | GLB outlining only; same reason as 6 |
| 9 | **ported** (the awaiting bound only, not LIVE's change of the drive's grant) | `P/🌐️browser-bundle/🏗️materialization/🧾️contract`, `…/🧵️shard-worker-source/{🚦️request-beats-and-drive-pacing,📨️message-handler}` | 1 new law in `🚚️more-work-drive`; 35 pass, 1 fails as before this change ("counts every host message") | medium-low |
| 10 | **ported**, without LIVE's `isPublished` | `E/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts` | 1 new law in `📥️inbound-request`; 24 pass | low |
| 11 | **ported** | `P/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts` | none (LIVE has none); module and emitted worker source parse | medium-low, untested behaviour |
| 12 | not ported | | | unverified; no trigger known |
| 13 | **already in NEXT**, claim wrong | | | |
| 14 | **ported** | `P/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs`, `P/🪟️window/🦀️.rs` (`refused_view_tree`), members `Cargo.toml` | none run | medium: render failure path |
| 15 | not ported | | | needs LIVE's retained-actions publication API; only browser-actor programs, not the BIM editor |
| 16 | **ported** | `E/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts` | new `🔍️inspection-reveal.test.ts` (bun); 1 pass | low |
| 17 | not reachable | | | BIM declares no multiple-file pick |
| 18 | skipped (paint host) | | | |
| 19 | **already in NEXT**, claim wrong | | | `forgetDroppedWorldPickV1` is called by the scene lanes |
| 20 | **ported** | `E/🏛️ShellHost/🚪️program-retirement/🟦️.ts`, `E/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` | LIVE's cases in `🧪️tests/🚪️program-retirement`; 15 pass with bun | low; a changed example is recognised by `documentInitialized` or an applied mutation |
| 21 | not ported | | | a redesign (about 8 files and causal primitives), not a fix |
| 22 | not ported | | | 5 files across worker and shard client; only after a failed plugin activation, a reload recovers. Worth doing with the worker's owner |
| 23 | **ported** | `P/📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs` | none run | medium-low |
| 24 | not reachable | | | `importPickBegin` is declared by no BIM action |
| 25 | **ported** | `E/🌐️World3dHost/🔍️view-fit/🟦️.ts` | 1 new case; 6 pass | low; above 2 000 000 instance vertices a rotated instance's box is slightly larger |

## Entry 7 in Chrome
- **Before** (build 16, port 6347, Metal): `WEBGL_lose_context.loseContext()` on the 3D window blanked it (screenshot 153 829 bytes to 15 249) with no alert or status text. `restoreContext()` brought the same picture back by itself (three.js handles the restore). So "dead until the window is reopened" holds only if the browser never restores; the certain defect is the silent blank.
- **After** (the new module alone, bundled and run in Chrome with a real WebGL 2 context, no site build): loss shows the notice and "Restart view" in English and German, restore removes it, the button mounts a fresh canvas. The wiring into `World3dHost` is type-level only until a build: not seen in the product.
- **2D canvas:** NEXT had no handling. A restored 2D context comes back empty and the plan paints only on change, so it now repaints on `contextrestored` (own fix, LIVE has none). Chrome has no way to force a 2D loss; tested with the event only.

## Verification limits
TypeScript tests ran in a scratch copy of the site tree with NEXT's files laid over it; the failures seen there that are not listed above come from that copy (two Reacts, older neighbouring sources). Rust: see the compile check below. No Rust law of this round was run.

## Compile check
**Rust of entries 5, 14 and 23 is not compiled.** A wasm check through `pchkcmd.sh` waited for the cargo lock behind native batches for about 45 minutes; I withdrew it so it would not sit in front of the release. The three files parse (rustfmt), and names, dependencies and signatures were checked by reading. `render-surface/🦀️.rs` is now identical to LIVE's; `preparation/🦀️.rs` differs only in where the helper stands. Release `17b` ended with exit 143 before admission, and its tree did not yet have these ports: the next sync carries them, so check before building.

# 🔁️ A window shows the previous document after a replacement

Found by reading; each path is reproduced with turns driven by hand in `E/…/🧪️tests/🔁️replaced-document` (registered). Not reproduced in a browser, and no build with the fix exists.

## Paths
1. **A late request of the replaced program overwrites the new one (symptom b).** The refresh lane merges two owed requests of different instances as "the later arrival wins" (`contributions-refresh`, merge). A completion, a scene page request or a tool-run refresh of the old instance that arrives after the new document's full refresh was owed replaces it. The new document is then never asked for, and the old pass, running as "a session switch", paints the old windows again, under the new title, for good. The order of the first round's port adds a second slot but does not change this within a slot.
2. **A refresh after a load is "already answered".** A full refresh is joined onto a running pass when nothing crossed into the guest since it was submitted. `loadAppDocumentArchive` did not count as ingress, so a pass begun before the load answered the refresh asked after it (the new-document, restore and folder read-back paths, which ask with no host inputs).
3. **The surface keeps the old scene while new pages arrive (symptom a).** A paged surface holds its last complete scene, keyed by its window store. A load into the same program keeps the store, so the old model stayed, with a thin progress bar, until every new page had arrived (5 to 9 s seen on build 16).

## Changes
- The lane takes an `obsolete` rule: a request of a replaced program is never merged over a live one and never run; a running pass of a replaced program publishes nothing. A program is replaced when another is published as primary (noted at publication in `switch-plugin-app`, and by an effect on the session for other paths).
- `documentReplacingLoadV1` (all loads go through `loadAppDocumentArchive`): a successful load counts as guest ingress and opens a new document generation.
- A new generation gives the program's windows stores of their own, an empty refresh cache and a full scope, so they show the loading body until the new document is there. A pass that crossed before the load publishes nothing and asks again.

Files (under `E`): `🛠️ShellHelpers/🔄️ui-refresh`, `🏛️ShellHost/🔁️contributions-refresh`, `🏛️ShellHost/🧱️built-node-stores`, `🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app`, `🔌️PluginRuntime/📥️invocation-frames`, `🔌️PluginRuntime/🔗️channel-adapter`, the new suite and the vitest config.

## Tests
`replaced-document` 5 pass; `refresh-coalescing` 51 of 55 (the 4 scratch-copy failures as before); `tree-windows` 23, `surface-switch` 8, `ingress-generation` 26, `document-load` 7; `surface-document` 16 of 17 (one WGPU role test, not examined). `tsc` reports nothing in the changed files. The new cases were written with the fix, not seen red first.

## What the rule still does not cover
- Between the end of a load and the start of the next pass the old picture is still there; behind a long running pass that can be seconds. Publishing the loading bodies at load completion would close it.
- While a load runs, the old document is still the document and stays on screen with the load progress.
- Loading is shown by the pending window body and the page progress bar; no new text was added.
- Whether the empty step of File > New can return without loading (an example answer without a `loadDocument` effect) was not shown or excluded; it would also leave the example on screen.

## Shell

Source list: `live-fixes-missing-ui-1228.md`. Each claim was checked in both trees. `E` as above.

| # | Verdict | Files | Tests | Risk |
| --- | --- | --- | --- | --- |
| 1 | **ported in a simpler form**, confirmed in code | `E/🏛️ShellHost/🎯️input-ledger`, `…/📤️document-transfer-tabs/🔶️scope`, `…/🖱️shell-actions/🟦️.ts`, `…/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge` | `🎯️input-ledger/🧪️tests/⏳️release` (5) | medium-low; held pointers are followed for the whole page, not per canvas lane |
| 2 | **mostly covered** by the refusal notices already in NEXT; the one gap (a release refused for a non-fault reason such as a full queue) is **ported** | `…/🎯️input-ledger` (`inputRefusalShownV1`), `…/🖱️shell-actions/🟦️.ts` | in `⏳️release` | low |
| 3 | **ported** (LIVE's module and cases verbatim) | `E/🐚️Shell/🧯️blocked-storage` (new), `E/🐚️Shell/🟦️.tsx` | 2 | low |
| 8 | **retry and turn-taking ported**; cancel already in NEXT (Tasks window) | `…/📥️document-load-effects` and `🛤️import-lane` (new) | `host-outcome` (retry), `🛤️import-lane.test.ts` | low; NOT ported: the rerun of an overtaken import, the "unconfirmed" notice and the Cancel button on the notice (LIVE's larger redesign) |
| 14 | **ported as own version**: a press on a control keeps the focus | `E/🏛️ShellHost/⌨️gesture-keys`, one line in `E/🌐️World3dHost/🟦️.tsx` | `🎯️surface-focus.test.ts` (5) | low |
| 15 | **ported** (hook instead of one-time read); hook-order crash claim not checked | `🔨️modules/🖱️ui/🧱️elements/🏷️Label` | none written | low |
| 18 | **ported**: keys are bound to the window they were pressed in | `…/🎯️input-ledger` (`captureShortcutDispatchV1`), `…/🔸️document-transfer-ref` | in `⏳️release` | low; LIVE also captures the program, NEXT resolves it from the window |
| 19 | **ported** | `E/🐚️Shell/🔒️boot-and-locks` | boot-lock test updated | low |
| 9, 10, 11, 12, 13, 16, 17, 20 | not shell | | | |
| own leftover | **fixed**: undo of an example choice after a reload names the example again | `…/🗂️local-documents`, `…/📥️document-load-effects`, `…/🎯️replay-shell-command-effect` | `🗂️local-documents/🧪️tests/📋️list` | low |

Not seen in a browser (no build). Vitest, full renderer suite: 5263 tests, 5124 passed, 118 failed, 21 skipped; the failures beyond the old baseline are in `natural-scope` (another agent's `touched` change, 5) and `window-fault` (a source-text law on the contributions refresh, not edited here).

## Elements and 3D

From `live-fixes-missing-ui-1228.md`. All TypeScript. New cases were run red before the change unless the row says otherwise. Runs used a scratch copy of the site tree with NEXT's sources over it.

| Entry | Verdict | Files in NEXT | Test | Risk |
|---|---|---|---|---|
| 4 overflowing panes | ported for `Scrollable` | `📜️Scrollable/🟦️.tsx`, `focus.ts` | `overflow-focus.test.tsx` 14 pass, `🧪️tests/focus.test.ts`, `overflow-tabstop.test.ts` (bun) | low. `useScrollFocus` in `Layout`, `WindowPane`, `ColourPicker` and the scrolling `SharedBorderRow` were not ported (NEXT has no such refs there) |
| 5 drop behind a covering panel | ported | `World3dHost/🗂️catalogue-drop`, `👆️pointer-and-drop/{catalogue-drag-enter,handle-pointer-up}` | `🧪️tests/🟠️catalogue-drop` (now registered) | low. BIM itself has no catalogue drag |
| 6 armed after touch cancel | not ported | none | none | LIVE's fix acts only when a scene sets `engagementCancel`; only lowpoly does. BIM sets it in neither tree and has no `worldPointerCancel` command, so a BIM drag engagement already sent to the guest stays open after a touch cancel. That needs a BIM command (Rust), in both trees |
| 7 picks through solids | ported | `🔗️instance-selection`, `🧊️instance-node` | new `🧪️tests/🫥️component-occlusion` (three.js raycaster as oracle) | low |
| 9 tree depth | not ported | none | none | LIVE's `level + 1` goes with section headers that are tree items. NEXT headers are buttons, so rows under a header already announce 1. Porting the header role breaks 10 existing NEXT tree tests. Rows outside any header still announce 0 |
| 10 reorder-only rows | ported | `🌳️Tree/{🟦️.tsx,🧲️drag-drop}` | `reorder-only-rows.test.tsx` | low |
| 11 template drop on cancel | ported (fix only, not LIVE's per-shell sessions) | `🎨️Canvas/📥️mode-template-drop-and-contexts` | `template-drag-cancel.test.tsx` | low |
| 12 ring from keyboard | not ported | none | none | no BIM control is a ring |
| 13 pane and panel resize from keyboard | ported | new `↔️ResizeHandle/🟦️.tsx`, `📌️WindowPane`, `🖼️Panel` | `⌨️keys.test.tsx`, 7 fixture cases (pane only; the panel uses the same helper) | low |
| 14 surface controls keep focus | already in NEXT | none | none | `focusDrawingSurfaceV1` skips buttons and fields |
| 15 label tier | audit read the diff backwards | none | none | NEXT already subscribes with `useUiDriver()` |
| 16, 17, 20 | not ported | none | none | no BIM instance matrix, paint or clearcoat |

`Canvas2dHost`: none of 9 to 20 names it.

### The old picture during a long refresh
Fixed. `onDocumentReplacedV1` (`📥️invocation-frames`) fires when a load ends; `🔁️contributions-refresh` then puts the primary program's windows on loading bodies of the new generation (`loadingWindowBodiesV1`). Spawned windows are not covered. `🧪️tests/🔁️replaced-document` 6 pass (the new case red first); the hook wiring itself has no test.

### File > New > "Empty project"
Read, not run. "Empty project" is BIM's `newFromTemplate` with `template=blank`. The guest has two exits for it: a load effect, or a fault that is shown. It cannot succeed without loading. The shell has a silent exit: the effect in `🔎️command-bar/🔸️command` clears `pendingTemplate` and returns if the shown program or the command entry does not match. New then leaves the fresh program's own default document, not the old one, so no old picture stays. Before that, New returns without a load if the empty-example switch answers no `loadDocument`; the template command still runs afterwards.

## Correction: the `touched` change (entry 20) in build 17
Build 17 can lose edits in one narrow case. A program whose document was never opened or loaded (`documentInitialized` unset: the boot program, a spawned program) is retired without a save unless the shell's history projection already shows an applied mutation. A patch that has not arrived, was dropped as stale, or a failed history read therefore loses the edit on a program switch. Opened and attached documents are not affected. LIVE has the same rule.

Fixed in NEXT (`📤️document-transfer-tabs/🔶️scope`): before dropping, the shell asks the program (`readHistory`); if it cannot answer, the document is kept. Three new `💾️natural-scope` cases, red first. The five failing tests expected a save from a session that was never initialized and had no history, which is the old rule; they now set `documentInitialized: true` and pass. Eighteen other tests in that suite fail as NEXT stands, because the harness entry has no `persistence` field; they fail the same way without this change.

## Seen in NEXT, not mine
- `World3dHost/🟦️.tsx` (changed 22:32) imports `World3dNavigationHint`, which `🎯️marquee-and-bridges` does not export. Someone's port is in progress; a build in this state would fail or crash the 3D window.
- `view-fit` plus `World3dHost/🧪️tests/🧩️component`: 26 fail, the same with and without my change.
- UI suites: 2 failures that predate these changes (bottom panel cap; a two-React harness case).
