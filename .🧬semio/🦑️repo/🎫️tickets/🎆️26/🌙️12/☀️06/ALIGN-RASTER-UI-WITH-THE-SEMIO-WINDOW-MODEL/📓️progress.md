# Raster window model progress

The Composite body now shows a paint surface with its interaction feedback. The app tool picker controls layer selection, pixel selection, paint, fill and sampling. Pan is scoped to the window where it is enabled. The app tool picker exposes shared paint settings, including target, brush parameters, foreground and tolerance. The addressed window owns its camera and zoom, and each Composite instance owns its pixel selection merge. Inspection supplies the document operations that previously appeared inside the canvas, including selections, masks, filters and transforms. The Navigator wheel and pan target its own camera. Its primary gesture sends a separately addressed command to recenter the linked Composite, and its viewport outline uses the linked camera and extent.

## Verification

- The local React fallback ran the owning Vitest configuration through the repo tool registry. All 111 tests in the focused input-ledger, Composite editing and Navigator camera suites passed at 04:02 CET. They include the clean body assertion, tool-driven wand and sampling fixtures, layer marquee input, gesture cancellation, split register behavior and independently calculated Navigator camera coordinates.
- An expanded local React run also covered shell option locks and action-window scoping. All 171 tests in 5 suites passed again at 04:14 CET, including Navigator keyboard camera and recenter routing.
- The fleet file runner previously fell back locally after the content store returned 503. It later timed out on the Composite suite. The local wrapper used the owning Vitest policy, exhaustive test discovery and two workers, and the latest run took 4.43 seconds.
- Native checks are still in flight. Initial nested-file dispatch could not identify the owning Cargo target. The correctly named WGPU project run timed out on an earlier source cut. The obsolete modes check reached compiler capacity admission and was cancelled to release its leases. The editor check obtained orchestration capacity and captured source digest c37c89976cd3. The native WGPU project run is still in the governor. A zero-write Rust parser pass succeeded across 29 source and test files. The check and descriptor build still need a native verdict for the latest source.
- The open playground serves the previous, verified Raster component. The canonical prototype browser descriptor command has been started under repo capacity admission. Publishing and opening the redesigned component still depend on that build, descriptor verification and runtime checks.

## Capacity and timing

The machine has 10 logical CPUs and 16 GiB of RAM. It had 32.1 GiB of free workspace storage at 04:07 CET. Three Terra High agents handled guest commands, window ownership and WGPU. Terra Low agents audited the contracts, workflows and current integration. The repo governor admitted parallel renderer and editor work as memory permitted. The editor build reported five local slots and sixteen fleet slots. The compiler-cache collector reclaimed about 3.3 GiB after the image reached its capacity floor. The separate read-only cache scan was cancelled once the automatic reclaim unblocked the build. The clean skill preserves the managed build-cache partitions and the current open ticket's generated files. The browser descriptor is waiting for its own capacity. The remaining time depends on guest compilation and component publication, so there is no verified finish time yet.

## Navigator capture fix

The render pipeline already had an opt-in linked-window capture, but the editor wrapper did not forward it. Raster now opts in for the Navigator body, and the editor wrapper forwards the requested Composite ID to the capture stage. The resulting peer snapshot supplies the linked camera and extent. This change postdates the in-flight c37c89976cd3 editor check, so the rebuilt guest still needs mounted and browser verification. The mounted regression now dispatches a real Navigator recenter command, checks the WindowConfig publication, and reads all three camera scopes after the dispatch. The owning mounted test and WGPU attachment project are running through repo admission. The repository reports about 28.5 GiB free with the remaining compiler units held by active builds. The host governor is throttling those builds under memory pressure.

Navigator recenter and Composite selection-merge updates now require the retained path that can publish to the addressed window. A direct invocation without that authority reports a routing fault. The WGPU test reached graph admission, and the mounted test and descriptor jobs remain live in the capacity queue.

## Navigator drag parity

WGPU now previews Navigator panning in its own surface and commits its camera on release. Recenter uses one app command per primary drag and sends the final position, matching React. The extended React run passed 171 tests in 5 suites at 04:27 CET. The previous WGPU job had waited on a live older graph generation for over eight minutes and used a source cut predating this change. It was cancelled and the new sources were submitted through the governed native Cargo test route for the owning package, without the project graph.

