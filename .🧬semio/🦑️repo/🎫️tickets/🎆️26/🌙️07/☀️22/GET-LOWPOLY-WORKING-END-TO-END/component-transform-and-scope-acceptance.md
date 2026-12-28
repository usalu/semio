# Lowpoly component transforms and tool scope

The December 27 acceptance request covers component transforms, the named concrete forest gallery example, and the shell distinction between application tools and window utilities.

## Component transform

The active Lowpoly selection resolves faces, edges and vertices to sorted unique document vertex identities. Lowpoly publishes the selected instance and vertex IDs, and the mesh buffers retain identity for solid vertices and edge endpoints. The viewport applies the drag to leased geometry copies owned by the selected draw instance while its transform and other instances remain untouched. Unchanged geometry stays shared. A drag updates solid geometry, outlines, points and component highlights. Cancel disposes the copies and restores the original buffers. Release hands off one native command and retires the copies when the new mesh or settled dispatch arrives.

The preview follows native placement semantics. Translation converts a world displacement to local coordinates. Rotation applies the local version of the world axis and reverses the turn for a mirrored placement. Scaling uses the object's local axes. Both rotation and scale use the published selection pivot. The native action routes through the mesh interaction domain's retained selection, then emits document mutation leaves with explicit vertex IDs.

- The focused neutral fixture passed with 71 assertions across three tests against an independent Three.js calculation on the actual local preview implementation. Run `20261227T021752397Z-31436-km4wru`.
- Four touched renderer integration modules transpiled. Run `20261227T021228245Z-18412-77rgmi`.
- A focused Bun-side measurement on 120,000 draw positions and five selected IDs recorded roughly 4.45 ms for initial copying and 0.71 ms median for subsequent geometry updates. Run `20261227T021314567Z-20150-2fudsp`. This measures CPU buffer updates only. It preceded preservation of unaffected authored normals.
- Browser journeys exercise live visual preview, preservation of untouched points and instance pose, Escape, commit and one-step undo and redo for vertex, edge and face movement plus edge and face rotation and scaling. They are registered and remain unrun against the current guest. The native mutation and mesh codec tests also remain unverified.

## Forest and tool scopes

- [Concrete forest investigation](./concrete-forest-current.md) records the managed fixture source and native/browser verification gaps.
- [Tool scope investigation](./lowpoly-tool-scopes.md) records the app-wide paint tools, window-local 3D and UV utilities, and the independent focused fixture pass. Browser behavior still needs verification in both directions between 3D and UV.
- [Production readiness](./production-readiness-2026-12-26.md) records the release packaging and staging requirements. The Pages checkout has the existing build. A fresh genuine guest and host and current-cut browser results are required before staging.

The superseded combined Rust build waited for over two hours on graph-slice memory admission and was canceled before it compiled. The normal playground release and fleet build paths remained under managed capacity control.

## 02:22 UTC verification

- The selected-geometry regression ran alongside the existing World 3D gesture, selection-set and merge-vocabulary oracles. All 6 tests passed with 74 assertions, plus 187 checks logged by the three existing oracles. Run `20261227T022102293Z-39117-bpyri4`.
- The current renderer gesture layer, instance layer, regression source and updated browser scope journey transpiled. Run `20261227T022154869Z-41225-43mu09`. The current preview also keeps unaffected authored normals and keeps accepted moves visible while the renderer receives the authoritative mesh, bounded after guest settlement.
- A lightweight read resolved all 774 literal Rust module, include and Cargo paths in the Lowpoly plugin. Run `20261227T021549599Z-26593-naacm9`. This was a structural check.
- The forest route was traced through the live editor's `catalogue_example_document`: it looks up the example by ID and invokes the deferred canonical producer. The descriptor's empty inline field is expected and does not control the editor's opening body. The catalogue title has a dedicated German translation.
- The Pages working checkout remained clean at the existing release. Run `20261227T021531602Z-25834-jaka5p`. The formerly successful native build receipt lacks its actual Wasm bytes, and no new build has published. Own release, fleet, guest diagnostic, and renderer-link attempts remain waiting for memory. The forest browser remains in admission and has never launched.

## 02:28 UTC follow-through

- The formal mesh wire schema passed six independent Ajv assertions for optional `edgeVertexIds` and unsigned integer identity bounds. Run `20261227T022453638Z-48888-cv5hkm`.
- React retains an armed app tool across a mode change when that mode offers it. The focused mode-tool contract passed in `20261227T022449315Z-48695-2mk9as`. The WGPU mode path already keeps the active app tool for Lowpoly’s pair of modes. The browser scope journey now checks the Edit and Paint mode round trip as well as action in both windows.
- The older diagnostic manifest has the exact forest slug and a 34,370-byte inline document without managed mesh state. Run `20261227T022259213Z-43815-qilauz`. Diagnostic browser process 85854 was still live and in admission at 02:25. The browser session handle is scoped to its original agent, so use the shared run log `20261227T015929286Z-85854-5xyb3t` and its result file.
- Two duplicate same-session OS MCP launchers were closed after identity and queue checks. The desktop relaunched both. The fleet caller briefly gained its 256 MB freshness grant and immediately needed 2,048 MB to grow for live tooling promotion. Canceled that attempt before any worker placement and restarted against the existing sealed tooling with managed capacity intact. Run `20261227T022822820Z-57916-fmhi7b` first waits for a current replica cut. The source inputs are still from the live checkout.

