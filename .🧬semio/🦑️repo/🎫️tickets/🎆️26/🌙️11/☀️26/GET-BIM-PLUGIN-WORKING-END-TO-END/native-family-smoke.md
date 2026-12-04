# Native WGPU Family Smoke

The existing native `--smoke` is not a GPU smoke: `run_smoke_with_axes` boots `ShellState`, performs one refresh and prints JSON with `booted`, `identity`, `identityOffline`, `openSpaceId`, `session` and `windowDocuments` (window/generation). It never creates a window or GPU. Its exit zero therefore does not prove a rendered surface, page drain, or Family selection. Browser Playwright scripts and browser-only `dumpMeshStats`/`dumpAccessibility` are not native desktop observers.

After the integrated native build and scene capability gate are verified, the source-backed direct desktop path is:

```sh
SEMIO_DEFAULT_EXAMPLE=house SEMIO_RUNTIME_DIAGNOSTICS=1 SEMIO_OFFLOAD=never repo ./📜️script.ts dev playground bim native prototype > '<ticket>/🗑️generated/native-family-desktop.log' 2>&1
```

Substitute the real ticket path. `SEMIO_DEFAULT_EXAMPLE` seeds the native boot descriptor; the boot resolver accepts it only when the plugin declares that example. The launcher passes it through to the binary. Confirm the emitted `[TRACE] wgpu-shell session example {"exampleId":"house",...}`; do not infer selection merely from the environment. If selection fails, use the actual desktop example picker; its internal hit ID is `shell.example.house`, not a proven platform accessibility selector. Observe the actual application window with the available desktop UI tool, capture a screenshot under `🗑️generated`, and verify recognisable Family House geometry. The screenshot and select/pointer sequence remain to be observed; no fake coordinates or native selectors are assumed.

With diagnostics enabled, `Scenes/🎯️targets/🧊️wgpu/🎨️scene-render-entry/🦀️.rs:558–641` emits one `[TRACE] world3d surface=...` per frame to native stderr after `render_world_3d`: its concrete pass draw and instance counts, lane extents and actual payload bytes, bridge/apply/rebuild state, and resident mesh vertex/index census. `♾️infinite/🌍️world/🎛️host/🦀️.rs:72–125` defines that state. `native-family-census.py` checks the real log with an exact observed surface ID:

```sh
repo tools exec --light python -- '<ticket>/native-family-census.py' '<ticket>/🗑️generated/native-family-desktop.log' --surface '<observed-world3d-surface-id>' --window '<observed-runtime-window-id>'
```

It requires a House selection trace, two complete matching censuses, nonempty declared and received mesh/instance bytes, nonempty geometry and draw-pass counts, completed bridge/apply/rebuild, no known resource fault and a verified page drain for the separately identified runtime window. Both `censusPass` and `pageDrainPass` must be true for exit zero. The surface and runtime window identifiers are separate; obtain each from its own emitted trace. Its result explicitly says `nativeEndToEndPass: false`: these checks do not prove on-screen presentation, publication freshness or close ownership. The trace is per-frame and can be large; the checker refuses logs above 64 MiB, so stop the bounded run after observing completion.

The diagnostic page events described below require a current compiled renderer before they can establish a native page-drain result. A complete criterion requires all requested pages accepted in order, page-zero clears on switches, all declared segments and full-lane digest verified, and no new outstanding request after the final handoff.

The launcher uses `withNativeRuntimeV1`, whose retained manifest checks exact module roster, component Wasm/descriptor/receipt identity and Wasm digest before use. `withNativeRendererBinaryV1` pins the published native executable for the invocation. Preserve the normal launch's receipt and actual selected source snapshot identity and compare it to live source before claiming freshness; runtime digest agreement alone does not prove the source tree is current. The browser component receipt is a different product. A complete acceptance additionally verifies the window generation and screenshot, closes and reopens the window, and proves both presentation and custody retire without faults. The native capability marker is currently off, the integrated reader remains uncompiled, and this preparation ran no native binary.

## Page transition evidence

The native-only diagnostics gate now captures a fixed-size resource observation around each funded driver transition, charging two fuel units before observation. The actual metadata is formatted and emitted after the original turn returns. `[TRACE] ui-scene-resource` JSON reports request, page verification, page-zero clear, lane verification and candidate-ready events with window generation, lane, segment, owner/digest, page, cumulative bytes, lane total and hash; no lane payload is emitted. Diagnostic mode exits the batch after each observed transition so events cannot be overwritten by later turns. Normal execution does not take observations. These sources remain uncompiled.

