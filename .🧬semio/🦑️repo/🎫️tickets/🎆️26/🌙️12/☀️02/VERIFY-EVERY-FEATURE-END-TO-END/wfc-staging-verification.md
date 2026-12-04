# Exact WFC component and descriptor staging

The WFC archive replay exposed a stale checked-in descriptor. It routed Pin Slot as a Graph window action even though the built guest owns it as an artifact command. The first corrected replay used an independently emitted descriptor and a separately verified restaging step. Both dimensions then passed solve, role switching, archive export and restoration. [Browser archive evidence](wfc-browser-archive.md) [Solve and Viewer evidence](wfc-2d-execution.md)

The ticket's fresh browser runner now invokes the pinned native emitter with the selected raw component before staging. The emitter checks the component and emitter digests before its run, verifies both again afterward, and records the exact component, Pack and JSON digests. Browser staging checks all three input hashes before loading the descriptor, compares the emitted JSON to the canonical semantic Pack, and verifies the raw component and staged descriptor again before publishing the local activation. The stage record binds the component, descriptor, and activation inventory. Reused stages must present this record and match the same verified bytes.

The [language-neutral fixture](wfc-exact-input-fixture.json) tests one valid triple and one mismatch for each of the component, Pack and JSON. SQLite independently derives whether the observed triple matches the emitted one. The test originally failed on the missing exact-input verifier and now passes eight assertions.

The first full run through this bound route passed on port 6168. The pinned emitter produced the same canonical descriptor digest, `afcc4f155f83cbf8d7e4a8efb3f322b1450ec383141f045f9c33824085ae00e5`, from the same raw WFC component used in the prior replays. Fresh materialization recorded the established activation digest `e6046d7f3c10271f2177aea5d4f2e9b8f4e9fdfe91222ee9e620b6e69a5178d5`. Chromium solved the actual example in English and German and passed Viewer → Editor → Viewer. The runner verified all three served cores before and after the replay and exited zero. The separate SQLite check verified the actual 2D rendered colors and legal edges from this run. [Bound browser runner](wfc-verified-browser-probe.mjs)

A real staging invocation with a different input file and the emitted WFC descriptor proof failed with the exact component mismatch. It created no staging directory.

The warm WFC Cargo fallback has started a separate build with the panel projection repair. Its new log is `wfc-browser-component-panel-progress.log`. The bound replay above already staged the original component during that build's admission. A new component will require its own emitted descriptor and a fresh stage before it can verify the corrected terminal panel presentation.

FEM and WFC now share the [exact component input reader](exact-component-input.mjs) and pinned [native emitter entry point](describe-exact-component.mjs). Both preview assemblers check the verified descriptor bytes they pass to the canonical finalizer. The combined file and integration suite passed 4 tests and 22 assertions. In a physical HTTP probe, a partial FEM stage returned 404 for its unverified local Wasm and for missing local files, even though its upstream answered 200.

## Completed FEM fallback route

The exact-descriptor and preview isolation suite passed five tests with 32 assertions. A completed local stage served the expected component and descriptor bytes through real HTTP sockets. An incomplete stage returned no mixed or partial response, and the identity test distinguished local preview bytes from an issued managed package. This suite uses synthetic inputs to verify the proxy contract. Current product guest execution remains a separate browser acceptance run.

## Preview 2 imports are local to the complete FEM stage

A real HTTP regression requested the sibling Preview 2 import URL emitted by the generated component. The earlier proxy forwarded it upstream even when the stage was incomplete. A completed stage also returned upstream bytes with the wrong media type. Both cases failed before the route fix. The updated tests passed three cases and 24 assertions. They cover JavaScript media type and exact local bytes, withholding incomplete and missing shim files, descriptor binding and the absence of an issued receipt on a local stage.

The preview stages the existing patched vendor package with the component and resolves only its exact package path locally. The local browser runner verifies every relative Preview 2 import over HTTP before launching an interaction test. A stage-only replay with the available 175,754,400-byte historical FEM component is active. The newly compiled guest still needs its own 2D and 3D runs.

A second physical regression altered the staged component core after writing a valid completion record. The previous proxy returned HTTP 200 on the Preview 2 route and trusted the stale record. At startup the proxy now recomputes the staged core and descriptor Pack digests and keeps both plugin and shim routes closed if either file is missing or differs. The final proxy suite passed four tests and 32 assertions. The browser runner also compares each real imported shim response with the staged file.