## Remaining checks

- Compile the current Raster editor, native WGPU paths and shared render snapshot changes. Run the exact-instance config, retained command and selection jobs with their owning Rust targets.
- Confirm the Inspector commands apply and settle through the shell, including cancellation for large selection and crop work. Verify settings and actions with two split Composite instances and one Navigator.
- Regenerate and verify the tracked component descriptor with the owner command, stage its Wasm and native output as appropriate, then exercise the canonical dev Raster build from the published component.

## Development speed

1. Give focused tests an indexed map from nested source files to their owning Rust package, target and filter. The failing routes for included modules should reject quickly and print the correct owner invocation.
2. Materialize the exact package dependency closure in the repo source snapshot. Focused runs here repeatedly scanned or cloned about 182,000 entries before reaching the compiler. Keep snapshots immutable and content-addressed, and reuse unchanged dependency closures across local and fleet runs.
3. Publish and pin normal playground dependencies separately from guest code. A single Raster change should rebuild one guest and its descriptor, then reuse the existing renderer and parser artifacts in the dev loop.
4. Put a small shared contract fixture in the editor and run it against both hosts. It should independently verify tool scope, window-utility isolation, exact-window camera changes, cross-window commands, and clean canvas content before the full playground build.
5. Expose live scheduler diagnostics by job with owning agent, phase, reservations, elapsed wait and cache result. Single-flight admission for identical jobs and prompt fallback on known content-store failures would avoid duplicate queued builds.


## Retained window settings and dev preview

The browser dev server is still running at `http://127.0.0.1:6068/`. The Demo opened, both Composite and Navigator tabs displayed their content, and the preview was left open on Composite. This smoke test used the last available browser guest and descriptor.

The retained reducer now publishes field-level updates. Recenter writes position, zoom writes magnification, selection merge writes its mode, and a window resize writes extent. Camera operations also mark the addressed camera initialized. The window config owner applies and reverses only the submitted fields. The reference diff follows the same field boundaries. This protects independent settings when a retained job publishes against a newer revision.

The shared JSON fixture covers interleaved settings, recentering, zoom and resizing, and reversal to the initial state. Its replay passed in Python, and the repository's pinned rustfmt parsed all three Rust source files. The Rust regression also checks tagged JSON and binary operation round trips. The owning modes and command crate test run is live in session 30571. The mounted camera and WGPU jobs captured earlier revisions. A fresh published browser guest and hands-on regression remain required.


## Browser and mounted build recovery

The framework now resolves the window-config authority from the typed Recenter Composite command. Its exact destination remains valid when Navigator takes focus after the linked Composite was rendered. The mounted camera regression explicitly switches focus to Navigator between render and dispatch. The pinned Rust formatter parsed the changed framework and Raster sources.

The earlier mounted test failed during source admission on the Zoom module path. That path now resolves to its owner. A newer combined run reached the 32-file command crate limit and reported 33 files. Recenter now mounts in the existing second command crate. Combined mode, command and mounted tests restarted in session 5104.

The live capacity code briefly refused every repo invocation because a concurrent edit declared `light` twice in one scope. The evaluator preserves separate lightweight-request and graph fallback predicates. The existing capacity reservation test passed. The descriptor build used the standard repo command after the 10 GiB outer reservation sat in the queue for 35 minutes. It published browser support and subsequently failed on Hub Cargo lock validation. The lock has changed in the shared worktree since that attempt. Locked offline metadata is running in session 97489. The long WGPU run remains live in session 99554 and is waiting for compiler memory.


## Navigator target stability in React and WGPU

Both hosts retain the linked Composite ID when a pointer gesture begins and send one recenter command when it ends. An intervening link change now applies to the next gesture. Keyboard recenter still uses the currently displayed link. WGPU ends the pan or recenter route it started, even if Pan was toggled during the gesture.

A shared fixture switches the link between press and release. The React Navigator suite passed all five tests against the updated production host. The WGPU regression uses the same link IDs. The live WGPU job has reached compilation of the renderer dependency closure and uses an earlier source snapshot. It still needs a follow-up check against the latest host change.