`native-family-census.py` checks the events for exact window/generation and owner/digest continuity, consecutive pages and segments, explicit clear, total verified bytes and a ready candidate; it retains `nativeEndToEndPass: false`. `native-scene-events.json` and `native-scene-events-check.py` provide language-neutral positive and refusal cases. The runner exercises both the event checker and the real CLI, including missing events, malformed input, a different window, a fault and missing `--window`. This is checker verification against synthetic fixtures, not a native run or proof of the emitting Rust.

The classified Viewer rebuild capture `61af5c221cb1` also contains the native path repairs. Eleven checked capability, resource, observation and view-custody Rust files matched the live bytes. When the browser case has cleared the heavy lane, the native launcher can use this same held checkout and source receipt to stage the render binary against an identified model publication. Recheck the relevant live bytes before launching and keep separate model and native-renderer receipts. This preflight ran no native binary.

## Integrated native diagnostic sources

The active sealed source and live worktree have byte-identical diagnostic sources for the House session action, WGPU draw census, and native retained-document consumer. Their SHA-256 values are `0fad1159f05c3af355be212dbd96130bfda2949c9ad4210c725f12cc1e4c33ec`, `8a4f2a3417a576def53dafd7344fb5971a61b92fde16d72edf728e0fd6321746`, and `5d12c8718864131eebf66509351b5e0c5317f10932c50555780418f96961f3a2`, respectively. The renderer artifact plan contains 1,502 units, and compilation has emitted Cargo artifact records. Actual presentation remains unverified.

In the active sealed source, the scene-retirement forwarding trace is compiled only for tests or the testkit feature. Its absence during a normal desktop run carries no retirement verdict. Live validation will use the actual close action, visible dismissal, reopened document ingress with a distinct generation, and fresh pages and draw census. Any claim about retired internal custody additionally needs direct evidence from the production retirement route or its test.

## Generation-scoped close and reopen evidence

For each observed generation, run the census against its exact window and surface IDs. Give it a complete byte interval from the same native log.

```sh
repo tools exec --light python -- '<ticket>/native-family-census.py' '<ticket>/🗑️generated/native-family-desktop.log' --surface '<surface>' --window '<window>' --generation <generation> --start-byte <session-line-start> --end-byte <last-line-end>
```

Use the start of the House selection line as the first byte for both checks. Record the end after a complete line before closing World and again after the reopened window produces its own evidence. The checker uses zero-based byte offsets with an exclusive end. The old interval ends before any reopened draws. The reopened interval still requires its exact ingress, resource pages and two stable draws. This also keeps the compiler prefix outside the diagnostic read. The fixture and test runner cover a reopened window with a different ID that reuses the same surface, including an old window with pages and zero qualifying draws. Run the fixtures with `repo tools exec --light python -- '<ticket>/native-scene-events-check.py'`.

## Verified native runtime module staging

The active launcher staged the BIM prototype runtime with exactly one declared module. Independent streaming hashes matched the staged WebAssembly and packed descriptor to the component receipt. The 202,059,859-byte module matched the browser-verified artifact at SHA-256 `f0eecd45393045b9ca87ce91b4d13fef956fbf49077695e0202b6e788b2a9232`. The descriptor pack matched SHA-256 `190f1e99b94cb15123f554dd010ce780a83d2216316257c8c969322a8396b64f`. The staged source witness and receipt carry the same tree digest `af88d41bac49457a9e131d0530b3fd99e93ac0bbedbe7c444916ba977b2043c5` for 7,127 source rows. Native renderer compilation and live presentation remain separate acceptance steps.

## Native close and reopen interaction

The active sealed source and live worktree agree on the native shortcut and palette route. Focus the actual World window and close it with its dock-tab close chip or Mod+Shift+W. Open the shell search palette with Mod+P, search for the visible window label and select the result in its Windows group. The Viewer declares the English label World and kind `bim-view-world`; the Editor declares 3D and `bim-edit-world`. The selection dispatches the framework focus-window action. When the kind is absent from the dock, the action opens it and assigns the kind ID to the first instance.

Observe dismissal before opening the palette and record the actual windows and generations from the running app. Verify the reopened window has a distinct ingress generation and its own complete scene pages and draw census. The source route establishes the intended controls. Presentation and retirement still need live evidence.

## Native Plan and generation evidence

Focus Plan independently in the Windows group (`bim-edit-plan` in Editor and `bim-view-plan` in Viewer). The Plan uses Canvas2d. Shell document ingress shows that the guest delivered a document. Confirm the floor-plan linework visually and switch the Viewer storey to confirm that the displayed geometry changes. For World, record the old census before closing the window and run the reopened census on a separate interval. Draw traces identify the surface, and a reopened window can reuse that surface ID with a different window ID. Separate intervals keep the old and new draws attributable to the correct ingress. The internal retirement trace requires testkit features.