The stage-only product replay completed with exit 0. The pinned emitter ran against the 175,754,400-byte historical component `bf2c2e002b2a29403e3a7d06c8665499d8103d90e4462dbccf09a9cdec39d939`. Its staged descriptor Pack digest was `8e11d42f130bc52fd403f6cade8bb844e06462ab5092cdf0892ae36def48af4b`, and the first served component core digest was `6ca122b31b23cb8597ec2097aa555e3f1b550bd688aeb856963f13debda4bb37`. All four generated relative Preview 2 imports returned JavaScript with byte-for-byte matches to their staged files over the actual loopback proxy. The local receipt URL returned HTTP 404. This exercised real descriptor emission, Wasm materialization and proxy serving. The run deliberately used the historical component and ended after HTTP verification.

[Reproducible browser runner](fem-run-local-browser.mjs)

The replay then reopened the verified historical stage by checking the exact raw component and descriptor Pack. The 2D and 3D descriptor entries both name their canonical editor controllers. The 2D replay server returned all four exact shim imports before the WGPU Chromium interaction started. The runner schedules the 3D replay after 2D, and the newly compiled guest still needs its separate interaction run.

The live 2D replay reached a real Chromium child on the verified local proxy. For subsequent runs, the interaction runner now writes initial evidence during artifact transfer, after digest verification, and once navigation has loaded the shell. These checkpoints distinguish slow startup from a guest or renderer failure. The geometry and pixel comparator self-check passed. The already-running 2D replay retained its original instrumentation.

The stock WGPU 2D replay reached browser navigation and verified the historical stage's real core and shim bytes. The worker then refused the unissued guest at its normal receipt check. The request to `🧾️receipt.json` returned HTTP 404 and the worker reported `worker-boot-failed` with `plugin.descriptor-invalid`. The old readiness wait hid that error behind a 240-second timeout. Subsequent interactions poll readiness through the existing fatal-worker detection and recognize boot faults immediately. The 3D React geometry replay uses the same verified local stage on a separate port and the normal React host. The managed package remains the path to stock WGPU acceptance.

The 3D stock WGPU replay subsequently recorded the same explicit HTTP 404 receipt refusal after verifying the core and renderer hashes and loading the shell. Both initial runs preserved their four-minute locator timeout in the test result. A focused repeat now asserts the real boot fault is the actual test failure, with no first-frame milestone. The isolated React geometry replay remains a separate run. The current physical source-closure verifier also passed again with the surface at 257,435 bytes.

The receipt-refusal regression passed in real 2D Chromium. It verified the expected core and renderer in 25.008 seconds, loaded the shell by 31.250 seconds, and reported the exact HTTP 404 receipt error with no first-frame milestone. The first historical React 3D geometry replay exited after 183 seconds with an empty application body and no model view. A bounded retry now saves the actual console and startup failure in the test evidence directory. The ordinary Windows native renderer advanced to a received Nx graph, and managed FEM advanced to Cargo workspace selection.

The React retry isolated the startup failure to a browser dynamic import. Chromium reported 14 errors, including a rejected import of the React renderer package entry. The entry exists on disk and two live Vite origins returned HTTP 200 JavaScript for it in standalone HTTP requests. This rules out a missing source file. The next replay captures every refused transitive request, allowing the direct and proxied paths to be compared. The native renderer reached Nx graph publication while these diagnostics ran.

The full transitive request capture found a missing stylesheet in a retired dependency image. A real Vite replay reproduced the stale path and passed after the shared freshness fix. A newly started React host now has a waiting FEM geometry run. [Dependency image evidence](vite-dependency-image-freshness.md)

## Fresh React 2D recovery replay

A separate current React 2D host started with its canonical repository cache path and returned HTTP 200 on port 6186. The ticket runner is opening the same exact historical component tested on the restored 3D React host. This replay exercises the actual support-removal failure, Undo and solver recovery through the browser. The current component and its managed receipt remain separate acceptance work.

The fresh React 2D recovery replay completed with exit 0. The exact already staged component started at `Converged · 23 / 512 · Residual 5.639e-9`. Removing four supports reached terminal `Failed · 512 / 512 · Residual 1.840e3` after 15,163 ms. Four individual Undo actions restored all four supports and the original residual after 15,389 ms, with zero fatal browser errors. The 2D run and earlier 3D geometry run both used the real fresh React host and the independently bound historical component. Issued WGPU acceptance remains outstanding.

## Current WFC link and automatic browser acceptance

The WFC compiler reached `wasm-component-ld` and `rust-lld`. A bounded sample showed the real linker read count growing from 2,435 to 3,629, with 10,900,228 read bytes at the later observation. The path still contains the historical 262,071,191-byte result, so current browser acceptance has not started yet.

A live watcher is waiting for new bytes at the exact output path. It checks that the file is stable through hashing and that its digest differs from the historical component. The short rejection test passed without opening a descriptor stage. The first observer had compared fractional NTFS timestamps with a millisecond-precision baseline and rehashed old bytes. It was stopped by its verified process identity and replaced with the corrected timestamp comparison. The compiler and linker stayed active.