The selected-geometry test now also confirms disposal cannot overwrite a newly published authoritative geometry. The current component and existing gesture oracles passed together with 76 assertions and 187 oracle checks in `20261227T022951644Z-61583-gkt2mm`. The current browser suite registers 132 journeys, including all 10 cases for the new steering. Run `20261227T022933563Z-60832-4oszux`. Registration does not exercise the browser.

The current sparse preview, including normal preservation, measured 0.98 ms median after acquisition for five selected IDs and 2.04 ms for 1,000 selected IDs on 120,000 draw positions. Run `20261227T023033428Z-63337-1matc0`. These are CPU buffer measurements. They exclude GPU uploads, the browser, and native commit.

The sealed tooling retry observed a 5.2-second-old replica cut and reached the separate 256 MB fleet command admission step. The managed host still reported a 243 MB shortfall. No worker has been assigned under this run so far.

## 02:35 UTC component commit correction

Lowpoly publishes object IDs and mesh component IDs separately. Its component selection left the selected object IDs empty, and the renderer skipped the release because the gumball gesture had no command targets. The Model view now publishes exact mesh-domain component IDs as gumball targets for vertex, edge, and face modes. The renderer retains those acknowledged component targets when its object-selection overlay is stale and clears them with an explicit deselection. Native dispatch still resolves the selection from the mesh interaction domain.

The new release-target regression failed with an empty target list before the renderer correction in `20261227T023437925Z-73834-irn80j`. After the correction, seven focused tests passed with 88 assertions and the existing 187 oracle checks in `20261227T023513727Z-75304-ngcoem`. The native publisher regression and the browser remain pending.

## 02:42 UTC whole-object pivot parity

Lowpoly commits whole-object rotation and scaling around its selected pivot, including the movement of each origin. Its previous viewport preview rotated and scaled around every origin individually. The Model view now declares its selection-pivot scope, and the renderer retains that choice for the gesture and same-controller preview. Other apps retain their existing instance-origin behavior. A Three.js oracle reproduced the position mismatch in `20261227T024059956Z-90679-hwlvkn`. The current combined run `20261227T024157244Z-93203-yd89ys` passed eight tests with 92 assertions and 187 existing oracle checks. The browser has not yet run this cut.

The pinned nightly Rust formatter parsed nine affected production modules without changing the source. Run `20261227T024547828Z-3485-7xfusw`. This checks syntax without compiling the native dependency graph.

## 02:59 UTC release state

The sealed fleet retry `20261227T022822820Z-57916-fmhi7b` got through local admission and worker selection. Its automatic tooling promotion timed out after 300 seconds at the 2,048 MB reservation and fell back to the last sealed implementation. The scheduler then refused the action because no eligible worker had the requested 3,584 MB of headroom. It reported 942 MB on the largest eligible worker. This run ended without placement or a build. The native playground release, held guest diagnostic, and renderer linkage remain queued. The older forest browser remains in admission. No new release was copied into the Pages checkout.

## 03:18 UTC capacity and queue order

I recorded the same-boot descendant overlap with the repository blocker workflow as `g1-m11-898` and triaged it at p1. [Capacity overlap evidence](./host-capacity-overlap.md) includes the host sample, safe implementation boundary, and why the existing estimate-only need marker cannot transfer a live growth booking to its owner. No capacity code was changed. The fleet hosts reporting raw availability were individually checked where relevant. One was switched off by its operator, one was catching up on the replica, one was waiting for tooling promotion, and two had native or dependency preflight failures.

The native `stage:generated` request had waited almost five hours, most recently behind a 5,061 MB WGPU test wait. I marked this exact 1,792 MB Lowpoly request as top priority with the managed scheduler. Run `20261227T031812444Z-81952-nqn5a7`. The stage's queue reason moved from queue order to memory. This did not stop any running job or bypass any admission limit.

## 03:26 UTC native queue progress

The overlapping descendant grant disappeared, and the workspace build's observation fell to approximately 1,000 MB. The Lowpoly `stage:generated` request was admitted after 17,640 seconds of waiting with its managed 1,792 MB reservation. The release coordinator then requested a separate 896 MB admission. I applied the same managed priority to that exact successor in run `20261227T032446983Z-98327-3i5wqv`. The current release still needs the build and smoke checks.

