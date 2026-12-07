# Layout progress and finish estimate

Checkpoint 6 December 2026 at 08:38 UTC / 09:38 CET.

## Implemented and verified

- Layout routes document commands, history and clipboard at application scope. Blueprint owns Select and Transform and their gesture state. Page and camera are addressed to their individual windows. The canvas command console and engagement entry were removed. Editor Preview and Viewer use the same retained renderer. The native Viewer Page test passed on sealed snapshot `095f7a868d4a` and proved that the command publishes to the addressed window only. Its build took 182 minutes, with the assertion taking 0.40 seconds. A current-source native Viewer check is running on `26cef45386fe`.
- Earlier independent checks passed 24 text and image pixel comparisons, 12 cancellation cases, eight refusals, and five media source cases. The new browser journey checks that Preview and Blueprint paint the same edits and Undo/Redo, while Select and Transform stay on Blueprint. Its runner plan and syntax passed. Chromium execution is pending.
- The macOS clipboard path now has a bounded native helper, Shell worker transport and original-invocation custody through asynchronous Paste. Synthetic macOS helper tests and shared text-binding fixtures passed. A managed native WGPU runtime typecheck is running on `1f7ea1f9c344`. The current runtime and window-session path still need executable checks.
- Layout's retained Clipboard package can prepare Copy and Cut from the original selection, and has test-first coverage for the typed Paste receiving lifecycle. Its schema fixture passed independent AJV and gl-matrix checks. The job still needs dispatch integration. Windows reader source and its synthetic test harness parse. Windows Rust checking requires a Windows target, and the launcher harness needs a Windows runner. Windows registration, Linux bounded system clipboard support and platform runtime checks remain.

## Build problems and fixes

- A previous browser Wasm linked after about 95 minutes, then descriptor emission rejected four absent transform cancellation proofs. All 28 declared proofs now match the preflight.
- A later cut failed the per-crate source cap. Clipboard scanning, packet wire encoding, export-source custody and rich-text rendering moved to bounded packages. The current live preflight found all 31 production closures under 262,144 bytes. Mutations has 4,799 bytes of headroom and has exceeded its advisory compiler memory cap.
- The shared engine and Viewer used a graph surface type at the scene API boundary. Both call sites now use the scene API type. Inspection Panels now declares its direct Engine dependency. The browser build just replaced the cut that exposed the final two errors. Its result is pending.
- The usual repo launcher rejected commands and its repair entry. The installed repo launcher restored execution. Scoped lock settlement lets Layout take an immutable source cut while unrelated lockfiles change. Earlier remote build requests returned HTTP 413, 503 and 507. Managed jobs continued locally and reused available fleet cache entries.

## Expected finish and risks

The next milestone is the first verified Chromium result. Allow **roughly one to two hours from the browser retry's 08:37 UTC start**, or **09:37–10:37 UTC / 10:37–11:37 CET**, if the repaired cut compiles, links and emits its descriptor. This is a planning window based on the prior 95-minute link path and recent failure timing. The build has yet to confirm cache reuse and final-link admission. The five ready journeys cover Editor, cross-window Editor, Viewer Page, Viewer Camera and Viewer Fidelity.

A reliable date for full end-to-end completion is still unavailable. On the critical path are live retained Copy, Cut and Paste with cancellation, current native Viewer and WGPU execution, cross-platform system clipboard verification, and a Chromium run on a genuine painted Drawing archive. The final coverage pass also needs package and exchange commands and applicable per-window actions. The next compiler or browser result can move the estimate. The main risks are another late shared-interface error, link memory admission, and clipboard custody issues during cancellation or window changes.

## Resources

At 08:36 UTC the host had 10 logical CPUs, load 5.6, normal memory pressure, 6,863 MB available of 16,384 MB with 4,709 MB above the broker floor, and 31.35 GiB free disk. The broker showed two running entries and no waiters in the gap between browser builds. That sample does not establish full CPU or memory saturation. The previous cut registered brief memory-guard suspensions and the older native Viewer link peaked at 4,404 MB. The new browser reservation targets 3 CPUs and 4,096 MB. The current Viewer and WGPU checks are separate managed lanes. Local work uses three execution agents for retained Clipboard, native Viewer and focused Windows verification, plus main integration. Read-only agents already mapped ownership, acceptance gaps and build admission. Extra full builds would compete for final-link headroom. The disk is above reclamation watermarks.