Once a fresh component appears, the watcher invokes the pinned descriptor emitter once. Its two separate WFC browser stages verify the raw digest, descriptor Pack and materialized cores. Each stage runs the solve and Viewer checks. The browser solve asserts the exact terminal progress text in both locales. The original managed FEM and ordinary native renderer paths are still independent.

## Fresh WFC artifact and next FEM build

The WFC Cargo process completed with exit 0. Its new Wasm is 262,142,582 bytes with SHA-256 `61a9c3003167c33c26c74c20a006b47aa05585d70e7bedcc67d87151ce608c38`. The watcher observed that exact digest, and the pinned emitter successfully produced the descriptor Pack with SHA-256 `afcc4f155f83cbf8d7e4a8efb3f322b1450ec383141f045f9c33824085ae00e5`. Browser materialization is active. The browser solve, final panel, and Viewer results are still open.

The local current-source FEM build entered the warm Cargo lane only after the verified WFC Cargo process exited. Its admission granted one of the requested three jobs. The managed FEM owner continues its separate retained provenance pass. The ordinary Windows native renderer passed its verified graph and entered implementation-source again.

## 3 December 2026 at 12:27 CET

- The linked guest is 262,142,582 bytes with raw SHA-256 `61a9c3003167c33c26c74c20a006b47aa05585d70e7bedcc67d87151ce608c38`. Its emitted descriptor is `afcc4f155f83cbf8d7e4a8efb3f322b1450ec383141f045f9c33824085ae00e5`. The 2D stage receipt is `94f19eed89056cc82a29191b2d2b46374d9230d7b09fbe25aaf68e631c26f192`.
- Fresh German 2D solve passed with `Abgeschlossen · Fertig (10/10)`, 201,027 changed pixels, and corridor/room/corridor assignments. The physical 2D Viewer check passed. The English DOM observer recorded initializing, then exactly `Finalized · Complete (10/10)`, then the status disappeared. The first full English solve probe timed out before verifying its rendered result.
- The rerun checks the exact terminal text at a visible DOM transition and avoids clicking an already selected tool-run tab. It still independently verifies the rendered board or scene, exact served Wasm, and clean browser logs. The 2D replay on port 6192 and the fresh 3D checks are active.

## 12:43 CET browser evidence

The English 2D replay passed on port 6192 against the existing verified stage. The visible tool panel showed `Finalized · Complete (10/10)`. Its board changed 202,207 pixels, painted corridor/room/corridor, and emitted zero browser errors. English 3D also passed against the same freshly linked raw and stage hashes. The preview contained three verified slot instances, the panel showed the same terminal status, and browser error count was zero. Both acceptance owners are still checking the remaining locale and Viewer results.

## 12:45 CET browser evidence

The 2D rerun reached correct terminal text in both locales. The independent SQLite terminal check passed. German rendered 201,027 changed pixels with zero browser errors. In 3D, English passed at three scene instances. German showed `Abgeschlossen · Fertig (10/10)`, and its runtime still published `Not solved yet.` with zero scene instances throughout the 30-second result window. The probe correctly failed. The terminal panel advance is visible, but 3D solve-result delivery is not yet verified across both locales. A repeat on port 6193 is active using the exact same raw component, descriptor and stage digests.

The full 2D browser owner exited zero. The final artifact receipt recorded solve 0 and Viewer 0 and confirmed all three served Wasm hashes before and after the replay. The 3D retry remains active.

## 12:55 CET diagnostic setup

The port 6193 retry has started its browser preview against the already verified 3D stage. If it reproduces the trace where the tool panel completes with zero scene instances, the probe now records the scene and task states first, then physically dismisses the active menu and opens Tasks to capture the visible task state. This follow-up does not turn a timed-out solve into a pass. The WFC 3D current source emits a terminal progress tick and schedules a separate retained `commit-fill` action. A completed tool tick alone does not establish that the retained action applied the revision-bound result.

## 12:59 CET intermittent 3D result

The port 6193 retry verified the same three served Wasm cores before and after the replay. German passed with all three expected scene instances. English reached `Finalized · Complete (10/10)` but showed `Not solved yet.` and zero instances for the entire 30-second result window. The diagnostic then pressed Escape and opened Tasks. The scene changed to `Solved 3 of 3 slots.` with three instances about 1.27 seconds after the tool panel closed. Viewer also passed. This reproduces the stale result in both locales across the two runs and shows a normal follow-up interaction can expose the already computed result.

The new port 6194 diagnostic independently hashes the same raw component, descriptor, stage and served cores. It records actor poll, transport, scheduler, intake and surface-revision events. After a stale result it observes Escape and Tasks separately, preserving strict failure even if the subsequent interaction repairs the scene.