The old forest diagnostic process exited without launching or writing results. The owner log marks the run abandoned after 4,349 seconds of waiting. I did not requeue the stale prototype ahead of the current native release.

## 03:36 UTC native catalogue and readmission

The managed release coordinator and catalogue stage were admitted. The registry refreshed successfully and withheld 78 older descriptors because they targeted host channels 25 through 27. The current host uses channel 28. The official playground route proceeded to scoped native readmission, which derives the descriptor from rebuilt module bytes. The capture reported 200,555 files and 1,891 MiB. The snapshot warned that the offline Hub lock probe could not resolve pinned `thiserror` 2.0.24 in the shared Cargo registry. The managed `workspace:deps-cargo` setup is queued with network enabled. Readmission itself acquired its separate 1,024 MB booking after 153 seconds, following managed priority run `20261227T033539641Z-24943-wese58`, and began executing. No native compiler outcome or Pages candidate has been observed.

## 03:40 UTC compiler and forest acceptance

The managed release entered real Cargo compilation for the native descriptor emitter. Its owned build used the captured checkout, the case-sensitive short Cargo home, and `CARGO_NET_OFFLINE=false`. The earlier snapshot warning does not establish a compiler failure. The later selected Lowpoly guest will still need the Hub workspace lock to resolve. The dependency setup has not started running its target body.

The TypeScript forest metadata still used the English label for German. The parity check failed in `20261227T033920345Z-34889-1hdhj4` and passed in `20261227T034003701Z-37302-03lhg6` after aligning it with Rust. The browser journey now uses the exact localized label, checks the loaded mesh extents against the authored fixture, and tries selecting a visible triangle. The journey is registered in `20261227T034018960Z-37924-n1vnoo`. No browser execution is claimed for the latest source.

## 03:47 UTC release evidence

The active descriptor emitter is still compiling. The shared short Cargo home has stale sparse indices and no archives for pinned `thiserror` and `thiserror-impl` 2.0.24 as of `20261227T034342089Z-47538-ybkrq1`. The online dependency setup remains in launcher admission. Current readiness checks found the fleet candidate with the most free memory is catching up on the replica, and the other candidates are setup-held, stale, or degraded. Local release compilation remains the live path.

The modeling journeys now compare picked component IDs with mesh topology data, compare the pivot with the selected vertices, and include a pointer-only drag that holds all other vertices and the object transform fixed. The updated journeys transpiled in `20261227T034245674Z-45056-wf9tj6` and registered in `20261227T034245666Z-45055-syw9w4`. A bounded source scan of 71 potential tracked Rust mesh constructors found no literal missing either the new edge topology field or an existing field initializer in `20261227T034448252Z-49824-mh54vo`. This was a source scan, with native compilation and the current browser still pending.

## 03:50 UTC local work and dependency fallback

Five focused renderer tests passed again with 89 assertions in `20261227T034756426Z-58540-4oatsk`. The real Pages working tree still reported clean on `⛳wip` in `20261227T034751459Z-58338-vz51wo`. The obsolete prototype server and standalone diagnostic guest wait were stopped. The official release and current renderer link remain active.

The repository-wide dependency setup never started a Cargo child and was replaced by the supported Hub-only locked fetch. The fetch selected the plain machine-state partition. It remains in managed capacity admission, so it has not populated any cache. The release driver itself still uses the case-sensitive partition. Provisioning success requires direct evidence in the home the release driver reads.

## 03:55 UTC dependency and disk checks

The managed Hub-only fetch stayed in admission and had selected a different Cargo home. I stopped it before Cargo ran. The dependency owner verifies the exact short home from the original admitted invocation. The native descriptor build continues in that short home and reports a network-enabled Cargo environment. There is no confirmed build or hydration failure beyond the earlier offline snapshot warning.

The host had about 17.50 GiB free against its 13.5 GiB hard floor. Managed dry runs found no retired or eligible source-snapshot reclamation and a negligible unreferenced CAS result. The bounded broader plan in `20261227T035353515Z-73420-nvp0d3` selected 74,502,144 bytes, too little to materially increase headroom. It expressly protected the active compiler lane. No cache changes were made. See [disk recovery](./disk-recovery-2026-12-27.md).

## 04:06 UTC release prerequisites

The managed descriptor-emitter Cargo build finished in 21m52s. Its published release directory now contains the 5,125,264-byte executable, the artifact manifest, and compilation records. A read-only check independently observed them in `20261227T040558885Z-34325-7gt7bg`. The readmission route logged a rank inversion after its native image lease was held. It continued to acquire the published artifact and start scheduler target preparation. The warning has not caused an observed failure.

