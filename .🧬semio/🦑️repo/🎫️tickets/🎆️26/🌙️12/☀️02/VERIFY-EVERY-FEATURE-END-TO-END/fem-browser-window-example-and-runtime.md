# FEM windows, examples and outstanding runtime checks

## Verified browser workflows

The corrected FEM 3D nodal-load suite passed startup and all three sequential edits. The load changed from −5000 to 7000, its degree of freedom changed from Tz to Tx, and its node changed from n20_l1 to n00_g. The first generic inspection sweep missed the latter two controls before the stable tree selection check was used.

Both window and example suites completed with all 21 verdicts passing, nine in FEM 2D and twelve in FEM 3D including startup. Both can hide and restore Results, close it, reset the layout, and reopen it. The 3D Model view changed while the separate Results camera stayed fixed. Both apps cleared the document with No example and reloaded a solved Demo. The 3D app also loaded and solved Concrete Forest and House.

The camera report gives the later 3D Viewer rerun ten passes, including left drag and pan, with the same guest core as the current React previews. That run used port 6089. The original two failures are superseded for that guest and repaired renderer path. [Viewer evidence](fem-camera-verification.md)

The entity creation and deletion suites are still running across both React editors. Both have passed the reference-protection check and a physical keyboard Delete from the canvas. The utility, tree and camera suites are also running.

## WebGPU physical verification

The Windows PowerShell preview helper originally parsed the Unicode path using the system encoding and refused a broken positional argument. The helper now has a UTF-8 byte order mark for that Windows host. Its Vite origin on port 6124 returned HTTP 200, and its asset proxy on port 6125 served the Wasm renderer, FEM guest and frame worker. The renderer on disk is 135,585,271 bytes with SHA-256 df3034880fae48eefa843a5d4a480a33d10db2d6d8f5ba25e99ca4de17ac1748. The issued guest receipt binds raw Wasm SHA-256 ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c. This is a separate WebGPU baseline from the React previews. The physical replay pins both identities and requires settled Results and a measured deformation change.

## Other native and product lanes

Bitmap and Grid2D native retries are queued behind the exact current Grid3D, FEM axis and WFC cancellation owners of the warm native lane. The queue checks their process identities before starting three focused locked tests. The Hub backup task has reached graph scanning and has yet to start the backup drill. The Stdio preparation, native receipt and conversion preparation contracts passed 13 tests and 143 assertions. [WFC handoff](wfc-bitmap-grid2d-sequential-retry.md) · [Stdio evidence](stdio-focused-verification-2026-12-04.md)

The FEM Results component rebuild is continuing through its selected dependency graph. The native Results regression remains active. The canonical FEM 3D React dev command is waiting for its live component publication owner. [Results replay](fem-results-source-return.md)

## Renderer timing on the restored WebGPU previews

The 3D physical replay verified the renderer and issued guest identities, reached its first frame at 63.0 seconds, then observed an accepted Dead Load caption and a 1.92177-unit nodal displacement. The Results panel click was recorded at 93.0 seconds, the scale field appeared at 250.6 seconds, and the keyboard edit was dispatched at 451.6 seconds. No browser errors were recorded through that point. Geometry acceptance after the edit remains pending. The 2D WebGPU origin is also running. Its exact physical test reached the first frame at 114.1 seconds and is waiting for the accepted solve caption before comparing pixels.

The 3D first-frame sample recorded 102,406 worker ticks, 2,191 queue submissions, 2.80 seconds in two shell refresh observations, and 2.56 seconds in 17 retained exchange observations. The parallel 2D sample recorded 437,164 worker ticks and 13,780 queue submissions, with 1.73 seconds in two shell refresh observations and 1.54 seconds in 17 retained exchanges. These are accumulated timing buckets through sampling. The panel and input delays require stage-to-stage work and wake attribution beyond the first-frame buckets.

The React deletion suites have passed physical Delete and Backspace from the canvas and tree, plus Inspector deletion of a node and an element, in both dimensions. The transform utilities displayed the gumball and passed every checked option hide/restore check in both editors. Default FEM 3D Editor left drag did not orbit in the broad camera sweep, while Transform-armed left drag and the viewer's left drag passed. The renderer's gesture law reserves the selection utility's left drag for marquee. A focused browser check is measuring the active utility and actual before/after camera state to disambiguate its default configuration.

## FEM dev preview check

Both running dev browser entry points returned HTTP 200 on December 4. FEM 2D serves on localhost:6248 and FEM 3D on localhost:6249. The focused 3D browser replay also booted and passed click selection, modifier selection, and Shift-drag marquee checks on the running preview. These previews use the previously verified locally staged core. The fresh managed guest build is still in progress.

## WebGPU deformation controller identity