The instrumented English control on port 6194 passed. It observed zero instances at the terminal tool label and then all three without further input 493 ms later. The preview patch for revision 2 to 3 reached the main-thread intake and was admitted against revision 2. A new exact-stage run on port 6196 can sample up to four fresh browser contexts, stopping at its first failing sample. The separate current 2D pin, archive, and fresh-context import run has started on port 6195. SQLite matched the terminal labels in both locales across the fresh 2D and both 3D solve runs.

## 13:06 CET stale preview trace

The port 6196 run reproduced the stale English scene with zero browser errors. At 12:02:45.700 UTC the tool panel displayed `Finalized · Complete (10/10)` but the preview had zero instances. At 12:03:00.747 it was still unsolved. Escape alone, with no Tasks click, was followed by the guest emitting preview revision 3→4 and the host accepting it at the exact base. The scene showed three instances by 12:03:02.350. During the stale interval the actor's tracker showed the preview acknowledged at revision 3, with no queued patch, deferred surface, reserve refusal, or output fault. The successful control emitted the next preview revision unaided. This narrows the stage of the failure to the guest render or invalidation path before transport. One Vite message about a TypeScript configuration change appeared during the trace, so the next run records actual main-frame navigations and outbound actor effects as well as patch revisions.

The effect and navigation diagnostic on port 6198 passed four consecutive fresh English contexts. It recorded the actual `commit-fill` dispatch action and, in the first two samples inspected, one main-frame navigation and unaided scene delivery at or within 450 ms of the terminal observation. This gives a successful actor-side effect sequence for comparison. The earlier stale traces still stand and the invalidation race is unresolved.

A follow-up diagnostic on port 6199 now traces main-thread typed-operation completion, UI-progress scope, and which mounted surfaces each refresh asks the actor to publish. It still records actor dispatch effects, actual navigation, acknowledgement base, and the Escape recovery separately. This can distinguish a missing guest effect, a parked host completion, and a refresh that omits the preview surface.

## 3 December refresh handoff repair

The port 6199 trace reproduced the stale result after exactly one main-frame navigation. The guest emitted `commit-fill`, and the shell requested the preview and full refresh scopes. The engine displayed terminal progress without issuing a new preview patch. Escape alone resumed the pending operation and exposed all three scene instances. An independent Python and SQLite check confirmed both the earlier control's unaided preview patch at 493 ms and the earlier stale sample's absence of a patch during 15 seconds of terminal state, followed by delivery and acknowledgement after Escape.

The actual renderer refresh helper previously returned its retained projection without handing off when the actor still reported `more-work`. A fixture-driven test of the production helper, independently checked with SQLite, failed because the drain was absent. It now passes. An idle refresh only projects. An unfinished refresh projects first and queues the existing coalescing typed-operation drain for its real receiver. The live strict 3D browser replay on port 6200 requires the updated served renderer module, checks the same three Wasm cores before and after, forbids a page reload, and exercises two fresh contexts per locale. The regular renderer suite and source typecheck are running. The fixture establishes the missing handoff and its repair; full browser cause confirmation is still pending.

## 3 December strict replay after the first renderer repair

The normal 3D editor on port 6200 served the updated renderer module and the three pinned Wasm cores. Two English solves and the second German solve passed with exact authored assignments and only the initial navigation. The first German solve still stalled for 30 seconds at the correct terminal label with zero preview instances and no browser errors. The follow-up interaction exposed the correct three instances. Viewer passed. The strict replay correctly exited 1, so the repaired refresh handoff is one verified issue and does not resolve the entire stale-preview race.

The actual renderer continuation and typed-operation completion suites both passed via a ticket adapter to the local Bun test runner, 32 tests and 129 assertions. The ordinary declared target and typecheck are still active. The port 6201 trace captures raw actor status, requested next wake, command ingress status, retained refresh exit reason, and host drain termination, in addition to the prior event and revision evidence.

The focused fallback now runs the unchanged renderer continuation and operation-completion suites through the local Bun test API. All 32 cases and 129 assertions passed, including the new handoff, completion ownership, bounded drain, and acknowledgement laws. Ports 6201 and 6202 are listening. The latter repeats the normal 2D Solve and Viewer with the same updated renderer module to check shared-runtime behavior.

## 3 December actor idle trace

Port 6201 reproduced the 3D stall with the repaired renderer served. The actor emitted `commit-fill`, and the host continued to poll it. Its final turns reported `idle` with no next wake. The host drain therefore stopped correctly. No typed-operation completion arrived between the dispatch effect and the 15-second stale preview marker. Escape then produced new command ingress, two operation completions, and the solved preview. This narrows the next investigation to delivery of the background `commit-fill` host effect across the distinction between an independent actor effect and effects owned by a typed completion. The runtime currently parks drain leftovers until a completion frame. The trace establishes the timing and candidate boundary, with no change made to delivery ordering yet.