The release Surface prerequisite now runs independently via `SEMIO_BUILD_TOOL=semio SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo './📜️script.ts' dev browser-tools surface`. This public route issues original browser-tools authority, publishes the declared Surface engine, and ensures the release fonts. Managed priority `20261227T040112854Z-5020-kxeema` moved its 768 MB booking forward. It acquired admission and started the actual locked Surface `wasm32-unknown-unknown` compilation in the same short Cargo home as readmission. No Surface publication or Lowpoly site bundle is verified yet.

## 04:17 UTC Hub lock and Surface admission

The next readmission step completed and published the native scheduler helper. It then tried the Hub lock with network access. Cargo refreshed both pinned `thiserror` sparse index records, but `fetch --locked` refused because it would need to change the captured lock. The 03:32 captured Hub manifest and lock matched the live bytes when checked in `20261227T040837479Z-41250-rjof4h`. The process is waiting to take a fresh snapshot after its automatic retry, with the original capture left intact.

A managed Hub-only offline workspace update got a 512 MB booking and refused to resolve `geo` from its plain shared store in `20261227T040948372Z-44788-94clb1`. I started the same scoped update online to retain existing external pins where Cargo can, and marked its 512 MB request in `20261227T041623781Z-61384-6r5gfg`. No lock modification has been observed.

Surface built its dependencies but the final library timed out before it could acquire its 3,072 MB compiler grant. I stopped its automatic retry loop after the next timeout so it could release leases and memory for the Hub lock. The compiler reported an admission failure and recorded completed units for reuse. The release NodeGraph package is also required and its normal owner is queued. A direct fleet request for NodeGraph failed before placement because the replica cut record was stale. The broader Surface fallback is now waiting for a fresh replica cut.

## 04:20 UTC Hub lock repaired

The managed online `cargo update --workspace` succeeded for the Hub manifest in `20261227T041614587Z-61018-eowiiv`. Comparing the repaired live lock to the exact refused snapshot showed that all 5,226 package identities and all external checksums stayed the same. The only modified entry is `semio-s-artifact-process-process3d-viewer`, which gained the `semio-framework` dependency already declared in the manifest. The comparison ran as `20261227T041901992Z-84424-1po0v2` and `20261227T041930694Z-94833-zu15i8`. The repaired lock SHA-256 is `eb69a82fccbb8a8eac4c2431e57e4b93a0e303e7d72a18473fd5b546031616c2`.

I marked the release's waiting snapshot successor in `20261227T041906333Z-86087-62mudw` so it captures the repaired source. NodeGraph has been admitted and prepared its Rust WebAssembly tools. Surface is queued for the normal owner retry. The fleet fallback reached placement once a fresh replica cut arrived, but the worker refused as `replica-catching-up`. Browser packaging still waits for the genuine component and engine receipts.

## 04:31 UTC refreshed source preparation

NodeGraph compiled its dependencies and reached the final WebAssembly library. The compiler broker refused that unit after 132 seconds of waiting for memory and reported that completed units were retained. I stopped its automatic retry while it was planning so the repaired Lowpoly source could be captured. The Lowpoly generated-input stage was then admitted with 1,792 MB after 1,298 seconds on the retry. It finished and the coordinator requested its separate 896 MB admission. That exact request was prioritized in `20261227T043042198Z-31555-0ydhbm`. Surface remains queued for its supported release retry.

## 04:31 UTC full renderer linkage

The current declared React distribution linked all 2,218 reachable modules with zero problems. The owned run `20261226T231249603Z-73076-liqz2o` exited 0 after its admission wait. This resolves the earlier missing-link status for the renderer. The native component, static bundle, and browser behavior are still being verified separately.

## 04:35 UTC admission strategy

After the coordinator continued through its 896 MB admission, the fresh catalog stage requested 1,792 MB. I prioritized that exact owned request in `20261227T043235759Z-75986-alwbzg`. A separate catalog request belonged to another process and was left in its existing order.

The Surface retry had stayed entirely in the queue. I replaced it with one standard browser-tools call for Surface and NodeGraph, using the repository's explicit 4,300 MB capacity booking. A single owner runs both engine publications sequentially and can reuse the previously completed compiler units. The documented host booking is inherited by the child. See [browser engine prebooking](./browser-engine-prebooking.md). The combined request is active and no engine receipt has been confirmed.

## 04:46 UTC fixture and fleet checks

Three.js independently confirmed that all 71 authored forest vertices belong to the 57 face loops and that face-linked bounds equal the full vertex bounds, with extents 10.8000106 × 4.676537 × 3. Run `20261227T044053796Z-56896-k6xrxg`. This validates the stricter gallery journey's reference geometry. The actual browser journey still awaits its release.

The catalog freshness check reads and replays 36,805 observations from a 7.7 MB proof and recursively checks sources and outputs. No unsupported smaller admission was introduced. Fleet readiness remained unavailable for the candidates checked: m05's setup record was stale, m08 was catching up on the replica, and m14's dependency preflight failed. The exact catalog request and combined engine retry remain in local managed admission.