Both exact physical WebGPU replays booted, solved, and reached the Results scale interaction. The issued guest logged the authored scale descriptor as fem2d-play or fem3d-play. The contract expects s.fem.fem2d@1/*#editor or s.fem.fem3d@1/*#editor, respectively. Current source uses the canonical factory. The replay stopped at the controller assertion, leaving post-edit geometry acceptance unverified. A separate boot against the newer staged guest received HTTP 404 for the managed receipt, which the local staging path does not issue. Retry against a managed publication.

## Unarmed FEM 3D camera routing

In the original physical replay the utility overlay reported Select with no pressed tool and the camera stayed at [24, -20, 14]. The Transform tool moved it to [11.4474, -20.8862, 22.3333]. The React shell now publishes null for an unarmed utility register and for a non-Fill tool mode after clearing utility state. This preserves the gesture law's unarmed orbit route. The focused physical replay checks the before and after camera vectors. Native WebGPU routing uses its own gesture state and requires independent verification.

The focused camera replay passed after the change. All three measured cases changed the camera position: initial unarmed drag, drag after Escape, and Transform-armed drag. The independent camera and selection matrix passed both left-orbit checks and Shift+drag marquee, with 11 passes and one skip for unexposed Lasso Select.

## FEM 2D actions with Direct Select armed

The 3D authoring and deletion matrix finished with 42 passes. The 2D tools/tree matrix finished with 32 passes. The 2D authoring/deletion run had 30 passes and ten failures. The separately verified Add Region cases account for one of the ten. A focused browser reproduction confirmed a different problem for Clear Selection, Select All and Set Selection Mode: the correctly located model action row inherited pointer-events none even though a selected entity was present. The pane disables non-framework actions whenever the active utility disallows actions, and the authored default Direct Select set that flag to false. The manifest now permits actions while any FEM 2D selection utility is armed. Pan and Transform retain their utility lock. The fresh managed descriptor must be reissued and the physical palette replay rerun. Add Bar form activation still needs an independent replay.

The React action pane now also supplies disabled state to the existing Tree row API. When a utility intentionally locks an action, the row exposes aria-disabled and its activation guard stays in place. The earlier failed physical probe exposed only CSS pointer suppression, which presented the inert row as enabled to accessibility tools.

A fresh Add Bar browser replay passed with both nodes, section and material named explicitly, and zero browser errors. The isolated action succeeded; the earlier form timeout occurred in the combined run.

The React accessibility fix passed 30 focused DOM and renderer tests and a separate Chromium replay. Translate Selection, Clear Selection and Select All exposed inherited aria-disabled through their tree item; the physical hit target was the row's label, and the previous selection remained intact while the old descriptor still gated the actions. This verifies the disabled-state semantics. The separate default-selection permission change remains pending a reissued guest descriptor.

## FEM 2D Inspector Focus replay

The fresh mounted React replay selected ridge, manually zoomed, then clicked the Inspector Focus button. The canvas changed after 1,305 ms with no reported console errors. The obsolete member-value case is now represented by distinct Member Wx and Member Wy checks in the current matrix.

## Mounted Model Utilities and palette replay

The FEM 2D Model Utilities button ended at y=1000 while the footer began at y=971. Chromium hit the footer's Display control at the center of the Utilities button. A focused DOM test also reproduced that embedded shells did not receive their own bands on initial mount. Layout now registers these measurements under the attached shell root, with two distinct embedded shell fixtures and scoped cleanup. The scope change passed the three focused Layout tests, while a second physical browser replay still demonstrated overlap. Runtime geometry showed direct App and Mode mounting bypassed the existing Canvas stage even though Layout published the correct 29-pixel clearance. The shell now mounts the successful application within Canvas. The follow-up Chromium replay measured the button at y=947–971, hit it by pointer, and opened Direct Select with the footer still starting at y=971.

The independent palette diagnostic used the real keyboard path to unarm Direct Select on the older issued FEM 2D artifact. With that utility unarmed, Clear Selection, Select All, Translate, Rotate and Scale all passed. Their model effects were observed without browser errors. The test which keeps Direct Select armed still needs the freshly issued descriptor containing the selection permission change.

## FEM 3D selection granularity

The old matrix addressed the presentation label as its action identity and passed without staging the granularity fields. A new browser replay submitted the exact setInteractionGranularity action with domainId and granularityId, then ran Select All. The Node scope selected 16 nodes and the Element scope selected 16 elements, matching the document counts and the Inspector's entity kind. The runtime exposes this choice through Select All, so comparing a field in the World3D DOM projection was the wrong oracle. The matrix now checks both kinds and counts. Its 2D and 3D transform cases also use only the dimension's declared arguments, including the numeric 3D rotation axis.

The first complete Layout suite passed 12 of 14 cases. Desktop short page and the full-width open-panel case hit their 30-second limits during the busy host run. Neither produced a geometry assertion failure. Those two cases are being replayed separately. A combined 3D matrix run passed both camera checks after the Canvas stage change. The following palette check inherited a deliberately armed Transform from the preceding camera test and its action was gated. The granularity check now starts on a fresh page to establish the default tool precondition before running its commands. The separate physical 3D granularity test had already verified both kinds and complete counts.

The final combined Chromium replay passed all four rows after the setup repair: FEM 3D boot, unarmed orbit, Transform-armed orbit, and exact node and element granularity through Select All. The measured camera response was 189 ms unarmed and 110 ms with Transform armed.

The isolated rerun passed both Layout cases that exceeded their limits in the full run, with the original timeouts. All 14 cases now have passing evidence across the two runs. Chromium independently verified the actual FEM 2D footer and Model Utilities geometry.

An exact fresh Chromium replay on the replacement core 9e8e962e… reproduced the armed Direct Select failure. The browser opened the Model Utilities menu with a real pointer hit. With Direct Select pressed, Clear Selection remained disabled. The independently emitted descriptor and served canonical JSON both encode allowsActionsWhileActive: false for Direct, Marquee and Lasso. The current FEM 2D factory derives permission from UtilityCategory::Selection, so the existing staged replacement does not verify this source change. No descriptor or receipt was altered to make the test pass.

The full armed replay resolved all eight requested controls and found all eight disabled, including Set Result Display in its Results window, with zero fatal browser errors. The runner now compares the served descriptor with the verified staged descriptor and records the exact editor utility policy before the browser replay. The authored permission states, where Select allows actions and Transform remains modal, still need a component built after the source change.

The earlier raw build ran from 06:39:57 to 08:28:26 UTC. The selection utility source was edited at 07:40:22 UTC. Cargo did not timestamp individual editor compilation lines, so its finish time alone cannot establish what the editor crate consumed. After the WFC build released the warm store, a fresh FEM-only Cargo build began there. The retry fixed the ticket launcher's Windows TOML argument quoting. The watcher requires a different raw SHA-256, independently emits its descriptor, verifies the served core and descriptor, and drives the armed palette in Chromium. Scope is the locally issued React replay. Managed WebGPU still requires its authentic managed receipt.

## Results palette and window-local tools

The exact replacement guest declares Direct Select as an independent initial utility in both Model and Results. Clearing Model's Direct Select did not unlock the Results action. Clearing Direct Select in the Results window hit the real Utilities button at the correct footer clearance and allowed Set Result Display to switch Dead Load to Live Load with no browser errors. The first successful palette check saw a pixel change while the new solve was still Pending. The shared matrix now verifies the exact sourceId argument, a new converged or selected-case result, and a changed settled image. Both dimensions are in the exact-component replay.

The stronger 2D run observed the exact Live Load residual 2.184e-10 after the Results palette command, compared with initial Dead Load residual 5.639e-9, and the settled image differed. The test still returned a failure because the Source control is displayed in a docked toolbar outside the Results tabpanel. The action remained scoped to the Results window, and the visible Source read now uses its actual accessible combobox. A fresh exact replay is running with that corrected oracle. The 2D and 3D editor previews verified the same locally staged core before boot.

The corrected 2D replay exited zero on the hash-verified replacement. The Results palette selected Live Load with exact sourceId live, changed the convergence residual from 5.639e-9 to 2.184e-10, and changed the settled image. There were no browser errors. In 3D the earlier replay likewise changed Case: dead to Case: live and changed the settled image, but its previous Source selector forced a timeout and a failing verdict. The corrected 3D replay is in progress. The fresh-build gate also refused the exact older 2D descriptor before launching Chromium because all three selection tools still disabled actions.

The corrected 3D replay also exited zero on the hash-verified replacement. modelPaletteHasIt=0; effect after 1348 ms; via palette; args=[sourceId,mode,modeIndex]; execute 2345 ms; console errors 0; Source "Dead Load" -> "Live Load" (id live); settled after 660 ms from "Case: dead" to "Case: live"; settledImageChanged=true. No fatal browser errors were recorded. Both settled Results palette cases now pass on these exact locally staged bytes. The 2D replay cleared only the Results window’s initial Direct Select; the fresh-build armed-tool coverage remains separate.

The focused selection policy replay also exited zero on the hash-verified replacement guest, with Model's Direct Select cleared. Single selection kept one node after Shift+click and Multiple selected both authored nodes. Set Granularity followed by Select All selected exactly 12 nodes and nine elements in their respective scopes. Both runs reported zero browser errors. The fresh armed-tool check remains pending.

The 3D selection-mode replay exited zero on the same hash-verified React guest, with Model Direct Select cleared. Chromium loaded the Demo in 60.4 seconds under current host load. Single selection kept one element after two pointer hits; Multiple selection showed three distinct elements after the modifier-assisted picks. Both action executions reported zero browser errors. This verifies 3D selection policy through the palette with the initial utility cleared; the fresh-guest armed-tool replay remains pending.

The retained component ff03782ada4d8fb2def29aca8b19383799cb1ea455fcb0b33938cf4e1c9d34e5 passed the isolated 3D Chromium replay on port 6268. The served 179,340,684-byte core and all four Preview 2 imports matched the verified stage. Changing scale from 300 to 500 preserved the Model coordinate [8, 10, 5.6] and matched the independent displacement vector within 1.0681e-15 scene units. The probe additionally required the static caption to settle before it proceeded to the editor checks. The browser then verified support Tx true to false, solid height 0.5 to 0.4, pressure 800 to 1800, and a restored Dead Load combination term, with all four reaching Case: dead. It assigned Verification Section to a member and verified the assignment after reselection. Both edit probes and the combined runner exited zero. The settled captions do not demonstrate a separate new job for each of the four edits. The fresh-rebuild and managed WebGPU proofs remain open.