The strict 2D replay on port 6202 passed Solve in English and German and passed Viewer. It verified the updated renderer source and all three served Wasm cores before and after the replay and exited zero.

## 3 December 2026 at 14:02 CET

The exact fresh staged guest on port 6203 reproduced the 3D solve failure in the first English browser context. Reactor request `r194` emitted `dispatch-action` for `commit-fill`, request `515333026064`, at epoch millisecond 1796302806661. The finalized 10/10 panel was visible at 1796302807929 with `Not solved yet.` and zero scene instances. It remained stale at 1796302823052. The only new deliberate input was Escape. Operation completions 384 and 448 then arrived with empty requested-effect lists, and the scene displayed three solved slots and exactly three instances at 1796302825207. The probe returned failure for the pre-input timeout. The browser reported zero errors, and the runner verified all three physical Wasm core responses before and after the replay.

The traced ordinary typed drain recorded zero parks of a dispatch action during this sample. Its actual completion subscriber never published `commit-fill`, including on the two completions after Escape. The emitted action therefore needs further tracing before changing delivery ownership. A port 6204 replay now follows dispatch-action identities through worker replies, renderer scheduling and settlement, UI refresh, and shell effect scheduling. Source inspection also identified the document-control and document-backbone consumers as paths that still discard some non-frame effects. This inspection alone does not establish which path consumed the observed action.

Evidence is under `🗑️generated/wfc-current-panel-wfc3d-trace-6203/en-US-1.json` and `🗑️generated/wfc-current-panel-wfc3d/browser-artifact-evidence-6203.json`.

### Transport and shell replay

Port 6204 again failed the 3D solve before any follow-up input. The exact action arrived from worker request `r219`, passed the transport reply and entered the renderer scheduler at 1796303223228. The scene was still unsolved 15,068 ms after the panel showed Finalized. The shell handled that same request once, with a current instance owner, at 1796303240249 after Escape. The scheduled action then ran and the scene rendered all three assignments. This narrows the defect to delivery between the renderer scheduler and the shell. Python's SQLite implementation independently verified the action identity, elapsed stale interval, absence from typed completions, and post-Escape recovery for ports 6203 and 6204. A third replay on port 6205 records the command and job paths into and out of the host's pending turn effects. [Independent verifier](wfc-verify-stalled-dispatch.py)

### Successful comparison runs

Port 6205 passed all four instrumented attempts, twice in each locale, against the same stage and three verified served core hashes. The visible scene reached all three assignments without input after Solve. Two scenes were complete when the panel finalized. The other two completed 422 and 452 ms after finalization. In the first three contexts, the traced `refresh-ui` settle passed the same `commit-fill` action to the shell in 129–613 ms after receipt. The failed port 6204 attempt published the effect into the shell only after unrelated input. The comparison identifies which successful delivery path must be preserved while tracing the causal queue on failing runs. A lower-volume instrumented replay on port 6206 is running without a new guest build.

### Channel command captured the background action

Port 6206 reproduced the delay on its third context with a single main-frame navigation. The same `commit-fill` request was present in the renderer's channel-command leftovers with no action ID across repeated channel turns. After Escape, `setActiveTool` read the parked action from the invocation queue and the shell dispatched it with Escape's input sequence. The first two contexts solved unaided when a refresh settled and returned the effect instead. This establishes that a read or other channel command can collect a background effect without providing an invocation consumer.

The renderer now retains receipts for the invocation or media import that consumes them. Other effects carried by a channel reply use an instance-owned shell subscription. A focused test drove the actual turn pump with a `ReadHistory` command, observed the dispatch without issuing a second command, and found no parked invocation effect. The language-neutral fixture independently passed under SQLite, and the focused renderer suites passed 34 tests and 149 assertions. The browser replay with the updated production host is running on port 6207. [Independent law](wfc-channel-effects.test.ts)

### Fixed route in Chromium

Port 6207 completed eight fresh contexts, four per locale, on the same recorded stage with all three served core hashes checked before and after the battery. The fifth context carried request `515333026064` through the real `LocalInteractionQuery` command, then through the unsolicited-effects owner. The active shell consumed it once in the same recorded millisecond, with no attributed input sequence, and rendered all three solved slots after 2,182 ms. The independent Python and SQLite check verified that route, one navigation, zero browser errors and the unaided result.

The regular renderer regression now uses the actual `LocalInteractionQuery` wire command. The subscription retains a declined batch so a current subscriber can accept it, and each accepted batch is delivered to only one subscriber. The instance retirement path releases parked batches. A regression reproduced the original subscription consuming a queued effect before the live consumer could attach, and now confirms single delivery with a declining subscriber and two available candidates. The focused renderer and SQLite-backed contract verification passed 34 tests and 156 assertions with the single-subscriber handoff. Port 6208 is running on this final variant.