The standard descriptor build is queued in session 86445. Offline Hub lock validation and the restarted combined mounted suite are also queued, while the existing dev preview remains available. The host reported swap activity and insufficient managed memory with other active builds. The helper-agent turn reached its service usage cap. There is no verified finish time while the jobs are waiting for grants.


## WGPU tool activation and refresh

The native shell now changes the app's active-tool register when a tool tab or shortcut is pressed and applies explicit guest assignments without clearing any window utility. Operation application starts from the mounted session's live state, so a guest assignment survives the result's older captured view. A user utility press earns a refresh for the addressed window body and its chrome.

The shared fixture covers tool presses, repeated guest assignments, switching tools, clearing, and preservation of the existing window utility. The React window action panel suite passed all 33 tests. The native regression is submitted in session 55027. The fleet route refused the Linux run because its reader could not establish worker readiness. Local builds remain governed by the memory queue while the earlier renderer test proceeds.


## Live window topology

React now builds the guest window roster from mounted layout instances in refresh and dispatch. On first refresh it reads the layout seed. A mounted empty layout has no addressable windows. A close refreshes surviving window bodies, including Navigator when its linked Composite was closed. Focused spawned apps use the same mounted layout rule. WGPU now publishes its dock's live app windows to the guest, while preserving the declared-kind roster for dock controls. The native lifecycle test verifies removal and normalized focus. Raster's link-selection fixture covers a closed Composite and the case where no Composite remains.

Four React renderer suites passed 109 tests after the change. The focused mounted-window suite passed all 16 tests, including a real React layout-hook check for the closed Composite case. A separate TypeScript check is running. Native mounted tests and browser descriptor generation have moved past capacity admission into build work. The previous Hub lock refusal did not recur at the start of the retried descriptor build. The standalone Cargo metadata probe refused its unissued compiler ingress, so it provided no lock verdict.

## Command routing and shared tool settings

The native shell projects an app or mode command's actual originating window into the guest view. A panel command uses the panel view, and a command from a closed window is refused. Raster now declares the settings shared by painting tools and the Inspector as app commands. Composite selection merge and camera controls remain window actions. The mounted test sends the app-owned Navigator and brush commands through the declared-command endpoint, applies the window-only selection option, and reads back both Composite scenes and their projected options.

The current React Navigator suite passed all five tests, including delivery of the captured Composite target through the command port. The fleet could not provide an eligible worker, so the repository ran it locally. The earlier WGPU attach snapshot finished with 71 passes and 10 failures. Its Raster regression read a numeric coordinate as text. The assertion now reads typed coordinates. A native follow-up run for Raster painting, Navigator input, the window roster and scoped command routing initially failed because the selected framework sub-workspace excludes the test owners. The retry uses their declared root workspace in session 33673. Two unrelated EngineCanvas freshness tests now close their owned packets during teardown. The older failure in populated Flow surface close still needs a current run.

At the latest check the browser dev server returned HTTP 200 on port 6068 and still served the previous guest. Descriptor generation in session 89749 published browser support and is compiling the descriptor emitter. It moved past the stale policy and dependency export that delayed earlier attempts. The active build will establish whether a fresh browser guest can be published. Once activated, the repository receipt identifies its module bytes and source by artifact and source content digests.

Pan leaves the window's actions and options available while it handles that window's gestures. It uses the framework's Utilities section and its localized label. The native command path also retires the owned view roots when it replaces or finishes a command's window projection. The pinned Rust formatter parsed the source changes leading up to these checks.

The older TypeScript compiler request was cancelled after 18 minutes without admission. Its 4 GiB request was ahead of the current native verification run and neither could proceed under the host's available headroom. The latest browser Navigator suite had already passed on a source snapshot that still matched the live files it read. A full TypeScript check remains pending.

## Browser build priority