## 05:49 UTC active release state

The managed catalog stage on the repaired release is still first for its 1,792 MB request, while the host remains short of that reservation. The supported Lowpoly-only component describe command selected the correct release and browser profile, but its launcher has yet to start a runtime. The sequential Surface and NodeGraph attempt is queued in final-unit offload mode. An independent Surface fleet attempt reached worker selection with a fresh replica cut; the readiness reader timed out before it assigned a worker in `20261227T054054710Z-26129-wi5b7q`.

All targeted journey scripts still register after the stronger mixed tool and utility assertions. The focused changed paths were also checked under the 256-character path constraint in `20261227T054556259Z-46040-8fu6uu`. The current release artifacts and browser run remain outstanding.

## 06:06 UTC queue order

The full catalog request still needed 1,792 MB after more than 90 minutes in its retry queue. The already-prepared Surface and NodeGraph attempt needs 768 MB to start and can dispatch eligible final WebAssembly compiler units through the repository's final-unit offload path. I put that smaller owned request first in `20261227T060604067Z-8017-2gcz9l` and restored the catalog's original priority in `20261227T060610805Z-10855-5bz78u`. Both requests remain queued under the same memory rules. The scoped native component producer is also still waiting for its launcher admission.

## 06:36 UTC world-space component edits and renderer verification

The existing Three.js component fixture exposed a world-space mismatch when the edited object already had a nonuniform scale. The browser preview and native relative mutation now follow the same document-space delta through the instance placement. The native application uses the same placement rule to transport authored normals and compute the exact inverse rows. The rotation axis and scale factors use document axes. The pivot stays in mesh coordinates so it stays attached to the edit when evaluated against a changed base placement.

Three.js independently checked the neutral rotation and scale cases in `20261227T062846336Z-34927-51k1kn`. The current Rust position helpers compiled and passed those cases, plus inverse linear-map checks, in `20261227T063143479Z-6813-j2yhaf`. The same harness using the previous Git sources failed both cases in `20261227T063143479Z-6814-887ek5`. It compiles the live function bodies with minimal state types. The full crate tests for production mutation, persisted normal channels and undo are queued in `20261227T063414728Z-70696-7ff47r`.

The broader renderer run `20261227T063539661Z-8546-bmf36o` passed 138 tests and 804 assertions across component selection, preview geometry, gumball locks and release, painting, camera ownership, and window keyboard routing. This run used the existing tests under a JSDOM preload scoped to the ticket. An existing Escape ownership test exposed that moving the selector to the shared editor-input module could lose ownership for expanded controls. Its prior behavior now passes in the shared module.

The matched final benchmark after the world-space correction measured 0.05 ms median and 0.35 ms maximum per preview update on 99,458 triangles, in `20261227T063612629Z-22582-ngklep`. It measures CPU geometry updates, not rendered frame rate. The release and both engine publications still await managed host admission. The latest candidate fleet routes did not pass readiness. See [fleet readiness](./fleet-release-readiness-2026-12-27.md) and [renderer boundary](./wgpu-owner-react-boundary.md).

## 06:58 UTC native WGPU parity and release checkpoints

The native WGPU renderer had a separate complete-instance preview path for non-live component gestures. The window now receives the exact component mask and streams selected source vertices plus render slots through a retained native cursor. Wire edges, face outlines and vertex markers apply the same document-space motion only to the named instance and selected endpoints. The package also carries endpoint topology identities through native mesh admission and paged transport. The renderer prepares the selected-slot data under the frame's retained grant, reports preparation progress while the drag is visible, and wakes until bounded work settles. Selection changes and surface retirement release the pages.

Three.js verified one moved and three fixed vertices in the neutral overlay fixture (`20261227T064703657Z-20847-w9r5oq`). An isolated Rust harness checked the actual motion, vertex and edge helper bodies, plus nine WGPU buffer-copy bounds vectors (`20261227T065149444Z-54042-2qjkeq`). The selected-slot cursor passed an isolated three-page, 195-render-vertex scan and retirement check (`20261227T065433348Z-28797-4kwjt0`). The touched-face cursor passed a separate isolated test. These are unit-level checks. The real WGPU host, GPU preview upload and native integration remain unverified. The solid-surface preview still needs its incident-normal patches connected to the presenter.

The browser journey runner registered the new placed-object rotation case together with the face, edge, vertex, tool scope and forest cases in `20261227T064245004Z-2954-usc14s`. The current release still requires its canonical Lowpoly component, Surface and NodeGraph WebAssembly packages, and the static Vite bundle. Verified Pages checkout remains clean. I cancelled the redundant scoped component launcher after it stayed before its runtime for over two hours. The main release, engine owner and native test remain managed and active.