## Independent renderer build

The standalone native compiler uses the same `semio-renderer-wgpu` package, `semio-wgpu-native` binary, `native-bin` feature, prototype mode and artifact publication path as the normal playground. It does not open the descriptor emitter. It was queued against the repaired `bim-native-link` seal with one Cargo job and a 3 GiB outer reservation. The scheduler initially withheld the renderer grant because the host was already serving the stdio build and graph planning. This is a preparatory build for the normal playground, which still needs the freshly published model and a real WGPU session.

## Renderer prewarm launch correction

The standalone managed-capacity attempt received its grant. Its direct compiler script invocation stopped before Cargo because the renderer compiler requires the Original parent Script process envelope. The replacement uses the supported `repo cargo` build entry with the same renderer manifest, package, native binary, feature and prototype profile. It uses the managed repaired source and shared unit cache. The normal playground still owns renderer artifact publication and native presentation. The file-first dry run routed both retirement source files to `semio-os-kernel --lib`; use the explicit renderer test targets for those focused tests.

## Renderer final-link admission

The supported Cargo prewarm reached the `semio_wgpu_native` final unit after 1,133 compile messages and passed the earlier missing frame-job export failure. The final unit requested 4,096 MiB against its 3,072 MiB outer reservation. The capacity gate preempted the renderer when it and an unrelated graph grant were both waiting to grow. The renderer command exited 75. Its compiled units remain in the shared cache. The normal native launcher will request 4,608 MiB to cover the measured link estimate and driver overhead. Native source capture proceeds independently of stdio publication because the repaired driver verifies and pins its own emitter generation.

## Verified native source capture

The first fresh native capture refused an inconsistent source generation. The second returned `sha256:2bd72f04d0377c0ac43ffd759274c41c225572ca6510a5b526d9aea8a868aff0` with 177,366 files and zero pending changes. An independent byte check matched the frame-job export and both descriptor-emitter driver sources between the sealed checkout and the live files. The live repo command briefly could not import the PID-existence module during shared edits. The normal native launcher was queued from the sealed checkout with the measured 4.5 GiB outer reservation.

## Native launch with final-link-only offload

The distributed native emitter stopped advancing at 394 Cargo artifact messages for about ten minutes while the stdio build was active and physical memory pressure rose. Its owned request was cancelled and exited 130 before model or renderer publication. The new seal `sha256:b796a17bc7f9a2e3543447dcac2f652a3036f8978b81985322bdb5efbb71b43f` contains 177,452 files and zero pending changes. The frame-job export and both emitter custody sources matched the live bytes. The exact sealed tool parsed `--offload=finals` for Cargo. The normal native launcher was reissued with that mode and the 4 GiB reservation.

## Native emitter built and independently verified

The final-link-only native launcher published a 15,221,992-byte descriptor emitter at SHA-256 `1bfe8f6e1f2966756b28a2827645367718af4d5e1ca1e09d2f5801a8f6c157ba`. The raw bytes, retained executable row, compiler file row and successful 587-unit receipt agree. The receipt names the `bim-native-finals` source seal. The Cargo phase also reported 11 fleet cache restores. The launcher moved to BIM model building. Live stdio's distinct emitter pin predates this publication.

## Native per-unit capacity retry

The 4 GiB final-only run published its emitter, then model compilation waited before its first Cargo unit on a 2,330 MiB supplemental pass reservation. The owned attempt was stopped during the stdio final wait. The new selector uses verified per-unit growth only for a single-pass and single-token final-only run without auxiliary jobs or remote tokens. The focused broker and physical guard tests passed. The previous native lane was refreshed through the supported manager and sealed at `sha256:ae7900e2a9f12d987126aea6d7c6a7723120ae2d4862ca0a4607fc57b1248aa4` with 177,518 files and zero pending. The frame-job export, emitter pin sources and new per-unit branch were independently checked. The normal launcher is queued with a 2 GiB starting reservation and final-link-only offload.

## Native emitter final capacity

The per-unit retry emitted 588 native Cargo artifact records and reached `semio_plugin_describe`’s primary link. Its exact unit requested growth from 2,048 MiB to 4,096 MiB. The first 15-minute growth wait ended without a grant, and a later attempt obtained the larger grant. The linker then entered the separate physical-memory gate, which requires the 4,096 MiB estimate plus 2,458 MiB of headroom. It remains active under the previously loaded tool implementation.

## First real native model compile under per-unit growth