The fresh descriptor emitter finished compiling. Its browser guest needed a 23.1 GiB compiler-image reservation, with 4.9 GiB kept free. Three native tests held projections of another 12.8 GiB. I cancelled those test runs to release their reservations. Compiler units already recorded remain reusable. The guest build moved past disk admission immediately afterward, and the repository reclaimed 3.8 GiB from superseded compiler units. Native verification will resume using the current source once the guest build relinquishes its reservation.

The combined Raster test run refreshed the Raster artifact workspace Cargo lockfile before it was cancelled. The resulting 25 insertions record local framework dependencies and the Raster mode test fixtures' dependencies. The served browser activation still identifies the previous artifact, whose digest begins with `3cf29138391b`.

## Native viewport and keyboard parity

WGPU now submits the actual Composite viewport extent with the exact source window and controller on attach, resize and owner change. It suppresses identical reports and leaves Navigator's own dimensions out of the report. The shared viewport rows cover initial measurement, fractional sizes that round to the same values, resize, a different Composite and return from Navigator. The native test checks the bounded queue refusal and retry. The React Navigator suite passed all five tests against the same six viewport rows after the fixture moved into the renderer's source snapshot. Python independently reproduced those six rows.

Keyboard Sample Color now moves the pixel cursor in WGPU. Enter reads the selected layer and sends the same foreground command as pointer sampling. The new native tests cover repeated Enter, readiness, Alt, mask target and the exact command window. Both native changes need a compiled run.

The browser guest compiler is using local cores and resumed reusing cached units after recompiling a concurrently changed Store input. The first remote-only TypeScript attempt timed out during upload to g1-m03. A second worker refused placement, so neither attempt reached the compiler.

## Repo launcher recovery

The native frontend started passing a registry handoff that the installed bootstrap launcher rejected as a command. New CLI and repo MCP calls failed, including the recommended install command. I used the standalone repo seed to run the repository's verified launcher installer into the ticket's generated directory. The old installation exposed its seed with a symlink and the current installer requires a physical executable. I atomically replaced the symlink with the verified seed and preserved the old versioned binary. The generated folder records the prior link target. Both an ordinary CLI tool call and the repo MCP capacity query passed afterward. The browser build ran through the repair.

## Browser build cost

The Raster composition links several complete Stdio artifact crates for its file capabilities, including DWG, GIF, SVG and TIFF. The single-plugin browser build consequently spent time compiling Stdio graph, animation and drawing dependencies before staging a Raster component. A narrower capability boundary with end-to-end import and export coverage would let routine Raster development reuse the existing codec artifacts. Format coverage should stay in the acceptance tests when measuring this change. The build telemetry counts retried units along with completed units, so a compile count by itself does not establish a percentage or an ETA.

## Browser compilation retry

The browser build reached the Raster editor's mode crate and stopped on two Rust 2021 edition errors in the Brush and Bucket option builders. The builders now assemble their control lists before creating the group. The pinned formatter parsed both as Rust 2021. Session 87787 retries the canonical browser build with the previous run's compiler cache.

The viewer crate finished compilation at a 1,971 MiB peak. The current build policy reports that measurement without refusing the unit. The compile-memory test suite exposed existing ledger overages in the Raster editor application and composition, plus an outdated expectation for a separately declared BRep host allowance. No budget exception remains. Profiling the viewer and editor's generic app instantiations is the path to reducing those peaks. TypeScript projection regeneration was deferred while the browser build retries.

The first retry found seven newer dependencies of the descriptor emitter and started rebuilding that helper again. I stopped that duplicate helper build and started session 73387 with the repository's published-emitter option. The pin identifies the executable and its owned compilation receipt and index. It reuses the already built helper while compiling the Raster guest from the current source, including the Rust 2021 fix. Publication and activation still need to demonstrate that the descriptor matches the browser guest.

The pinned-emitter run verified the emitter receipt, selected the warm Rust lane and then refused its disk allocation before starting any compiler units. It required 7,729 MiB inside that lane and reported 5,907 MiB after reclamation. Session 5417 asks the lane selector for at least 8 GiB. I cancelled the queued native keyboard test when its memory reservation would have delayed the browser guest's grant. Its Rust test still needs to run.

The 8 GiB request admitted the browser compile. It reused 448 compiler units and continued with local and fleet slots. The current React pixel-editing suite passed all 54 tests, and its 14 source files remained unchanged on the live tree. The dev server still returned HTTP 200 on the previous activation while the new guest compiled.