## 07:15 UTC release admission and source repair

A large unrelated compile ended and returned its reservation. I cancelled the owned catalog retry before it started, releasing its 896 MB coordinator reservation while retaining the compiled descriptor emitter and native scheduler outputs. The two-engine owner then admitted its 768 MB startup after 7,461 seconds in the machine queue. The current checkout was missing its `publishBrowserToolsV1` export, which aborted the load and sent its automatic retry back to the queue. The missing owner is restored through the declared wasm-toolchain, per-engine and font publication providers. A light actual import of BrowserToolsScript passed in `20261227T071532032Z-16546-suw35k`. The two declared IDs are `surface` and `graph`. I put the same owner's exact retry request first under the normal capacity policy. It still awaits the reservation and has not produced the engine packages.

G1-m21 reported enrollment ready and the local replica published a fresh cut. The guarded fleet attempt `20261227T071136963Z-1231-pml2bn` required the local launcher to grow its reservation from 256 MB to 2,048 MB to promote current source. I cancelled that unexecuted attempt to release the booking to the smaller local engine retry. No remote artifact was returned or adopted.

The focused forest source test passed in `20261227T065848967Z-44285-r9rot7` and the manifest test for Lowpoly paint tool scope passed in `20261227T065848966Z-44286-xfof0f`. The native sparse normal patch code passed isolated reflected and nonuniform-placement checks and an unchanged incident-face regression with Three.js parity. The selected topology and GPU preview owner are still being connected to the native presentation receipt. The real browser journeys still await the genuine release.

## 07:49 UTC checkpoint

The first capacity-admitted engine retry proved the browser-tools linkage and pinned tooling, then stopped at native source admission. Its output named the absent raster metadata module. The canonical playground retry initially failed on the absent preflight admission import before entering its body. The read-only authenticated calls to g1-m20 and g1-m21 agreed byte-for-byte on the three missing authored inputs and the raster metadata test module. The coordinator restored only vacant paths with exclusive creation, after checking SHA-256 and length. Restore runs 20261227T073425144Z-90528-nyj26j and 20261227T073624853Z-98633-jhk7hg. The existing preflight gate matched g1-m20 and was left in place. The exact launcher import and non-launch branch passed in 20261227T073526665Z-94807-sgt5c6. The actual Rust admission scanner accepted all six raster closure sources, including the restored metadata, in 20261227T074356074Z-27638-bufxrz. The managed browser-tools retry is session 1497, top-priority request HxEn6Zh_XVpAKdJ_cY9l_Q. The canonical Lowpoly release is session 9307, whose preflight is queued. Scoped descriptor session 84548 was cancelled before a runtime started after the canonical import was repaired. Native component test session 44322 is still pending. No new Pages build has passed.

The native host now creates sparse 64-row pages under original retained effects, freezes their source revision, retires abandoned owners, and binds only the selected instance on the exact sealed source generation. Render splitting covers standard, material and shadow lanes and retains authored material and section data. The same neutral fixtures passed the actual portable Rust function harnesses and independent Three.js checks (20261227T072729674Z-62751-10eezy, 20261227T073636435Z-99535-c3f7bi, 20261227T074342679Z-26582-53xbes, 20261227T074342679Z-26583-vc23s5). Pinned Rust syntax accepted seven edited sources (20261227T074703049Z-40295-dvpjn3). The prepared-frame ownership source contract passed two cases (20261227T074400837Z-27953-aaqnqq). The WGPU renderer frame does not yet invoke the solid staging work because the GPU owner must retain the previous installed alias through accepted-frame replacement and retire it under its exact witness. Full native compilation and GPU execution remain unverified.

A sealed-launcher fleet attempt is guarded by a fresh replica cut (session 70345). It uses the supported sealed implementation selector to avoid live tooling promotion, keeps remote and local managed admission, and disables local fallback for the duplicate remote request.

## 08:28 UTC release checkpoint

The managed renderer now invokes native preview staging and exact alias draws within the actual frame transaction. An accepted frame first closes its predecessor and retires unused aliases, then promotes a replacement. This prevents a third-sample drag from waiting for the accepted slot it must supersede. The phase and draw witnesses passed the focused source checks in 20261227T080640851Z-20410-j4tl6i and 20261227T080624168Z-19197-9bhuri. Three.js independently verified the transparent depth and tie cases in 20261227T080624171Z-19196-1xdvjt. The original and native preview registry capacities passed exact-source Rust checks in 20261227T082346770Z-70910-ul32sw. Full native WGPU compilation, device execution and timing are still pending.

The prior Surface compiler run reached the actual paint crate and found eight unresolved imports. The paint owner now imports the layer buffer key from its defining crate and resolves RasterImage from the crate root. See surface-compiler-diagnostics.md. Surface retry 63632 and NodeGraph build 34758 have reached managed Cargo. Both are handling real compiler capacity and unit growth requests. The earlier fleet execution attempt did not produce an artifact. Its launcher required a fresher replica stamp than the current replication cadence could supply. The native fallback is active with offload enabled for eligible units.