The updated native seal rebuilt and published a 15,221,992-byte descriptor emitter at SHA-256 `f9e78f7c9176cd4b571834b62f13b41caf6869b61acbe014c7a28b58526b8109`. The raw bytes, retained executable row, compiler file row, and successful 589-unit receipt agree. The launcher then entered the model pass under the 2,048 MiB starting grant and, after 3.1 minutes, reported 109 compiled units, 15 reused and one running. The earlier model pass had reported zero compiler work while asking for another 2,330 MiB at pass entry. The current run demonstrates working per-unit admission at the normal native entry point. The final model, renderer link and visible native interaction checks remain pending.

## Warm resume after model capacity preemption

The native model reported 723 compiled units and 86 reused. An IFC catalog shard completed after receiving a supplemental grant, and the next shard requested 1,835 MiB of growth. The machine capacity coordinator preempted the native command while it and graph planning were both waiting to grow. The command exited 75. I reissued the normal launcher against the same source seal, emitter and shared cache, starting with 4 GiB to cover the measured catalog forecast and retaining final-link-only offload. The runtime publication and visible native checks remain open.


## Verified native model and renderer dependency recovery

The 4 GiB warm resume completed the BIM model after 418 compiled units and 737 reused. The model publication `0aa0ebd4315fe68903c35cb4` and the staged native runtime independently match the 202,197,938-byte Wasm at SHA-256 `2492f1078bd22665710037b5633b79c5a9da226514acf1c4fb74068072ab8865` and 390,704-byte descriptor pack at `190f1e99b94cb15123f554dd010ce780a83d2216316257c8c969322a8396b64f`. Both source receipts match the 7,403 canonical rows at `0f9482efa609fcb423f37e6b226700cfdf16bdaeedbc8d23ab1d121955b0cc2d`. The held source is `ae7900e2a9f12d987126aea6d7c6a7723120ae2d4862ca0a4607fc57b1248aa4`.

Renderer Cargo owner preparation stopped because its Bun schema step could not resolve `ajv`. The held checkout's projected `node_modules` contained 735 dangling links to a removed dependency generation. The live checkout resolves `ajv`, and its manifest and lock digests differ. The exact held checkout's supported `repo dependencies ensure` is queued under host admission. A separate framework investigation traced the missing custody edge between snapshot publication and dependency collection. Renderer link and live WGPU World, Plan and close/reopen remain pending.

The normal exact-checkout dependency installation exited zero. An independent Bun process resolved Ajv from dependency generation `1acf639aab021af203d2` and validated both an accepted and a rejected input. The original held `bun.lock` SHA-256 `98316bbb2699521660bc8ea2c4858e9404231af344ad970fe2cbad31cae95367` and `package.json` SHA-256 `87278b403c56317df73bdd7de1875a2e3d66b978d679d6a167857ceb233dd8da` are unchanged. Independent byte hashing matched all 7,403 model source receipt rows against the held checkout. The resumed renderer uses the same source, final-link-only offload and 4 GiB outer reservation. [Snapshot custody design](snapshot-dependency-custody-design.md)

The resumed launcher restaged the model from the same exact seal, passed the schema-preparation step, and admitted all 899 renderer source units. It emitted 1,429 Cargo artifact records and reached the `semio_wgpu_native` link. Two parent-grant growth attempts requested an additional 419 and 402 MiB and timed out. The final then entered the strict physical gate at 4,096 MiB plus a 2,458 MiB host reserve. Recent checks saw 5,181–5,397 MiB available. The process is active. The separate native stdio descriptor test passed source admission and logged 559 compile starts. I stopped its owned command at its own grant-growth wait to free memory for the renderer. The test exited 130 and retains shared compiler artifacts.

## Linked renderer and startup failure

The 1,430th Cargo artifact was the `semio-wgpu-native` executable. The normal session reader launched a 492,246,144-byte copy that independently matched SHA-256 `335f8df1ab1a80f53e25aeeaffda1309b3b621014d958f3a1845c33a7b250f20`. Its worker panic happened before a native document ingress or visible window. The same normal launcher with `RUST_BACKTRACE=full` reused the exact renderer publication and reproduced the panic. Frames 10–14 show `OriginalEffectAuthority<ConstructionProducer>` dropped through `OriginalConstructionAdmission` in `RendererSourceIoNode::prepare`. Frames 27–33 lead from `RendererSourceIoOpen` through `RendererSourceIoBytesOpen` to `load_wasm_plugins`. Both failed launches were stopped through their owned command and exited 130. The targeted repair is under investigation. World, Plan, and close/reopen remain pending.