## Browser component publication

The prototype build linked and staged Raster in 1,794 seconds. The build summary recorded 1,072 unit events, 896 reuses and zero failures. The canonical descriptor and the descriptor in the stage directory are identical. The component receipt identifies Wasm SHA-256 `5a7b21c26a4bfa64d064e2afe03c948e6062dcf3c5b418da2845058766299ab5`. It publishes nine editing tools, the Pan utility in each window kind, and camera and selection actions with the expected window scope.

The narrow dev-package activation route refused a direct launch because it requires the original caller capabilities. The workspace dev command supplies that authority. It is starting a separate React test instance while the previous preview remains available on port 6068. The focused native test run started after Rust linking completed so it would not compete for the Wasm link grant.

## Development speed priorities

1. Narrow Raster’s import and export dependencies to codec capabilities with explicit contracts. Measure the warm single-plugin build before and after, and preserve each supported format in fixture-driven acceptance. The 1,794-second publication included unrelated Stdio construction and schema crates as well as Raster.
2. Make compilation, description, activation and preview consume one immutable, digest-addressed publication record. A single-plugin preview should select a published component, refresh its activation receipt and serve it without rerunning the descriptor emitter. Put the active guest and source digests in the preview itself so everyone can verify which build they are testing.
3. Publish one small renderer-agnostic Raster journey. Replay shared fixtures against React and native WGPU and run a browser smoke against the actual guest. Cover a split Composite, app-wide Brush, window-local Pan, Navigator targeting and retargeting on close, and selection and sampling. The old browser probe still depends on an in-canvas Painting toolbar that this work removed.
4. Profile and split compiler-heavy app assembly through domain boundaries. The editor app peaked at 2,945 MiB and the composition peaked at 2,045 MiB. Both exceed the 1,536 MiB library budget. Track one-thread peak memory alongside warm build time so additional parallel jobs can fit on 16 GiB machines.
5. Preflight tool bootstrap, fleet availability and projected disk and memory before opening a compiler lane. Report the missing requirement and automatically select a viable local or remote lane. Keep validation scoped to a consistent source snapshot so edits elsewhere in the shared worktree do not invalidate a running check.

## Live React preview

The first startup after component publication exposed a dev bootstrap bug. It reused a shared receipt that covered Raster but named the previous module digest. The boot path now verifies the current module and support bytes before reusing a receipt. Its focused test passed all three cases. A second canonical dev run refreshed activation, verified the staged component, and started a private React preview at http://127.0.0.1:62554/. The prior preview stayed available while it started.

In a clean desktop browser session, Demo rendered in Composite and Navigator. The Tool panel exposed all nine editing tools. Brush size changed from 24 to 25 and remained 25 after moving focus through the window layout. Composite Pan toggled on while Navigator Pan stayed off. A real Composite drag exposed a guest refusal for both camera updates and the initial viewport measurement. The error says the config emission lacks one exact captured ViewModel window authority. The canvas preview moved during the drag, while the guest did not accept the camera. Navigator did not recenter in that test. The browser test therefore has not passed the camera and Navigator acceptance cases.

A separate live session lost its plugin handle after a concurrent ShellHost fast refresh. Opening a clean browser session restored the images and accepted the Brush command. The held preview is still running while the session lifecycle and guest authority fixes are being investigated.

## Camera authority and shell lifetime follow-up

Raster now declares an exact window target for viewport, selection merge, camera, zoom and Navigator recenter. The guest admits that target’s config partition before it mounts the command. Finishing a pending partition for one window also no longer reports another window ready. The six changed Rust source and test files parsed with the pinned Rust 2021 formatter. Browser publication session 28352 is rebuilding the guest. The current dev server on port 62554 still serves the first published component. I stopped the older preview on port 6068 to free its compiler reservation.

The shell’s owner cleanup now survives an effect replay and still retires resources after unmount. Its focused test passed with six assertions. The targeted type check was still pending at its time limit. The current native WGPU test run uses local and available fleet compiler capacity and has not produced a test result. The current browser preview returned HTTP 200 after publication started. A second browser connection timed out before it could exercise another Brush stroke.