[Browser publication details](layout-browser-publication-gate.md) · [Native Clipboard details](layout-native-clipboard-publication.md) · [Development-cycle improvements](development-cycle-improvements.md)

## 09:36 UTC / 10:36 CET checkpoint

### Progress and fixes

- Application commands, undo and redo use shared publication. Blueprint owns Select, Transform and canvas input. Page and camera state are addressed to their windows. Add Frame now targets the active page and new page, frame and dropped-image IDs come from their originating operation. The registered command fixtures parse and the independent ID vectors pass. Actual browser confirmation is pending.
- The fourth sealed browser cut passed source-cap checks for 31 production packages, all 28 cancellation checks, four Store schema input checks and the 112-row bilingual history label check. The earlier attempts exposed missing generated Store inputs, a fixed-size history label table that drifted, and a Cargo diagnostic path bug that retried an unchanged failure. The path fix passed 48 suite tests plus two adjacent tests.
- Browser compilation was held for 616 seconds by the disk reservation. The managed collector then recovered 7.3 GiB and Cargo admitted the requested 18.7 GiB of writes with 31.4 GiB available. The separate source-snapshot dry run found one live root and zero reclaimable entries, so its native Viewer source was preserved. The next acceptance step is already queued against the final sealed publication and its hashed Wasm and browser inputs.
- The historical native Viewer Page test passed. The current native check reached the Viewer and failed on an untyped decoded scene in the Drawing fixture. An explicit `Canvas2dScene` annotation is in place and the native lane is retrying. The WGPU clipboard check remains in progress. The Windows reader is mounted and its cross-target metadata resolves. The bounded X11 text-transfer parser passed three standalone Rust tests and six independent UTF-8 cases. Its adapter and live X11 integration remain open alongside Wayland and native Windows execution.
- Six Chromium journeys are armed for this publication, covering Editor, Editor window ownership, Viewer page, camera and fidelity, and STEP/IDML exchange. Linked-asset placement and genuine Drawing archive playback have their own acceptance paths. The original-export work-budget regression and raw linked assets in Package ZIPs still need real acceptance. The Package source scanner and retained clipboard changes have focused evidence, with live routing and output still to complete.

### Timing and next risks

The previous estimate started its clock at the first browser retry. By 09:36 UTC that run had gone through three failed source cuts and a disk wait. The final cut's usable build window began around 09:35 UTC. Budget **the next one to two hours, around 10:35–11:35 UTC / 11:35–12:35 CET, for the first Chromium result**, conditional on compile, link, descriptor emission and browser boot. This planning range uses the previous approximately 95-minute link path. Cache reuse and the final link duration remain unmeasured on this cut. The next compiler failure or confirmed Chromium run will revise the estimate.

Full end-to-end remains undated. The critical unresolved paths are real browser export and multi-window playback, current Viewer and WGPU execution, live retained Copy/Cut/Paste with cancellation, and host clipboard evidence for Windows and Linux X11/Wayland. Viewer playback also needs the genuine child Drawing archive. Watch for direct compiler errors on the new cut, link admission, and actual asset or clipboard custody failures during interaction.

### Resource use

This host has 10 logical CPUs and 16 GiB RAM. Browser has a managed 3-CPU and 4-GiB request, and the WGPU check uses one Cargo worker. Three Terra High agents now cover Viewer, X11 transport and retained Clipboard in parallel with root publication and integration. Terra Low exploration and audits informed the ownership map and acceptance gates. The 09:35 process sample captured the transition out of disk admission with spare CPU. Full CPU or RAM saturation is unverified. For this period, the binding constraint was disk admission, so duplicate full compiles would have used the space the canonical build needed. Earlier fleet attempts encountered HTTP 413, 503 and 507. Local managed execution continues and can reuse eligible fleet cache entries.

[Development cycle improvements](development-cycle-improvements.md)