The first port 6208 context exercised the corrected `LocalInteractionQuery` route with the final single-subscriber handoff. SQLite verified shell delivery in 0 recorded ms, all three slots after 2297 ms, one navigation and no browser errors. The remaining paired locale contexts are running.

### Final single-subscriber replay across both locales

Port 6208 passed all eight contexts with the final renderer, four per locale. Every run had one main-frame navigation and no browser errors. All three slots rendered without additional input. Four contexts, two in each locale, exercised the previously failing `LocalInteractionQuery` route. SQLite confirmed the exact action was delivered once per context, in 0–1 recorded ms from the host handoff. The scene displayed all three slots after 2,148–2,911 ms. Port 6209 passed visible 2D solve in English and German and the ordinary Viewer to editor to Viewer sequence. Both commands checked the exact raw component, descriptor and all three served Wasm cores before and after the replay.

Port 6210 passed the ordinary, uninstrumented WFC 3D solve in English and German and the Viewer to editor to Viewer sequence. SQLite independently checked the graph assignments from all four WFC solve results on ports 6209 and 6210 against the authored corridors. Ports 6211 and 6212 both passed a physical Pin Slot, archive export and import through a file picker in a fresh browser context. Python and SQLite reverified the 952-byte 2D and 958-byte 3D archive framing, SHA-256, and the restored pin. All four commands checked the exact current stage and Wasm cores before and after the browser tests.

### Visible cancellation probe

An additional acceptance scenario opens the Tool Runs tab before starting the physical WFC 3D solve, then requires an admitted Abort, an unchanged preview and a successful restarted solve. The three-slot corridor moved directly from Ready to Finalized in the visible panel during two traced runs. Neither the Abort button probe nor the registered keyboard chord observed an aborted terminal. Both negatives had one navigation and no browser errors. They establish the limits of this short fixture as a cancellation witness. A run against the authored five-slot tower is active.

Port 6216 used the authored five-slot tower and the same exact pinned guest. Its only visible tool-run groups went from Ready to Finalized 1,598 ms apart. The keyboard chord did not produce an aborted terminal. The test recorded one navigation and no errors. An acceptance fixture with enough retained work to expose the live Abort control is still needed. The standalone WFC solve, Viewer and archive results above remain green.

### Additional shipped WFC variants at 15:05 CET

Reused the exact validated component and immutable module stage. Each variant received its own session and activation receipt. The runner compared raw and served module digests before and after the replay.

- Grid 2D, bundled terrain, port 6218. Physical Solve finalized with 64 decided cells and changed 154,617 pixels in Preview. One navigation and no page faults.
- Grid 3D, bundled blocks, port 6217. Physical Solve finalized with 47 decided cells in the Tool Runs reason. The World3D Preview showed zero observed instance IDs for 30 seconds. The acceptance check failed and a separate replay now captures the scene status and attributes.
- Bitmap, bundled rooms-16, port 6219. Physical Solve reached Running · Propagating compatibility (4/10) and exposed an enabled Abort control. It did not finalize during the 90-second observation. One navigation and no page faults. A fresh replay now clicks the actual Abort control.

- Bitmap, physical Abort, port 6220. A fresh browser clicked the visible Abort button during Propagating compatibility (4/10). The panel transitioned through Aborting to Aborted, nothing was changed after about 3.5 seconds, with one navigation and no page faults. A fresh solve after cancellation and a complete Bitmap output remain to verify.

- Grid 3D, repeated at port 6221. The actual World3D host had one canvas and explicitly reported unsolved, zero of 47 cells, while the tool panel reported finalized. The dedicated effect-delivery trace is now running.

### Grid 3D completion ownership

A fresh product trace on port 6222 proved the action reached the shell and the guest authority gate. The guest rejected it with `window kind wfc-grid3d-grid does not own action commit-fill`. The plugin had declared its completion exclusively on the Preview window while the Grid initiated the solve. The action changes app-instance transient state and now belongs to the Grid 3D editor across focused windows. It remains hidden. The editor law checks the owner and resolves the action from each registered window, and the preview law checks the window's read-only declaration. The native test and a fresh component build are pending.

- Bitmap reproduced the same authority refusal on port 6225. The running solver emitted its completion, but the actor rejected `commit-fill-solve` when the Input window was active. Its hidden completion now belongs to the Bitmap editor and the independent JSON contract verifies that both Input and Output resolve it while the Output palette remains unchanged.
- The complete authored Grid 3D browser check now compares every instance ID against an SQLite enumeration of the canonical 4×3×4 Blocks example minus mask 3:2:3. It also checks the fixed Floor at 0:0:0 and the exact solved scene status. SQLite independently emitted 47 expected cells. The fresh WFC compiler is queued after the live FEM owner, with current browser verification queued behind its genuine completion.