## Native component boot finding

The next publication succeeded after one retry. The compiler linked the first attempt, but publication refused it when `schema-document-index.json` disappeared from the live worktree during its source check. The retry selected a different compiler lane. It staged Wasm `a166d963b6a221f488c2d0b55286ab78a96a89a98cd6d0eecbba320150a08aca`, whose source receipt matches all four production authority files. All four module files in the new private preview matched those staged bytes.

In that exact guest, Composite and Navigator both rendered at http://127.0.0.1:58653/. The first viewport measurement now gave the specific refusal `UnsupportedOwner: declared Window config target has no registered owner`. The real component uses the original native registrar. Raster’s declaration left its config owner sequence empty, while its separate test constructor registered Composite and Navigator. The original declaration now registers both persisted config owners and retains the Composite transient owner. The next publication uses a managed immutable source snapshot and the local compiler fallback. Focused native renderer testing is also queued.

The mounted-window, window-action and Navigator React suites passed on the current source. All seven window-authority fixture rows matched an independent SQLite query. These checks cover routing and configuration expectations. The deployed guest’s camera and Navigator still need a clean live run after the original registrar is published.

The build telemetry should distinguish a final compiler unit waiting for a suitable fleet worker from one actively leased to a worker. In this run the summary counted one unit on the fleet before a worker had been acquired. The compiler log showed a ten-minute local fallback deadline. The retry with `SEMIO_OFFLOAD=never` and an immutable source snapshot is a clean local route when that worker class is unavailable. The scheduler should choose it promptly once it has evidence that there is no compatible placement.

The native compiler admission tests and browser publication compete for a single disk and memory budget. A task should reserve its remaining expected writes and machine memory by phase. On cancellation it should release that reservation immediately and retain verified unit-cache results. The browser build started after its native sibling released the allocation. The worker itself was responsive and had disk space for either build.

## Owner registration published

The managed browser build compiled and published the corrected native registrar from source snapshot `2f85b5b4b4bd`. The staged module receipt identifies Wasm `38a6842263b51c0e392e517e287564145937e40d9af3447ec57f9927e6243812`, and its source list records the current registration file byte for byte. Six of 24,821 recorded inputs now differ from the live worktree. None belongs to the host–guest contract roots. The canonical dev launch is running with the existing explicit stale-component serve policy for this immutable build. The prior preview remains available during the rollout.

The canonical Raster React prototype started at http://127.0.0.1:65383/. The preview returned HTTP 200, and all six JavaScript and Wasm files in its private module matched the staged publication. The Demo rendered in both windows. Composite wheel zoom changed its image extent and the Navigator viewport outline. An off-center click in Navigator moved Composite and its viewport outline after the guest acknowledged the action, with no browser warnings or errors across these checks. The browser remains open with hot reload disabled for the live smoke test.

The targeted native Paint test reached repository source admission but the command failed with `Attempted to assign to readonly property` (reference `97447995`) before reaching the test binary. The native test remains unverified.

Selected the Demo’s Backdrop pixel layer and painted with the app-wide Brush. The shell showed in-progress work and a Cancel control. The finished stroke appeared in Composite and Navigator, and History recorded the layer and ten points. Cmd+Z appended an Undo history entry. The stroke remained visible in the immediate screenshot, so Undo requires a separate check. The previous preview on port 58653 has been stopped. The current preview remains open.

Composite Pan could be enabled while Navigator Pan stayed unchecked. A drag after the utility activation settled moved Composite without moving the Navigator image. A drag immediately after the toggle still reached the previously armed Brush, so the activation timing needs a regression check. The undo event restored the saved document after reloading the same tab, confirming a live canvas invalidation issue. The focused native retry was admitted with one of three requested compiler jobs while the development server and other fleet jobs retain their memory grants.

### Current preview launch

```sh
SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground raster react prototype
```

A second native runner retry failed with the same read-only property reference before the test binary, even with persistent workers turned off. The process library’s diagnostic schema defines `SEMIO_FAULT_DETAIL=1` for the throwing frames. The retry with diagnostics enabled uses the Semio backend and selects the Paint package by name.