Canonical preflight 9307 actually ran and refused 38 findings. The team restored all 33 missing GLTF files including the test-only mount, added the declared local Draco crate edge and checked the four affected Rust source closures. The Lowpoly paint-content and group mutation owners now measure 25 files each against 32 allowed. The Lowpoly editor and command closures measure 256,645 and 218,602 bytes, with 2,875 and 3,858 active lines respectively. The three media, paint and dispatch command owners are also below both limits. The official command-boundary calculation is run 20261227T082639588Z-78689-hk7u89. The same 105 dispatch actions retain their order. The preflight cancellation regression passed both cases in 20261227T082210125Z-65794-bbperd.

Canonical candidate 87732 is queued again. Managed GLTF lock sync 67634 and Lowpoly then Hub lock sync 36455 are queued separately. The old native transform test was cancelled before it could compile the stale pre-split source closure. It must be rerun against the new cut. The Pages checkout has received no candidate.

## 08:53 UTC checkpoint

Canonical preflight 87732 completed in 86 seconds. It reduced the earlier 38 refusals to one exact finding: the GLTF model snapshot mounts the IO module that uses Draco. The root artifact package only reexports the already compiled owner. I moved the manifest edge to the snapshot package in 20261227T083802326Z-12672-zu575c and moved its GLTF workspace lock edge while comparing all 710 parsed package rows in 20261227T084022512Z-18857-mv77kk. Cargo then refreshed the Lowpoly artifact and Hub locks, each identifying the same six new local package rows (20261227T083649346Z-9349-tv78fy and 20261227T084239212Z-25920-9c378t). The bridge lock still has a managed refresh in session 69426. The 31 other current workspace consumers received only the verified snapshot edge and foreign Draco package row. Cargo's fixture excludes development edges in foreign locks. See lock-scope-current.md. Independently detected workspace drift is outside those exact two insertions.

The retry with the old 768 MB preflight estimate ran to source path 5632 of 5934 before the host warden cancelled it at 1805 MB and 154.53 MB/s swap out. Its guard now reserves 2048 MB before running. The current retry is session 59691. The offline lock probes now report unavailable registry resolution separately from a known current lock and retain independent static drift findings. Focused Cargo and preflight suites ran seven cases in 20261227T084307304Z-27094-f5ujm6. The complete Lowpoly mirror suite passed all 15 cases in 20261227T083717556Z-10861-8hdac4.

Surface built past every previous paint import error and reached the final WebAssembly component link. The last three attempts repeatedly timed out while waiting to grow its 768 MB startup grant by 2304 MB. They produced no native or WASM artifact. The offload record also reported an absent workspace root. The live endpoint resolver returned an endpoint from fleet facts when given the actual checkout (20261227T084429497Z-30938-pp89eh). I stopped the old session between link retries and started 56907 with the two supported workspace variables. This launch reached the remote cache probe, which reported that the shared store did not answer and fell back to local admission. NodeGraph 34758 had reached real Cargo and produced intermediate units. I stopped its simultaneous compile while both jobs lacked memory and will resume it after Surface. The sealed graph inspection was refused because its Rust partition image was unavailable. The exact authored and current selected readmission scope is only Lowpoly. See ship-readmission-2026-12-27.md.

A published local native component release keeps its absolute preview across authoritative replacement for up to one second. It stays bound to the exact selected rows, mesh lease and generation, and originating instance placement. The authority captures this only after transmitting the actual single transform. A new press, Escape, cancellation, close, absent clock, changed mesh or changed selection clears the handoff. Blur and capture-loss of a local drag retire the authority's original owning gesture without dispatching it. Seven neutral handoff cases passed on the actual extracted Rust predicate (20261227T083702871Z-9967-zq13jm) and independent Three.js matrix comparison (20261227T083915770Z-15739-s60sfg).

The CPU preview owner now takes original allocation effects for its allocation and retirement. The selection, GPU transport, frame paint, shell managed close and icon export paths propagate typed failures instead of relying on debug-only debit assertions. The native ambient maintenance context can close inline preview page and receipt owners against its own admitted work effect, without treating it as a borrowed source. The first 11 edited native roots passed pinned Rust parsing in 20261227T085223828Z-51505-uz4w65. The sample-phase integration and full native type and hardware tests are still pending. No new Pages candidate has been staged.

## 09:05 UTC checkpoint

The managed Lowpoly release preflight passed with zero refusals, 94 warnings and 55 seconds of admitted work in session 59691. Its catalogue-generation stage remains managed and active. The warnings include the old descriptor that the normal readmission stage replaces and offline registry availability for separate workspaces. The Lowpoly bridge lock refresh completed in 20261227T084743567Z-5403-uilxj8. Its two new local owners are the groups and pixel-content mutation packages.