- Native Grid 3D and Bitmap checks are running through separate ordinary test-file requests. On this host both requests reported a Windows busy-file refusal from the source snapshot and selected the live-tree fallback. No native assertion result has arrived. The refreshed browser watcher uses one fresh stage for both variants and verifies the module digests during both replays.
- Bitmap Abort on port 6226 visibly reached Aborted after about 32 seconds. The initial restart attempt targeted the Output menu, while the tool panel exposed its own Start button. The new replay uses that button. Comparing complete screenshots included the overlapping menu and tool panel, so the Bitmap replay now samples the central rendered output region.

### Grid 2D focus change and Bitmap restart

- The real focus-change replay on port 6230 clicked Grid after Solve was issued from Preview. The tool reported completion, but the actor repeatedly rejected `commit-fill` on the Grid kind, and Viewer switching also hit the refusal. A whole-surface screenshot changed despite the fault, which demonstrates why acceptance must also check action delivery and shell diagnostics.
- Grid 2D keeps its result in the initiating Preview window's configuration. Solve carries its exact addressed instance into tool admission. The job carries that instance to completion, and writes the cache only through the Preview kind that owns the action. The retained target string is released in a bounded close step. The shared neutral host fixture routes this completion to Preview with Grid focused. The real TypeScript host suite passed 10 tests and 22 assertions. Native checks and a freshly linked browser replay remain pending.
- Bitmap on port 6229 physically aborted during propagation, kept the central output region pixel-identical, started a distinct second run by clicking Start in the Tool Runs panel, and physically aborted the second run. One navigation and no browser or shell console faults. The freshly built Bitmap completion replay remains pending.

- The ordinary Windows checks for Grid 3D and Bitmap both stopped with Cargo test-file source identity changed before admission while queued on the live tree. Neither ran an assertion. The warm Cargo lane will execute the four exact Grid 3D, Bitmap and Grid 2D ownership checks after the live Tool Runs test has released it. Each command must execute a nonzero selected-test count.

### Current component queued after FEM

The prior WFC component follow-up stopped before Cargo because its PowerShell launcher did not parse. PowerShell 7 now parses the current launcher, and the repaired FEM rebuild has used it to enter Cargo. The single WFC component retry waits for the recorded FEM owner identity to release their shared warm target. The existing browser watcher still requires a successful Cargo finish and a new WFC component digest before it checks Grid 3D, Bitmap and Grid 2D focus changes. No second compiler has been started against that target.

## Current TypeScript WFC verification

The full direct WFC Bun selection ran 243 tests across 20 files. Of those, 242 passed, covering semantic mutation vectors, examples, mount contracts, and independent SQLite round trips. The one public Bitmap package import failed because its declared dist export had no built binding in the checkout. The owning test provider builds and binds that package before running the import. Calling the package script directly reproduced its requirement for an issued provider designation. The canonical owner-only project test then entered the machine admission queue with optional top-level source capture disabled. The public import is still unverified in its owning route.

The pending WFC browser rebuild is now queued behind the live FEM build controller, verified by its command line, process ID, and start time. The prior WFC raw digest matched the retained artifact. The new acceptance controller starts after successful Cargo completion. Its decoder passed completion and refusal cases in UTF-8 and Windows PowerShell UTF-16LE at a truncated tail boundary. It will verify staged Grid 3D, Bitmap and Grid 2D before making any claim about the replacement component.

After the registered Bitmap package published its binding, reran the identical 20-file WFC source selection. All 243 tests passed, including the public Bitmap import that previously failed. This covers the TypeScript and independent SQLite paths. Native and freshly linked browser checks remain separate evidence.

The current cancellation evidence distinguishes Bitmap cancellation from the WFC 3D cancellation gap. The exact Bitmap artifact passed Abort, preserved the central output region, then started and aborted a distinct second run. In four small WFC 3D runs the tool panel went from Ready to Finalized before a visible Abort control appeared. Those runs do not establish that an in-flight WFC 3D turn rejects Abort. A browser acceptance case needs a workload that stays active or a deterministic yield before commit.

All three authored WFC 3D examples contain only three to five slots. The existing native editor law drives Tower Stack with one work unit until a partial result and then cancels on the next original turn. It requires both the absence of a commit-fill effect and the absence of retained SetSolve. Queued that exact law behind the current native build owners. This tests deterministic in-flight job cancellation while a browser Abort during a longer 3D workload remains unverified.

## Retained Bitmap abort and completion replay