Controlled follow-up verified live History Undo after a 90° rotation, plus Brush Undo, Redo and keyboard Undo after the corresponding history event. The earlier apparent live redraw gap did not reproduce after waiting for event publication. The browser reported one `raster.stroke.window-required` worker continuation refusal during this sequence. The final Demo has its original image and selection restored.

The scheduler sample during the latest native retry reported 10 cores, 16 GiB RAM, 6.5 GiB available memory, normal pressure and a load of 4.88. The native retry reserved 3,374 MB for two compiler jobs after admission. The browser remains available while agents investigate the utility handoff and history warning. Keeping these checks concurrent uses the available grants without evicting the interactive server or competing fleet builds.

## Native and window-input verification follow-up

The React shell option-locks suite passed 45 tests on snapshot `9bfd6560b79d`. The fleet store was full, so the repository ran the suite locally. The Semio backend passed source admission and began compiling the focused native Paint test after the default backend failed twice with the same read-only-property error. The native serve-existing check found no published renderer executable. A separate browser WGPU dev route is starting while the React preview continues serving HTTP 200.

The history warning came from feeding a document-level BaseMoved refresh to the retained stroke worker without a captured Composite window. A refresh with no stroke now settles before that window check. Ordinary stream and commit operations still require the captured window. The corresponding guest publication is queued under local execution with a pinned descriptor emitter and immutable sources.

The Pan defect is a real synchronization gap between the shell’s synchronous per-window register update and the mounted canvas projection. The implementation is exposing the authoritative register read to all three window placements and checking it at the gesture boundary.

The shell suite took 13.1 seconds to execute and the complete command took 171 seconds. Of that wall time, about 120 seconds were spent waiting for an unrelated broken package-collection test before the immutable snapshot was captured. A durable improvement is to apply edit-health waiting to the selected source closure at snapshot admission, with a separate fast path for files that cannot affect the requested test. The snapshot and test result can still report unrelated live changes without delaying execution.

The first Pan guard did not pass the live repro. Vite served the updated input guard and mode-window register reader. A rapid Utility click followed by a canvas drag still produced a Brush stroke, which appeared in both windows after the worker completed. Canvas document and asset witnesses returned to their original values after Undo. This narrows the issue to the production input path, including any delay between the shell receiving the utility intent and writing its authoritative register. The later Pan drag moved Composite and left Navigator’s image fixed.

The browser WGPU route reached Rust compilation after generating boot inputs. Its renderer build runs on one compiler slot under the current memory budget. The focused native Paint test is still compiling. The corrected Raster guest build has published browser support and is taking its managed source snapshot. All three running handles were polled before this update.

The native Paint build compiled 226 units locally before reaching a test compile error. The dashed marquee test called `BezPath.segments()`, which this repository’s owned geometry type does not expose. It now counts `BezPath.path_segments()` and retains its existing three-run assertion. The entire native Paint library suite is queued on the warm Semio lane. This change only touches the test.

## Live renderer identity check

The current Pan transition implementation passed the focused Navigator and pixel editing suites, 7 and 55 tests respectively, with all 39 source inputs unchanged during the run. The same-tab reload still reproduced the stray stroke. To distinguish an input bug from stale frontend code, the renderer now exposes its window utility reader and input decision beside the existing canvas data witnesses. A direct Vite request returned the new fields with `Cache-Control: no-cache`. Both canvas roots in the reloaded tab still lacked the fields entirely, including the unconditional scene utility field. The old preview therefore gives no evidence about the new transition implementation. A fresh React process and origin are queued while the original preview stays available. A production-path interpreter integration test is also running.

Attach a source identity to the browser’s actual renderer instance and its component artifact. The dev HTML freshness banner and a direct JavaScript response attest what the server can send, while the smoke test needs evidence of what the mounted canvas actually executed. Recording both identities with the test result would surface this discrepancy before repeated manual gestures.