The current Surface session 21056 uses the supported one-job Cargo ceiling to reduce simultaneous compiler-wrapper memory. Managed planning showed CARGO_BUILD_JOBS=1, and actual local Rust units are compiling. The previous rooted attempt reached the fleet store probe, which refused connectivity and fell back to the local path. Shared compiler environment and unit-root precedence now have focused eight-case verification in 20261227T085230707Z-51929-97cep1. The Graph delivery audit established Lowpoly does not mount a Graph surface. Its declared Surface-only release will use the shared graph JavaScript source without requiring separately compiled Graph WASM after the descriptor-owned delivery paths and actual browser checks are verified.

The sample phase now shares the same funded effect as topology preparation and retirement. Its typed failures propagate through the frame owner, and an unsuccessful sample retains the last valid resident preview. The latest focused fixtures verified two progress/page transport tests, seven native handoff vectors, and five original receipt outcomes against extracted Rust logic in 20261227T090234660Z-82926-5ke1ys, 20261227T090241117Z-83242-rmn5ra and 20261227T090243769Z-82925-a69ro9. The renderer caller coverage audit is in native-component-close-audit.md. Actual native host tests are still waiting in session 2495. The release scanner now shares Rust tokens and bounds its source-facts memo to 512 entries or 8 MiB of input bytes. See source-scan-current.md for independent diagnostic equivalence and benchmark scope.

The Pages repository still reports a clean tracking branch in 20261227T090354660Z-87178-7gdram. No current Surface package receipt, Lowpoly site bundle or candidate has been staged.

### 09:13 UTC release checkpoint

The shared React suites passed 139 tests and 825 assertions across 33 files (`20261227T091315769Z-18201-fwezcf`). The WebGL transfer fixture also ran from its retained ticket input (`20261227T091329830Z-18915-05bmkd`). The release selector uses Lowpoly's authored Surface-only engine roster and preserves actual shared Graph editor helpers. The focused distribution suites passed 26 tests. The managed Surface build has reached its final target wrapper, the catalogue is queued for memory, and the Pages checkout awaits a packaged browser-verified build.

### 09:14 UTC Surface release receipt

Managed session 21056 finished with exit 0. The final linked Surface target reported `outcome:offloaded`. Local wasm-bindgen and wasm-opt produced a sealed package whose 4,428,908-byte WebAssembly file begins with the Wasm magic/version and hashes to `ff1900a3906f43cd467ff0b44515cfc024fdc58309d6ab2df93f9086b07ea918`. Package receipt verification runs `20261227T091423333Z-21961-2cotya` and `20261227T091430763Z-22409-1zngvb`. All six actual generated Surface-browser-owner tests passed with 782 assertions. Canonical catalogue staging also received its 1,792 MB reservation after 831 seconds in the machine queue. The selected Lowpoly runtime and final Pages package still require their own current receipts and journeys.

### 09:34 UTC coordination checkpoint

The independent Three.js forest transfer checks, React example picker SSR, native caller-backed retirement syntax/oracle checks, and existing WGPU linked-artifact suite completed. The scoped release stage `stage:catalog` is prioritized and remains in the memory queue for its separate 1,792 MB reservation. The alternate public `workspace:components` command delegates through the graph, and both Semio and Nx current read routes refuse the missing Rust partition image (`20261227T093118108Z-83524-pgqu07`, `20261227T093118108Z-83525-dscs5b`). No fresh catalog, Lowpoly browser module, release site, or packaged journey result is available yet. Surface remains verified separately.

Combined React regression run `20261227T093714816Z-7511-rr1r6t` passed 141 tests and 844 assertions across 34 files, including the actual localized example picker. The renderer's transfer regression and the authored Forest data assertions are independent of release publication. The live WGPU linked-artifacts implementation was already present and left intact, and its six existing focused tests passed. Native terrain retirement now records the original typed fault and avoids repeatedly scheduling a faulted owner in the normal chrome queue. These native integration paths have syntax and source/SQLite checks but still await a compiled managed test.

### 13:04 UTC shared-tree regression rerun

A new combined renderer run exposed camera ownership and clipping drift. The independent camera claims, near-plane bands, and ordinary projection goal now agree, and 143 tests passed with 858 assertions (`20261227T130441071Z-52277-m0nh08`). The local catalogue gate remains pending its 1,792 MB reservation, and the verified release Surface package remains available. The fresh browser package still requires the selected Lowpoly component.

The exact authored rig fixture was restored from authenticated peer data, and the renderer stage tests now pass against Three.js. The latest combined React source sweep passed 150 tests and 953 assertions across 35 files (`20261227T130716367Z-70835-ov134g`).