On port 6278 a fresh browser session ran the authored Rooms 16 Bitmap guest with raw component SHA-256 61a9c3003167c33c26c74c20a006b47aa05585d70e7bedcc67d87151ce608c38 and staged inventory 94f19eed89056cc82a29191b2d2b46374d9230d7b09fbe25aaf68e631c26f192. The runner verified all three served core hashes before and after the interaction. The visible Abort produced Aborted, nothing was changed, with zero changes in the sampled output region. Starting a new run reached Running / Propagating compatibility, but did not reach Finalized within 180 seconds; the runner exited 1. Its console reports plugin.internal: window kind wfc-bitmap-input does not own action commit-fill-solve, matching the known stale guest ownership defect. Evidence and screenshots are generated/wfc-current-panel-bitmap-authored-6278; the artifact witness is generated/wfc-current-panel-bitmap/browser-artifact-evidence-6278.json.

This runs the actual browser host and retained guest; that guest predates the current source app-level completion ownership change, so the failure does not establish a current-source regression or a successful fresh build. A newly linked component and repeat are required to verify the current source. No G lane compiler was started.

The previous warm Cargo owner was absent at the process check. The component in the warm lane still had its December 3 timestamp, and the previous log ended at the host-capacity grant observation retries. Its terminal exit code was unavailable, so the exact reason for its disappearance remains open. The existing UTF-8 PowerShell build script was restarted through pwsh on the same warm lane. The new owner records its terminal status and the new watcher binds on completion to the new build log and fresh component digest. No previous artifact is promoted as current.

The warm retry reached the top-level WFC component. The Rust compiler remained live with 3,003 CPU seconds accumulated, about 5.3 GiB working set and 362,043,062 bytes written in the current process sample. The existing final artifact still has its older timestamp while the verified browser watcher awaits the new one.

The renewed WFC log again reached the sixth host-capacity grant-directory read. Source inspection located the busy observation in the Windows grant roster. The admission loop releases its fence and retries for a busy error at that directory. The sixth-attempt notice is not a compiler result. The current build owner remains live, and neither a new component nor a terminal exit code has been recorded.

The WFC link exited zero after 65 minutes 06 seconds. Independent streaming verification recorded the fresh component at 262387604 bytes, SHA-256 325625c0ad71cf3bda7d7a35c497722a476d66571e66cc970f402c27399bf0a9. The original acceptance watcher held a single Bun.file across its poll iterations. A small independent file update showed that a reused object still reported 5 bytes after its file grew to 15 and read a truncated prefix, while a new object read all 15 bytes. Each poll now opens a fresh Bun.file. I verified the old watcher matched this run and had no children, retired it, and restarted only the browser watcher against the already successful build.

The freshly linked WFC guest emitted its descriptor Pack and JSON. The Pack digest is 8ee23ea831a5b3a3c483775cf8a93a4b36c326fc217118d9b5ad6ce023d7345f. Independent inspection found Commit Fill Solve on the Bitmap editor app and Pin Slot as an artifact command on both grid editors. Neither appeared among their window actions. This confirms emitted ownership; actual install and interaction remain in the browser gate.

The fresh browser stage progressed past descriptor emission into native browser module transpilation. In a bounded process sample, its actual semio-native-transpile child consumed 7.7 CPU seconds. Browser artifact verification and interaction results have yet to settle.

The fresh Grid 3D runner staged the linked component and verified all three served core hashes. The authored browser check failed after observing zero rendered instances against the independent 47-cell SQLite oracle. The checker did not pass merely because the package or browser loaded. Bitmap and Grid 2D proceeded with the exact same staged artifact, and the Grid 3D result is under diagnosis.

The authored WFC gate completed with Grid 2D and Bitmap passing on the exact new component. Terrain finalized at Complete (10/10), changed 125,366 canvas pixels, preserved focus, and completed both role switches. Rooms 16 finalized at Complete (10/10), changed 6,474 canvas pixels and completed both role switches. Neither browser reported console errors. The combined command exited 1 solely because Grid 3D rendered zero of its expected 47 scene instances. I started a separate byte-verified Bitmap abort-and-restart run to check cancellation independently of successful completion.

The separate fresh Rooms 16 browser run passed with its raw component, descriptor and all three served core hashes checked. Aborting a running solve reported Aborted, nothing was changed, and the 640 × 662 output changed by zero pixels. Starting again reached Finalized · Complete (10/10), changed 26,228 output pixels and reported no console or page errors. The byte-verified runner exited zero on port 6292.

The verified Grid 3D trace then observed all 47 assignments after a subsequent Escape key event. The tool had finalized and emitted Commit Fill, but the shell had not received that command; the preview remained empty through the wait. Escape was immediately followed by shell receipt and scheduling and then all 47 visible instances. This narrows the defect to host-effect handoff. A supported solve must publish without the extra key interaction.