Fresh React origin `http://127.0.0.1:54442/` mounted current source: both Raster roots reported the correct `window:raster-*` context and a reader. Pan activation and pointer input then reported an exact production fault: `utilityRegisterCell is not a function`. The focus-and-input stage uses the cell locally and returned the utility generation and writer but omitted the cell from the assembled shell core. This explains why direct context tests passed before the live route did. The established preview stays available while that port is wired.

Both production handoffs are now present. On fresh React origin `http://127.0.0.1:54442/`, with Brush projected and Backdrop selected, an immediate drag during Composite Pan activation recorded `pending: true` and `blocked: true`. Canvas document and asset witnesses were unchanged. After projection caught up, the next drag recorded `pending: false` and `blocked: false` and moved only Composite. Navigator retained Brush in its projection. The reverse transition to Brush also blocked an immediate drag safely and preserved both images. Browser console showed no warnings or errors across the sequence. The interpreter integration suite additionally passed all eight cases, including exact production-path reader scope and retained action provenance. The updated preview replaces port 65383.

## Retained selection and immutable WGPU verification

The real Marquee gesture supplied a valid integer-valued extent, but the dynamic browser pack always encodes JavaScript numbers as `F64`. Raster’s native selection boundary used an integer-carrier decoder even for those dimensions. The local bounded integral extent decoder now serves validation and ownership transfer together, preserves the existing 16,384 limit and rejects fractions, nonfinite values, negatives and strings. The earlier failure fenced the guest instance, including unrelated input, until a fresh actor was opened. Actor recovery is under separate verification.

In the clean actor, Inspector Select All ran several hundred progress units and exposed Cancel. Cancellation reached the settled state without enabling selection-dependent Mask or Crop. A second Select All finished and enabled both commands. The mask operation is currently admitted and appears as a cancellable Raster task.

The original WGPU build’s publication path detected the live `job/context/testing/caller` digest changed and started another compile. I stopped only that owned launch and started the supported Raster WGPU prepared source-cut route with local compilation. It will bind the renderer and the corrected guest to immutable sources. The other native Paint and history guest processes continue. The retired-cache dry run proposed no removals.

Mask From Selection finished and the Inspector showed Layer mask checked. Explicit Crop Pixels accepted 256 × 256 and published identical new layer dimensions and the asset key in both Canvas hosts. Two live Undo operations restored the initial extent and absent mask. I restored default crop dimensions and requested Deselect in the test session.

Sample Color, Bucket and Eraser now have live coverage in the same React preview. Sample Color picked `#ff344f` and both Brush and Bucket displayed it. Bucket produced a new matching asset across both canvases, and the Eraser removed visible pixels before undo restored the original assets. Restored the foreground to `#2878dc`.

The full native Paint retry compiled 22 units and reused 245, then reported the old `segments()` error again. Its same-agent materialized source path contains `segments()` while the live test contains `path_segments().len()`. This is a snapshot/lane discrepancy. The independent retry uses the Semio backend with a new agent lane and will be checked against its materialized file before using the test result.

The browser worker now fences both turn and frame Polls after a reported terminal semantic fault, before reentering the native guest. This preserves existing paid retirement. It prevents repeated stale authority errors but does not reopen the activation. The worker regression was resubmitted after the first run timed out.

The new native Paint lane file exactly matched the corrected live source SHA-256 `53593967343290a749ad378e56bf7654bb7634caaee5b303fef83de18ffc3d57`. I will use this lane’s result to evaluate the native tests.

### Development speed evidence from Raster verification

A focused two-second suite waited 266 seconds for host admission. Its first frozen run walked 182,696 files and its strict follow-up hit the shared snapshot lock. A scoped live run with unchanged owned source hashes then proved the regression. A separate WGPU lane captured a module reference without its sibling file and failed after lengthy source admission. Build lanes should share an owner-scoped immutable receipt that includes each referenced module and relevant lock entry, then reuse it across test files and Cargo companions. Preflight cross-file module resolution before scheduling compiler units. Source refresh, dependency bootstrap, and compiler admission should report separate timings. Even lockfile-only Cargo can start a 346 MB bootstrap subprocess on this host, so the reserved scope should cover tool setup and release before launching a warmed lock-only operation. These changes would remove repeated full inventory and late source-mismatch failures while keeping immutable publication boundaries.
