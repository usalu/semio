# 🔍️ LIVE framework fixes that NEXT (BIM website tree) is missing

Read-only audit, 2026-12-28. Nothing was edited except this file.

- LIVE = `/Users/ueli/Documents/semio/🧰️framework`
- NEXT = `/Users/ueli/.sbct/next/🧰️framework`
- Paths below are relative to the framework folder unless they start with `/`.
- Short prefixes: `E/` = `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`, `P/` = `🛍️products/💻️os/🔨️modules/🔌️plugin/`, `K/` = `🔨️modules/🎠️kernel/`, `S/` = `🛍️products/💻️os/🔨️modules/🏪️store/`, `J/` = `🔨️modules/🧵️job/`.

## Method

1. `diff -rq` per in-scope folder, excluding `node_modules`, `target`, `.cache`, generated, tests, stories, fixtures and tickets. About 1,100 files differ in total. 769 are in scope, and 561 of those have 40 or fewer changed lines after `diff -w -B`.
2. The 769 files were split into four partitions. Each was read by a separate pass that inspected both sides and the LIVE docstrings. Their raw findings are in the scratchpad (`findings_A.md` to `findings_D.md`).
3. I spot-checked eight claims by grep on both trees: A3, B1, B2, B5, B6, B7, C2 and D4. All eight held. Other entries rest on the partition pass's reading. Entries marked "unverified" were not confirmed.
4. Already ported and excluded: memory grant, containment of refused commands, scene pages before owed refreshes, retry of interrupted document load.

## Ranking

Data loss first, then dead editor or hang, then wrong display, then slowness.

---

### Data loss

**1. Unsaved document is replaced without asking.** `E/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts` (`SupersedeGateV1.allow()`), used by agent dispatch, open, new document and command bar. Without it, any action that swaps the open document (agent action, file open, new document, example switch) discards unsaved edits without a question.
- Noticed: type into a document, then an assistant action or file open replaces it and the typed work is gone.
- LIVE: `/** 🚧️ Asking before another document takes the place of the one a reload of the static website would bring back.`
- NEXT: absent (no `supersede`, no `static-site` folder in ShellHelpers).
- Port: about 10 files (new `supersede/`, changes in `E/🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts`, `E/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `E/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`, `E/🏛️ShellHost/📬️artifact-opening/🟦️.ts`, and others).
- Depends on: the save result contract (`SupersedeSaveV1`) and the document-transfer save path. Not standalone.
- Confidence: code verified on both sides. Loss scenario inferred from code, not run.

**2. Pencil, brush or eraser stroke is thrown away when the pointer is interrupted.** `E/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` `pointerInterrupted()` (line 1010), with `E/📐️Canvas2dHost/🫥️lost-gesture/` as the new module. Without it, a stroke interrupted by pointercancel, lost capture or a hidden tab vanishes.
- Noticed: draw a stroke, the tab or window loses focus mid-stroke, and the stroke disappears. In LIVE it is kept and one undo removes it.
- LIVE: `const interrupt = (pointerId: number) => (session.pointerInterrupted ? session.pointerInterrupted(pointerId) : session.pointerCancel?.(pointerId));`
- NEXT: `pointerInterrupted` absent (grep confirmed). NEXT calls `this.lane?.cancel(this.lastSample)` through `pointerCancel()`.
- Port: 3 existing files (`layers-session`, `🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`, `E/📐️Canvas2dHost/🔮️oracles/🖱️mounted-input/🟦️.tsx`). The "the system said it" notice needs the new `lost-gesture` module. The stroke-keeping core is standalone.
- Confidence: verified on both sides (grep).

**3. Typed edit on a control with two bindings, or none, is dropped with no refusal.** `E/🗣️Interpreter/🎛️control-port/🟦️.ts` `documentControlContext` and `losesEdit`.
- Noticed: type in a field, press enter or leave it. The field keeps the text, the app never gets it, and nothing says why.
- LIVE: `if (losesEdit(record, trigger)) { ... return Promise.resolve(inputRefusedV1(0, "undeclared-action", detail)); }`
- NEXT (line 80-83): `if (binding) return;` on a second match and no else branch. Silent.
- Port: 1 file. `inputRefusedV1` already exists in NEXT (`E/🏛️ShellHost/🎯️input-ledger/🟦️.ts`).
- Depends on: none.
- Confidence: verified (grep).

**4. Sent edits that the journal has not written yet are dropped by a count heuristic.** `E/🏛️ShellHost/🚑️guest-recovery/🟦️.ts` class `GuestUnwrittenEditsV1`, caller `E/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`.
- Noticed: after a crash or restart, the last typed changes are missing from the document.
- LIVE: `/** ✍️ Retains sent edits until every exact mutation identity is confirmed in a durable archive. */` with `written(ids)` deleting exact ids.
- NEXT: `if (pending === 0) this.edits = this.edits.filter((edit) => !edit.admitted);` (count only).
- Port: 2 files. Needs the backbone parser (`parseDocumentBackboneTransportMessage`, `documentBackboneAtomicDigestV1`) from the framework package; check exports first.
- Confidence: unverified (store pending-count semantics and journal ack were not read).

**5. A live-lane cleanup fault latches forever and ends every later turn.** `P/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs` `plugin_step_live_cleanup_cell` and new `runtime_live_cleanup_take_fault`.
- Noticed: an editor whose background cleanup stalled stops responding or loses unsaved work after later turns, and only a reload recovers it.
- LIVE: `/// 🩹️ A fault of the live lane ends the cleanup job it names and nothing else: it is taken once, the lane's debts are cleared`
- NEXT: only `PriorOutcome` clears the latch; all other causes `return Err`.
- Port: 1 file plus the new test `🧪️tests/🩹️live-fault/`.
- Scope caveat: Rust in the reactor. Counts for the website only if the website runs this reactor (wasm). Not checked.
- Confidence: verified on both sides.

### Dead editor or hang

**6. One failed GLB blanks the whole 3D window.** `E/🌐️World3dHost/⏳️mesh-loading/🟦️.tsx` (`WorldMeshAsset`, `MeshFaultBoundary`, new in LIVE).
- Noticed: one broken model turns the whole 3D window into "render error", not just that object missing with a retry.
- LIVE: `static getDerivedStateFromError() { return { failed: true }; }`
- NEXT: only `<Suspense key={url} fallback={null}>` (`E/🌐️World3dHost/🟦️.tsx` ~466, 474). The only boundary is `ShellFaultBoundary` around the whole surface (`E/🗣️Interpreter/🔌️surface-bridge/🟦️.tsx` ~232).
- Port: 3 existing files plus new `mesh-loading/` and `status-rail/`. The boundary alone is about 20 lines and standalone.
- Confidence: verified (grep on both sides).

**7. WebGL context loss leaves the 3D view dead with no notice.** `E/🌐️World3dHost/🎮️canvas-device/🟦️.ts` `useWorldCanvasDeviceV1`, `E/🌐️World3dHost/🌤️view-environment/🟦️.ts` `watchWorldContext`.
- Noticed: after a GPU reset, driver crash or laptop wake, the 3D view goes blank or frozen until the window is reopened. LIVE shows "GPU unavailable" with a retry.
- LIVE: `canvas.addEventListener("webglcontextlost", lost);` with `event.preventDefault()`.
- NEXT: no `webglcontextlost` listener anywhere in the framework (grep), and no `view-environment` or `canvas-device` folder.
- Port: 1 existing file plus 2 new. The watcher is standalone. The notice depends on the boundary pattern in item 6 (same idea, not a hard dependency).
- Confidence: verified (absence checked).

**8. Huge GLB models freeze the page during outline.** `E/🌐️World3dHost/🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts` `glbOutlineCreaseDegreesV1` (~line 100) and the outline function (~119).
- Noticed: adding or opening a large GLB makes the app unresponsive for seconds, with no progress.
- LIVE: `return triangles <= 20_000 ? 1 : triangles <= 500_000 ? 30 : null;` The docstring says a huge model gets no edge scan, "which also spares the edge scan that would stall the page".
- NEXT: `edges = new EdgesGeometry(object.geometry);` with no budget and no crease angle.
- Port: 1 file. Standalone. The crease rule also stops curved surfaces going black.
- Confidence: verified (grep).

**9. Drive keeps the lane for the full grant while a host job is outstanding.** LIVE `P/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts` (`SHARD_TURN_AWAITING_DRIVE_MS = 4`, line 63), used in `.../🧵️shard-worker-source/🚦️request-beats-and-drive-pacing/🟦️.ts` line 47 (`Math.min(budgetMs, SHARD_TURN_AWAITING_DRIVE_MS)`).
- Noticed: a long operation (import, media load, export) sits at a stuck percentage while the UI is responsive, then jumps.
- NEXT: `const driveDeadline = originalDriveSource.deadlineUs;` with no awaited-job bound. Constant absent (grep).
- Port: 3 files (`message-handler`, `request-beats-and-drive-pacing`, `contract`).
- Confidence: verified (grep).

**10. A stale request actor's teardown can kill its replacement.** `E/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts` `createRequestActor`.
- Noticed: a program that was reloaded or switched stops answering its buttons or commands until reopened.
- LIVE: `const requestActorId = \`${pluginId}#request-${nextRequestActorId++}\`;` (plus `retiring` and `cancelled` checks).
- NEXT: `const actorId = \`${pluginId}#request\`;` (one id per plugin). Old teardown cancels the new actor.
- Port: 1 file. Standalone. Callers keep their signature if `isPublished` stays optional.
- Confidence: verified on both sides; the interleaving is inferred from code, not run.

**11. A pending command backlog starves the successor request.** `P/🌉️component-bridge-source/🟦️.ts` `poll`, with `PENDING_STARVATION_PERIOD` and `pendingTurns`.
- Noticed: operations stop advancing while commands are queued; the editor shows busy.
- LIVE: `const waiting = pendingTurns > 0 && (pendingTurns - 1) % PENDING_STARVATION_PERIOD >= PENDING_STARVATION_AFTER;`
- NEXT: `observeTurn(...)` counts only when `commandIngress.tag === "idle"`, so the counter resets while commands are pending.
- Port: 1 file. Standalone.
- Confidence: diff verified; trigger reasoned, not reproduced.

**12. Payload page grant not renewed when a job's original caller is driven.** `J/👷️worker/🎟️authority/🦀️.rs` `drive_original_caller` (`cx.renew_payload_page_grant();`).
- Noticed: unverified. A long import or load may pause for a turn.
- NEXT: the line is absent here, though `renew_payload_page_grant` exists in NEXT's `J/⏱️context/🪟️facade/🦀️.rs`.
- Port: 1 line. Depends on whether `StepContext` is built fresh per turn; not checked.
- Confidence: unverified.

### Wrong display

**13. Gzip core fetch does not check the HTTP status.** `P/📦️distribution/🗜️cores/🟦️.ts` `gzipCoreLoader`.
- Noticed: a missing core shows a "incorrect header" or decode error, not the HTTP status (for example 404).
- LIVE: `if (!response.ok || !response.body) throw new Error("Component core fetch failed (" + response.status + "): " + url);`
- NEXT: `const bytes = response.body.pipeThrough(new DecompressionStream("gzip"));` with no check.
- Port: 1 file.
- Confidence: verified on both sides.

**14. One view's assembly refusal replaces the whole render.** `P/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs` new `refuse_view`. Rust.
- Noticed: one oversized or broken panel makes the whole screen show an error instead of only that panel showing a notice.
- LIVE: `/// 🩹️ A view the guest cannot assemble fails alone: the refusal is logged under its body key and a notice takes the view's place.`
- NEXT: `Err(source)=>self.pending.retain_render_failure(source, cx)` for the whole surface.
- Port: 2 files plus `refused_view_tree` in `semio_plugin_window_transient` (outside this partition, not traced).
- Confidence: verified on both sides; a Rust scope caveat as in item 5.

**15. Browser-actor results are acknowledged to the guest even when the shell did not show them.** LIVE `E/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/publication.ts` (`publishAcknowledgedInputV1`).
- Noticed: a command reports success in the program, but the shell shows no change.
- LIVE: `if (status !== "applied" && result.outcome !== "rejected") throw new BrowserActorPublicationUnconfirmedV1();`
- NEXT: `await publishBrowserActorResult(actor, result, effectOwner, ...)` with the return value ignored.
- Port: about 4 files, including the retained-actions API (`acknowledgePublication`, `releaseOperationCompletion`), which NEXT does not have. The shell change alone does nothing.
- Confidence: verified on both sides.

**16. The inspection panel is forced open again on each UI refresh.** `E/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts` `inspectionRevealsV1`.
- Noticed: close the inspection panel, and it reappears on the next refresh or tab switch in that dock.
- LIVE: `return shownPath.length === 0;`
- NEXT: `if (!panels[located.anchor]?.visible) dispatch({ type: "SET_PANEL_VISIBLE", ... value: true });` inside an effect that depends on `refreshUi`.
- Port: 1 file. Standalone.
- Confidence: verified on both sides.

**17. Second and later picked files fail as "busy" while the first load still runs.** `E/🏛️ShellHost/⚡️host-effects/🎟️selected-file-operations/🟦️.ts` `SelectedFileRegistryV1.idle`, caller `.../📥️document-load-effects/🟦️.ts`.
- Noticed: picking three files for one import imports the first and shows "failed" for the rest.
- LIVE: `await registry.idle(plugin, receiver);` with a distinct busy notice.
- NEXT: `if (slots.has(receiver)) return undefined;`, reported as a generic `action-file-failed`.
- Port: 2 files. Needs `subscribeOperationTerminals` (present in NEXT) and the `endedWithoutLoad` bookkeeping in the same change.
- Confidence: code verified; the overlap is inferred, not run (unverified for user impact).

**18. Canvas stays at the old resolution after the window moves to a display with another scale.** `E/📐️Canvas2dHost/📏️backing-store/🟦️.ts` `watchCanvasPixelRatio`, used by `E/🖌️Paint2dHost/🟦️.tsx` (~1090).
- Noticed: paint on a laptop, drag the window to an external display with different scaling, and the canvas looks soft.
- LIVE: `/** 🖥️ Detects display scale changes even when the canvas keeps the same CSS dimensions. */` with `matchMedia(\`(resolution: ${view.devicePixelRatio || 1}dppx)\`)`.
- NEXT: `watchCanvasPixelRatio` absent (grep); only `resizeCanvasBackingStore` is exported.
- Port: 2 files. Standalone.
- Confidence: verified (grep).

**19. A picked selection stays painted after the guest drops or refuses it.** `E/🌐️World3dHost/🔗️instance-selection/🟦️.ts` `forgetDroppedWorldPickV1`, `WORLD_OVERLAY_COVER_TIMEOUT_MS = 5000`, caller `E/🌐️World3dHost/🌍️scene-lanes/🟦️.ts`.
- Noticed: deselect an object in the document, hover the 3D view, and it is selected again. Or a refused pick stays highlighted.
- LIVE: `export const WORLD_OVERLAY_COVER_TIMEOUT_MS = 5000;`
- NEXT: `forgetDroppedWorldPickV1` has no caller, and the timeout is absent.
- Port: 2 files. The "forget" part is standalone. The timeout needs LIVE's cover model (`advanceWorldOverlayCoverV1`), which is a larger port.
- Confidence: verified on both sides.

**20. An unchanged example is kept as a new document copy on every start.** `E/🏛️ShellHost/🚪️program-retirement/🟦️.ts` `programRetirementKeepsDocumentV1`, caller in `E/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`.
- Noticed: the document library fills with copies of the same untouched example after each restart.
- LIVE: `return touched && Boolean(localDataDir) && parentDocumentId !== null;`
- NEXT: `return Boolean(localDataDir) && parentDocumentId !== null;`
- Port: 2 files. Needs `programHistoryProjectionV1` (already imported in NEXT scope file).
- Confidence: verified on both sides.

**21. History room state is not reported (fill percent, read-only, refused peer changes).** LIVE `S/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs` `history_read_only`, `history_full_percent`; `K/📜️history/🦀️.rs`.
- Noticed: after a long session, edits stop being kept or a collaborator's change does not appear, with no warning.
- LIVE: `/// 🔒️ Whether the document holds more history than can be edited here ... every new change is refused.`
- NEXT: absent (no `history_read_only`, `admits_identities`, `peers_refused`). Only `historyLaneNoticeV1` exists.
- Port: about 8 files. Partly a redesign (NEXT uses `document-too-large` as a save-failure code). Needs the causal primitives in `🔨️modules/📡️replication/🔗️causal/🦀️.rs`.
- Confidence: verified on both sides; port size is an estimate.

**22. Original stock is stranded when activation fails before adoption.** `P/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts` `loadActor` (`adoption`, `acquireOriginal`), plus `.../📨️message-handler/🟦️.ts` sending `original-activation-unadopted`.
- Noticed: after a failed plugin load or reactivation, the document's background work reports no budget and stalls. A reload is needed.
- LIVE: `if (kind === "activate" && adoption && !adoption.adopted ...) { self.postMessage({ kind: "original-activation-unadopted", ...`
- NEXT: `createActorApi(..., originalAdmission, ...)` takes the admission by value. No `original-activation-unadopted` branch in `request-transport`.
- Port: 5 files. The host-side branch needs the shard-client message type from the same change.
- Confidence: verified on both sides.

**23. Unpublished child emission panics in Drop instead of retiring.** `P/📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs` `retire_unpublished` and the two `Drop` impls. Rust.
- Noticed: a refused or failed child command crashes the plugin instance rather than showing a refusal.
- LIVE: `fn drop(&mut self){ if std::thread::panicking(){return} retire_unpublished(...) }`
- NEXT: `fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()), ...)}`
- Port: 1 file. May overlap the already-ported "containment of refused commands"; check before porting.
- Confidence: verified diff; the crash path is from code only, not run.

**24. Second file of one pick is not separated from the first: chunks can interleave.** LIVE `K/🗄️file-open-import/🟦️.ts` `PickLifecycle.apply`; consumer `E/🛠️ShellHelpers/🎞️media-import/🟦️.ts`.
- Noticed: pick two files in quick succession; the import is a mix of both, or the wrong file appears.
- LIVE: `if (!pick.current()) throw new Error("import-pick.superseded");`
- NEXT: no `PickLifecycle`, no pick sequence. Depends on the `importPickBegin` action, which no app definition in either tree declares, so impact on BIM is unverified.
- Port: about 6 files.
- Confidence: code verified; BIM impact unverified.

### Slowness

**25. Fit reads every vertex of every instance.** `E/🌐️World3dHost/🔍️view-fit/🟦️.ts` `worldFitBoundsV1` with the `BOXES` cache.
- Noticed: "zoom to fit" or auto-fit after a large import takes a long, unresponsive moment.
- LIVE: `export const WORLD_FIT_VERTEX_BUDGET = 2_000_000;` (above the budget, each mesh's 8 corners are used and cached).
- NEXT: `for (let at = 0; at + 2 < vertices.length; at += 3) {` with no budget or cache.
- Port: 1 file. Standalone. Magnitude not measured.
- Confidence: verified on both sides.

---

## Notes: not in the top 25

- **Trace User Timing always published** (`🔨️modules/⏱️trace/🟦️.ts`, `refreshHopTimeline`). LIVE returns early when `hopTimelineEnabled` is false. NEXT always calls `performance.measure`. Verified. Minor slowness. NEXT's header calls the always-armed choice deliberate, so this reverses a documented decision.
- **Plugin descriptor tags not validated** (`K/🛂️descriptor-admission/🟦️.ts`, `validPluginTags`). Verified on both sides. Impact unverified.
- **Plugin version pins parsed through `Number`** (`K/🕸️plugin-graph/🟦️.ts`). LIVE strips leading zeros and compares segments as strings. NEXT loses precision above 2^53. Very unlikely to matter. Verified.
- **Browser document storage** (`S/🌐️browser-store/`, 9 modules, plus `S/👷️worker/📁️folder/🌐️browser/`). This is a feature port, not a fix: second-tab handoff, 423 open-elsewhere and 507 quota mapping. Not counted. Its failure text ("The folder refused the write") is a real wrong display for a second tab, but the port is about 12 files.

## Not read or not covered

- `🖱️ui/🧱️elements` (all 150+ files): not read.
- Store Rust engine (`⚙️engine`, `🚪️io`, `🧩️composition`, `🔄️sync`, `🧾️document` hydration, `🧵️operation-wire`): not read beyond history accessors.
- wgpu `.rs` targets (`E/🐚️Shell/🎯️targets/🧊️wgpu/`, `E/🗣️Interpreter/🎯️targets/🧊️wgpu/`, `E/🌉️ProgramBridge/🎯️targets/🧊️wgpu/`, `E/⚙️EngineCanvas/`): skipped as not browser-bundle code.
- Large Rust diffs in the plugin folder (reactor typed-operations, plugin-app-impl, jobs typed-operations, declaration natural-file, reactor poll-kernel-turn, instance publication): not read in full.
- Entries over 40 changed lines in `A` (PluginRuntime `handle-turn-drive`, ShellHost `document-transfer-tabs/scope`, `host-effects/document-load-effects`, Interpreter `node-tree` and `input-views`): skimmed only.
- `B` World3dHost `instance-layers` (gumball snap-back hold), `pointer-and-drop/active-utility` (pointercancel engagement abort), `paint-and-projection`, `gumball-math`: only doc comments read. Possibly missing fixes.
- `K/activation-registry` (205-line rework), `K/plugin-source`, `K/media-jobs` (beyond PickLifecycle), `K/contributions-json`, `K/notice-labels`: not isolated as fixes.
- "Only in LIVE" (409 entries, mostly new features) were not reviewed. "Only in NEXT" entries are 9 and were not checked individually, for example `S/👷️worker/🫥️volatile-folder` and `S/📦️blob/📄️pages/closure.ts`. They may be removed fixes.
- Excluded by the brief: tests, stories, fixtures, `node_modules`, `target`, `.cache`, generated files, tickets.
