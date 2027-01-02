# glTF editor release verification

The target is the sibling `gltf.semio-tech.com` checkout. It was clean and contained a README when work began. Its `CNAME` now identifies the expected Pages host.

## Release commands

The publication route changed to `browser-pack` and site `promote`. Use the commands in [publish chain readiness](publish-chain-readiness.md); the `static-site` commands below are superseded.

The standard release build consumes canonical Stdio and Stdio Mesh browser products. The mesh component registers the glTF editor. The Pages publisher verifies its descriptor before packaging. The app-scoped alternate components belong to the separate source-cut build path.

```sh
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-describe stdio stdio-mesh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo ./📜️script.ts dev browser-tools editor graph
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-assets release
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-build stdio-gltf release
```

The browser distribution producer computes the release output as `.cache/b/p/m/vite/release/ba44ee79706d1095/out`. Use the distribution path reported by the successful build, then dry-run and run the publisher with the same source and checkout.

```sh
SEMIO_LANGUAGE=en repo './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts' static-site gltf .cache/b/p/m/vite/release/ba44ee79706d1095/out ../gltf.semio-tech.com --dry-run
```

`pages-smoke.ts --built <distribution>` verifies the build's inputs, packs the release and runs the publisher against a temporary checkout in the ticket. The browser test serves the resulting Pages installation and writes `🗑️generated/verified-pages.json` only after it passes. Use that receipt with `--verified-preview` for both the publisher dry run and the real installation. Then run the smoke test against the actual checkout. It verifies the installed receipt and streams every owned file through its digest check before launching the browser.

The browser test times shell startup and checks for transport failures and page errors. It opens a local glTF through the picker, disconnects briefly while adding a box, waits for viewport mesh and instance data, compares the actual before and after canvas pixels, and checks that the exported GLB gains one node and mesh. It plays a translation clip, checks that its timeline advances, inspects three types of transform clips, and verifies that deleting one preserves the rest. glTF Transform reads the exported sample values and the Khronos glTF Validator checks the exported GLBs. The script falls back to system Chrome when Playwright's Chromium is absent.

## Verification state

- The latest stand-in publication and publisher suite passed 27 tests. See [Pages publication](pages-publication.md).
- The world renderer passed 30 focused clip decoding, playback, camera, pose and skinning tests, including its three.js comparisons. This verifies the preview logic independently of the pending Pages browser smoke.
- The final combined local run passed all 57 publisher and renderer tests across six files.
- The broader 63-file renderer and publisher selection passed 283 cases under Bun. Its 21 tests requiring a DOM or Vitest's global stubs then passed in source-root Vitest. The targeted Vitest configuration also passed 16 WGPU picked-file tests, including the new check that selection holds tokens without reading file bytes. Test discovery was scoped to the renderer source root to exclude cached source snapshots.
- Current-source reruns passed 31 rig, 15 React import and 27 Pages publisher tests. The new playback regression reproduces the nonfinite clock from a zero-duration looping clip and matches three.js after the fix. Seven native terminal-result cases passed the independent Ajv oracle. The fleet dispatched the corresponding Rust test to `g1-m16` but canceled it at the deadline while the worker was still checking managed Rust tools.
- The glTF prepared-session and component-selection tests passed. The route test for the format catalog passed after updating its Vite configuration reference. The route test for the projected component closure still requires the current canonical `stdio-mesh` descriptor. The catalog withheld channel 25 while the host requires channel 28.
- The first release run rejected a catalog input that changed before settlement. The next run reached catalog settlement and rejected the missing current glTF descriptor. Descriptor regeneration reached native compilation after capturing its source snapshot.
- The standard Rust test route queued for host memory. The fleet route refused to choose a worker because its replica-divergence check timed out.
- Release canvas asset publication and the native descriptor compiler build completed. The mesh command is building the native transpiler prerequisite. The stdio component command and the editor/viewer Rust tests are waiting for host memory.
- The engine build initially failed source admission because `text_source` was missing from the framework tree. The file arrived through the shared worktree after the failure. The retry passed that stage and is compiling the release engines.
- A later attempt could not seal the release compiler wrapper because the shared capacity gate imported a deleted formatter. Restoring the formatter passed its independent redaction test and restored the local test entry point. Six other foreign-grant tests still fail on grant format, accounting and announcement behavior. The release engine retry has started.
- The native transpiler's final compile unit obtained its 4 GB grant and completed. The canonical mesh component build then processed more than 700 compiler units before stopping on `E0599` in the shared clipboard declaration. Its caller and three XLSX implementations expected fallible paste placement, while the editor trait and two implementations still returned a plain placement. The trait, Forms and DWG now use the same fallible result, preserving placement error propagation and the existing behavior for infallible implementations. The canonical mesh build was restarted from current sources. The stdio component, release engine retry and Rust tests also remain active.
- Standalone fleet runs on the sampled alternative workers were unavailable because readiness was stale or native setup was degraded. The mesh pipeline reused units through the fleet.
- The deferred glTF Rust test request was moved behind release provisioning and reissued with one compiler job. It completed generated-source preparation and is awaiting the smaller 2,112 MB Cargo reservation. The focused TypeScript process reached its separate 4,414 MB compiler request, which exceeded the available managed capacity. It was canceled before compilation to let the release and Rust requests proceed. Both canonical component commands reached Cargo and the release engines finished source admission for the 160-package input set. No real Pages output is available yet.
- The sibling Pages checkout still contains only its README, CNAME, and Git metadata. There is no verified production bundle to hand off.
- The temporary publish and installed receipt checks pass the smoke script's TypeScript syntax check. The smoke itself awaits the release binaries. The guarded WGPU shell now registers exact Begin, File, Finish and Abort receipts and holds input until admission, with scoped transfer cancellation and failure cleanup. The browser receipt suite passed five cases. The native integration is staged and the opt-in remains disabled pending compile and live activation tests. See [the WGPU review](wgpu-pick-review.md).
- The publisher suite was rerun after the Pages smoke changes and passed all 27 tests. The React import suite passed all 14 cases after it stopped sending an Abort after successful Finish. The guest now tracks scoped picks until explicit Finish and refuses duplicate, premature and stale controls. The guest changes landed after the frozen native descriptor-emitter snapshots, so the component build's own source receipt must confirm it includes those changes. See [the pick protocol audit](gltf-pick-protocol.md).
- The release engine compiled through its dependencies to the `semio_framework_editor_component` unit. Its 3,072 MB estimate could not grow the parent grant before the Cargo admission timeout. Remote fallback reported missing checkout context. The prior command has released its leases, and the replacement command includes the supported `SEMIO_WORKSPACE_ROOT` setting. The preceding attempt also reached the compiler image headroom gate with less than its 4 GiB requirement, with two canonical builds still using the image.
- Another run of the independent glTF Transform, three.js and Khronos validation checks passed. The native terminal fixture again passed all seven independent Ajv cases. The full Rust test request was withdrawn after its ungranted Cargo reservation reached the front of the queue and held the engine retry behind it. The focused scheduler harness has a smaller reservation and still awaits admission.
- Both canonical component commands compiled the native `semio-plugin-describe` executable and reached provenance settlement. The engine retry with explicit checkout context instead encountered a lease-order failure during image recovery. The recovery path tried to open the diagnostics image while holding the compiler image writer exclusively. The diagnostics image is held by a live task, so the repair is to avoid waiting on it under exclusive compiler custody. Both component commands remain active.
- The [compiler recovery repair](compiler-recovery-lease.md) passed 33 assertions. Recovery now uses its existing compiler capture directory and returns ordinary capacity limits when the image is full. The new engine attempt reclaimed an idle lane, passed the 4 GiB disk gate and returned to the final unit's memory admission. The mesh command is reading the glTF guest's source closure. A fleet retry for the guest tests was declined because the selected worker was cooling.
- The engine compile reached the fleet queue with explicit checkout context. No worker claimed the unit. The local retry was stopped while waiting for memory to free its grant for the component builds. Stdio advanced into its component compile and the mesh source closure completed, with its initial component reservation still waiting. Automatic fleet selection for the guest tests hit the replica observation deadline.
- The component compiles reached their cached unit reuse stages, then both stopped when measured storage fell below the enforced 2,048 MiB free-space reserve. Their final observed headroom was 2,027 MiB and 2,033 MiB; the stop did not identify a single writer volume. With the engine running alone, repository recovery retired two idle lanes and reached 5.16 GiB on the compiler image. The editor engine's dependency compile is progressing. The component retries need a fresh input cut for the latest animation channel and inspector changes. See the [native reserve investigation](native-reserve-investigation.md).
- The sequential engine build rebuilt 289 reported units and reached the final editor component. Its 3,072 MB requirement outlasted the in-build memory reservation window. The fleet retry did not return an artifact. The next invocation is queued on a full 3,072 MB reservation before it enters the repository Cargo path, so it avoids reopening the compiler locks during each smaller-grant timeout.
- The release compiler memory and component storage blockers were accepted as P1 under this ticket (`g1-m10-1038` and `g1-m10-1039`). The compiler recovery lease-order blocker (`g1-m10-1040`) was resolved after the focused test and sequential storage admission. The current engine invocation still awaits the single-flight preparation reservation. The smaller Rust harness was withdrawn so it would release its earlier queue position.
- The focused scheduler harness was corrected to select the tests that can run with the standalone lifecycle and scheduler definitions. It is now queued as speculative work, behind the engine. A scoped fleet cleanup dry run found zero reclaimable bytes on the candidate worker with insufficient dependency-image space. The local orphaned-process dry run has not reported a result. The guarded checks have made no cleanup changes.
- By 07:32 UTC the fleet host report measured 32.9 GB free on `g1-m16`, but its readiness record still reported the earlier dependency-image failure. A new exact animation test request reached worker selection and was declined because only 725 MB of execution headroom was available against the 3,000 MB reservation. The local engine is still on the 512 MB fingerprint preparation request. Its full 3,072 MB reservation is requested after fingerprinting and has not started yet.
- A second exact animation test request queued on `g1-m22` for nearly four minutes and exited without an eligible macOS ARM64 checkout-test executor. Its readiness capsule reports an unresolved host-capacity module that the live worktree already contains. The [fleet readiness investigation](fleet-offload-readiness.md) distinguishes those two source views and records the worker's existing retry path.
- The browser smoke now also opens a deflated ZIP with a nested glTF and relative binary sidecar. It exports the replacement as GLB and glTF, checks its geometry and node list, verifies that no clips from the prior document survive, and compares the embedded JSON buffer with the sidecar. The Khronos validator accepted the input, and Python's independent ZIP reader verified the nested paths, CRCs, compression and position values. The actual browser case still awaits the release.
- At 07:55 UTC, scoped repository cleanup reclaimed 97.05 MiB of superseded products compiler cache. The separate Rust compiler cache and source snapshot plans found no removable entries. The products cleanup did not affect the native compiler reserve or the release's pending memory reservation.
- At 08:00 UTC, the host still had two pending requests and negative managed-memory headroom. The release and scheduler test stayed in the queue. No verified receipt or bundle had reached the Pages checkout.
- At 08:21 UTC, the pinned ZIP unit test reached fleet worker selection, where `g1-m16` declined it during cooldown. The local release and scheduler requests remained live. The latest browser script parses and validates its fixture independently, including a scenario that drops a GLB on an existing viewport and verifies replacement through a fresh export. The browser run still requires the release.
- At 08:40 UTC, the release engine and scheduler test were both still live and awaiting admission. The browser script also checks that a refused import preserves the prior GLB output and that the next drop still succeeds. The Pages checkout has no verified bundle. Source changes since the interrupted native component build require a fresh compiler input cut.

- At 09:02 UTC the release engine and scheduler checks remained queued. The managed host had 4,082 MiB available and −1,433 MiB of admission headroom. There is still no bundle staged in the Pages checkout.

- At 09:07 UTC, the pinned native glTF test on `g1-m16` was refused for headroom. The any-worker retry stopped when the replica divergence report did not come back within 7.5 seconds. At 09:09 UTC the local release engine was still waiting for its initial memory grant. The full browser smoke and staging remain pending.

- At 09:23 UTC the native release still needed its initial memory grant. The host had 4,339 MiB available and −2,925 MiB of managed headroom. The Pages checkout still contained only its README, CNAME and Git metadata, and the browser verification receipt was absent.

- At 09:38 UTC, the release engine and scheduler jobs were still live. The fleet status fallback stopped at an incoherent sealed entry partition with divergent `bun.lock` inputs. The scoped `repo limits` query was cancelled after it held a 256 MiB grant while waiting to grow to 2,048 MiB. A separate local TOML check verified the three retained importer path dependencies against their actual manifests and lock rows. No native compile or browser receipt was produced.

- At 09:53 UTC the release engine still held a live queue position and the native test scheduler was pending. A safe cleanup plan for superseded JS dependency generations could not load an intact entry partition. The existing `repo dependencies ensure` publisher held the exclusive build lease and seven generation pins, so no competing sync or deletion was started. [Tooling recovery](tooling-recovery.md) records the leases and sealed status. The browser smoke script’s archive fixture check passed, and the actual Pages bundle and browser receipt are absent.

## Editor interaction

- The inspector now keeps open, import, save and cleanup actions in a Document section when an object is selected. Creation tools are grouped under Add when there is no selection.
- The camera inspector now edits the optional perspective aspect ratio, with a blank value restoring the automatic ratio. Orthographic cameras accept a near plane at zero, while perspective cameras still require a positive near plane.
- Add Scene is available in the creation panel and editor commands. Adding an empty node to a document with no scenes now creates its first scene and makes the node a root. The scene inspector displays the default scene and can switch it. Translation edits preserve matrix-authored node transforms, including their scale and orientation.
- [The independent oracles](oracle-checks.ts) passed. The Khronos validator accepted the three expected camera outputs and the browser smoke input GLB without errors. glTF Transform reproduced the viewport bounds, scene creation and scene switching fixtures. three.js reproduced the matrix translation fixture. The Rust tests still need to run against the modified editor.
- Translation, rotation and scale animation creation, clip removal and the indexed keyframe inspector are staged. The inspector edits times, values and cubic tangents, duplicates and removes keys, and enforces the minimum key count. Dense animation rows read their visible components by byte offset and retain the existing decoder for sparse data. Sampler edits preserve accessors that another track references. Both interpolation conversion directions and shared accessor edits have language-neutral fixture cases. glTF Transform independently read the strided-accessor fixture and, with the Khronos validator, accepted the expected GLBs. Three.js independently reproduced quaternion normalization, rotation samples and hemisphere handling. The Rust tests and browser smoke have not run.
- A selected clip can now gain a transform channel by an exact node name or number. The new mutation adds its sampler and channel in one change, with an exact inverse and duplicate-target refusal. The reference oracle passed glTF Transform round-trip, Khronos validation and TypeScript/Ajv payload checks. Rust mutation and undo tests and the browser append-and-export flow await the fresh release. See [the channel audit](animation-channel-audit.md).
- Owner-scoped import cancellation has a neutral lifecycle contract and staged React, glTF and WGPU browser/native picker and direct-drop paths. WGPU dispatch and the React direct-actor route can receive a start response for a retained command before it settles. Admission needs terminal success before a file read, and a terminal outcome for scoped finish or abort. The WGPU opt-in path fails closed at this boundary. The glTF app does not yet opt into the new path.
- The [archive execution trace](archive-import-responsiveness.md) found that cancellation waits behind a synchronous guest import step. The [incremental import design](incremental-archive-import-design.md) identifies reusable first-party inflate and retained-job primitives and the remaining work through input, parsing and publication.
- [Package IO verification](package-io-verification.md) records the current removal of direct-sidecar and GLB BIN copies, the partial GLB chunk-header rejection, and the pick and ZIP limits that now apply before allocation or decompression. Independent fixture checks passed. The release must carry a source cut that includes these changes.
- The [shared retained Base64 ingress](retained-base64-adapter.md), [glTF payload intake](gltf-retained-payload-intake.md), and [incremental ZIP design](incremental-archive-import-design.md) record the funded primitives and the remaining mounted import integration. The live glTF file command still does some synchronous work and scoped pick remains gated.
- The [preview cache work](preview-implementation.md) moves expensive computation and eviction outside the shared lock. The retained glTF intake and package model now mount through their normal Rust test targets only. The bounded ZIP and Base64 primitives, GLB chunk scanner and pick-owner boundaries have syntax and fixture checks but await native compilation and live integration.
- [The preview report](preview-implementation.md) records remaining raw-source replacement and visibility remapping gaps. [The I/O report](io-workflows.md) records the pick-identity gap and synchronous ZIP expansion.
- [Native wire and paged input verification](native-wire-paged-input.md) records independent checks for camera metadata, scalar wire formats and single-page byte borrows. The original source adapter for multi-page JSON and its native receipt tests are still pending.


At 10:09 UTC the release engine and scheduler checks remained in their native capacity queues. The host reported 4,518 MiB available and −1,327 MiB of managed headroom. The existing dependency publisher moved from archive packing through collection and installed paths to the workspace-edge phase. At the sampled turn it was progressing, with an update three seconds old. It retained its exclusive build lease, so a second publisher or generation cleanup would compete with active work. The Pages checkout still contained only its original files and no verified release receipt.

The fleet host query briefly succeeded at 10:10 UTC. Its free-worker report was insufficient for admission. A pinned package test reached worker selection but g1-m16 refused because its implementation promotion could not resolve the Semio backend file. The any-worker retry subsequently waited for local bootstrap growth from 408 MiB to 2,048 MiB. A read-only local orphan cleanup plan also queued on bootstrap growth and was cancelled to release its 408 MiB claim. No processes were stopped by that plan.

At 10:17 UTC the any-worker retry promoted its local task snapshot, then stopped because the shared replica divergence report did not return within 7.5 seconds. The local release remained queued, the Pages checkout contained no bundle, and no verified receipt existed. A small isolated Rust proof independently compiled and passed for the shared GLB layout scanner. It did not use the release component graph.

At 10:22 UTC g1-m22 refused the exact native package test because admission reported 272 MiB available against its 2,560 MiB request. The original local run had read 34,048 inputs under a 512 MiB fingerprint grant, then waited more than 75 minutes for its 3,072 MiB starting grant. At 10:24 UTC that run was cancelled and the same release operation was resubmitted with a 1,024 MiB starting grant and the original queue timestamp. Its nested steps still have to receive their normal compiler and other unit grants.

The cache ledger identified the dependency partition as area `dependencies`. Its dry run found nine eligible old generations. The scoped execution queued behind another collector and reported zero reclaimed bytes. A new g1-m22 test attempt, started after the worker again had headroom, was refused because the shared fleet store did not answer.

By 10:31 UTC the smaller local release had received its 512 MiB input-scan grant and read 29,952 inputs. It was waiting for the 1,024 MiB starting grant. Direct mesh status reached both g1-m10 and g1-m22, where it reported zero orphans and zombies. The shared store failure on fleet test submission remains independent of that direct reachability.

At 10:45 UTC the resubmitted release remained queued after its input scan, waiting for the 1,024 MiB starting grant. Native standalone inline decoding and GLB writer proof retries were also queued on 192 MiB grants. The Pages checkout had no index or verified release receipt. Scoped source syntax and independent fixture validation passed, and the exact installed browser workflow remains pending.

At 11:02 UTC the additional g1-m12 run reached worker selection but the worker refused it because its setup record was stale. Fleet readiness attributed the stale record to an inactive readiness loop. The documented direct restart reached the worker, which reported that the agent was absent and no restart occurred.

At 11:17 UTC the managed local release still waited on the 1,024 MiB starting grant. Native standalone inline decoding and GLB writer proofs remained queued. The g1-m22 fleet worker had a queued operation and passed the latest headroom screen, but its readiness process continued to report an unresolved module in the frozen release input. The first-party closure reader resolves the path from the live filesystem and reproduces the remote error if that file is hidden from the injected reader. See [fleet readiness](fleet-offload-readiness.md). The latest PNG metadata fixture passed the independent Python oracle and scoped Rust syntax parsing.

At 11:28 UTC the local release had waited more than 54 minutes for its 1,024 MiB starting grant after completing input scanning. The exact g1-m22 action reached upload and was refused on headroom. The subsequent any-worker retry stopped after waiting 8 seconds for the shared-store replica divergence report. The capacity and store blocker g1-m10-1019 was confirmed, and the missing readiness loop on g1-m12 was recorded as g1-m10-1046. The release remains queued.

Independent checks passed again for self-contained geometry and image export, KTX2 dimensions, JPEG dimensions, the nine WebP fallback cases, the 40 thumbnail cases, and the enriched archive manifest with UVs and three external resources. Scoped Rust syntax and whitespace checks passed. The staged archive model can lend its original JSON pages, but the live editor wire receiver still requires a single contiguous original-source slice. See [the JSON source boundary](json-member-source-boundary.md). No verified Pages receipt or installed bundle is available.

At 11:33–11:34 UTC the combined stdio-mesh and stdio browser descriptors and the browser assets release started through their documented local entry points. Both own independent prerequisites and queued behind the existing engine prerequisite. The descriptor command selects both plugin IDs under a single frozen source capture. All three live jobs were polled. The temporary retired-cache plan was cancelled after it queued behind an active dependency publisher holding its image and namespace leases. No cache was removed.

The current glTF site declares the editor engine. Its contribution leaves Graph omission unset, so the existing distribution selector retains Graph as a default prerequisite. The new native browser-site selector exists locally. The live route's imported implementation entry is absent. The established release chain remains selected.

Independent Pages routing, GLB integrity and duplicate-package fixtures passed. [Pages routing and rejected-file smoke](pages-routing.md), [GLB buffer integrity](glb-buffer-integrity.md), [duplicate paths](duplicate-package-notice.md), and [generic-image inspector feedback](inspector-generic-image.md) cover the work and verification limits. Native and the exact installed Chromium smoke remain pending.

At 11:43 UTC the manual 1,024 MiB engine wrapper reported a maximum reachable grant of 941 MiB while the declared browser-tools root command asked for 768 MiB. The latter was initially held behind the former despite 843 MiB of room under its own authored admission policy. Once the standard release command was verified in the ledger, the obsolete wrapper was cancelled at its admission wait. No Rust output from the wrapper was discarded. The replacement requests the original release-mode editor and Graph outputs and still uses normal nested compiler admission. A native root launch does not expose a documented queue-age transfer option. Descriptors and assets retain their existing places, and the engine, descriptors and assets were all live after the change. The two standalone native requests remained live.

At 11:44 UTC the official browser assets prerequisite exited successfully, and its release port-assets output contained canvas fonts, compiler fonts, emoji fallback and icon pack. The official editor/Graph engine command reached the editor WASM producer and the browser descriptor command entered components:describe. Both remained live. The local Pages checkout had no release receipt or installed bundle. The [native segmented cancellation prerequisite](native-segmented-command.md) and [paid JSON scanner boundary](ascii-source-work.md) are separate from the current synchronous glTF file route and still require native verification and production integration.

At 11:49 UTC the editor WASM producer had logged 122 Cargo compilation starts and remained live through managed unit-grant growth waits. The stdio and stdio-mesh descriptor run completed catalog synchronization, then reacquired its reservation and entered its Cargo phase. It also remained live. The managed browser assets stage had already exited successfully. The earlier capacity queue issue was confirmed on g1-m10-886 with the observations and the admitted root commands. Chrome is installed on this host. The Pages checkout has no verified build, and the exact installed browser workflow has not yet run.

The current distribution runner uses the authored Vite owner `os-dev:stdio-gltf:react` for `dev browser-build stdio-gltf release`. The current storage layout derives `m/vite/release/ba44ee79706d1095/out` under the mounted products partition from that owner. The compiler stages this output only after Vite exits successfully and the admitted inputs are rechecked. The specific output folder was absent before the build. The Pages publisher will still require the exact Chromium preview receipt for this distribution.

At 11:54 UTC the editor producer had logged 213 Cargo compilation starts. The descriptor job reused its 204,221-file frozen source snapshot and reached the scheduler receipt. Its Cargo product lane is currently held by a separate active draw descriptor build. The waiting command reports that it holds no compiler resources while waiting. The launcher exposes an alternate repository compiler placement, but source inspection did not establish equivalent publication on a different lane, so the existing command stays live.

The editor WASM producer completed and staged a fresh six-file release package at 11:57 UTC, recorded under `browser/release/wasm-packages/901f7777ac37d0b41cc143fe`. An independent WebAssembly validation accepted its 2,998,751-byte engine and all six receipt paths exist. The running engine command moved on to the Graph producer. As of 12:01 UTC the component descriptor job was live and still waiting for the shared compiler lane. The test-only paid ASCII boundary also now denies an overdraft-only turn before reading and has an independent regression fixture. See [the Source review](source-review.md).

At 12:10 UTC the editor and Graph command was still live and had logged 527 Cargo compilation starts across both engines. The descriptor command was live and still waiting for the shared compiler lane. Lease inspection confirmed an exclusive Cargo custody claim held by the other build. The documented alternate compiler placement uses a different physical repository cache volume. That volume had no existing unit cache or copy of the active product lane. No duplicate cold descriptor compilation was started.

A dependency file changed during Graph compilation. Cargo emitted a deferred source-digest mismatch. The current source-witness implementation emits that event when it holds the previously admitted source bytes. The event by itself does not establish a failed build or a fresh product. Publication still needs a successful result.

The existing missing-BIN fixture now agrees with the stricter importer. Khronos reproduced its missing-data error, and the scoped Rust syntax and whitespace checks passed. The native malformed-file suite remains pending. See [the GLB corpus review](glb-archive-read-only.md).

At 12:19 UTC the declared glTF Vite input query found receipts for both browser engine paths, the font package, and all seven Canvas asset trees. The Graph receipt still predates its running rebuild. The component descriptors and full Vite bundle remain pending. A fresh local fleet status reported zero orphans and zero zombies. No processes were stopped.

At 12:22 UTC the descriptor run cleared the shared Cargo lane and started producing compiler artifacts. At 12:25 UTC it was reading build provenance under the existing frozen source capture. The Graph job had reached the actual `semio-os-node-graph` crate after its dependencies. Both jobs remained live. The verified browser preview receipt was still absent, and the Pages checkout contained its original files.

The [Source-bound archive preflight](archive-source-preflight.md) exercised the shared model-owned StableSource and archive directory turn, cancellation and close receipts in a test-mounted fixture. Its Python ZIP oracle and Rust syntax checks passed. Native execution and the live archive cancellation integration remain outstanding.

## Graph source recovery

At 12:29 UTC the Graph route compiled through the Graph component and stopped while growing its grant for wasm-bindgen. Re-admission of the live Rust closure found an unresolved Pack cursor module. The local parent briefly declared the module twice. It then settled to one `source_turn` declaration and one `funded_body` declaration while both companion files were still absent locally.

At 12:32 UTC an authorized mesh read returned both files and their parent from `g1-m21`. The parent bytes matched this checkout exactly. I checked the byte counts and SHA-256 digests in the peer receipt and added only the two missing files, with exclusive creation to protect concurrent writes. The normal Graph-only release retry entered the managed queue immediately after the recovery.

The standalone Rust inline resource decoder ran against all seven neutral budget fixtures. Its results matched the independent base64-js and URL codec oracle.

The descriptor route invokes the selected component driver with the release browser facet. Source inspection verified that this facet runs transpile and optimization, then publishes the browser component and receipt before marking a component complete. The subsequent Vite route refreshes its retained playground session before bundling those staged components. No separate component producer is indicated by the release route.

At 12:35 UTC all 29 static-site publisher tests and the independent archive and malformed GLB smoke input checks passed. The installed Chrome launched headlessly and returned the expected RGBA pixel from a WebGL2 canvas. The standalone native pick schedule passed four tests. The official focused Rust request selected the malformed corpus and three retained archive tests from the glTF model library. The actual glTF application smoke is still pending.

At 12:42 UTC the Graph retry had passed all 593 source-admission units and compiled to the OS kernel and presentation crates. The descriptor run had processed 631 units, with neither component published yet. The canonical module directory was confirmed as `.cache/b/p/m/browser/release/modules`; the declared stdio and stdio-mesh products were still absent. The native glTF tests selected the expected library in lane `p2414d` and waited for their 3,337 MiB Cargo request. The local fleet readiness query could not read the store, and the documented remote test-file route does not expose the exact native filter. The independent Khronos GLB layout oracle passed all five layouts.

The [live archive integration review](archive-live-integration.md) and [FileWork ownership boundary](file-work-preflight-boundary.md) identify the remaining production progress and cancellation work. The currently registered file reducer is synchronous. Sharing the model preflight and the staged editor work requires a single Source type and an authorized transfer across the current test-crate boundary. No production imports or Cargo manifests were changed for this review.

At 12:46 UTC the frozen descriptor build found a Rust `E0063` in the direct retained-command emission constructor. It had processed 722 units when the compiler exited 101, with zero component links. The live constructor omitted the same fields. The fix initializes `genesis_committed_incarnation` and `archive_committed_incarnation` to `None`, matching the reserved and inline constructors before an artifact replacement commits. A scoped Rust syntax check passed, and the same original browser-describe command began a fresh snapshot after that change at 12:47 UTC. The native browser-site entry point has arrived, but its generation-reader import remains missing locally and native help does not advertise it. The established release pipeline is still the viable route.

The Graph retry passed Cargo and wasm-bindgen and published a new release receipt timestamped 12:47:12 UTC. All six owned files exist, and WebAssembly.validate accepted the 6,100,063-byte Graph module. The root command proceeded to its fonts-only step. A confirmation of the original shared source re-admission failure was added to g1-m10-1010.

The complete Graph and fonts command exited successfully. The native GLB check passed five container layouts across five fragmented widths and matched three independent canonical writer outputs exactly. The writer also reused the provided buffer allocation in each case. The combined fixture oracle passed bilingual accessibility names, camera and viewport calculations, view masks, matrix edits, scene commands, and animation edits.

The descriptor retry captured source digest `7309c3a1d4a5bc33242d24d806a0186e369bfd44e01336434fbeec3dd55ebead` in lane `q3515bc`. The frozen emission source contains the fix and matches its live SHA-256. The glTF package and editor command entries were also byte-for-byte identical between the snapshot and the live paths checked. The Pages smoke records same-origin request count and transfer bytes at the readiness milestone alongside startup time.

At 12:56 UTC the fleet refused the full glTF model test-file route at 4,096 MiB because no eligible worker had that much headroom. The selected g1-m18 retry at 2,560 MiB reached action upload, then the hub refused it because the worker is drained due to disk pressure. No remote native tests ran. The local four-test request remained live under admission. At 12:59 UTC the descriptor retry had emitted 161 compiler artifacts from its frozen source and reported no Rust error. The Pages checkout contained `.git`, the existing README, and the intended CNAME, with no release output.

At 13:10 UTC the corrected descriptor retry had emitted 422 compiler artifacts in its descriptor-emitter prerequisite. No Rust error appeared in the retry, and neither of the selected browser components had yet been staged. The exact focused native request remained queued. The supported browser-describe release route has no published-emitter option; the documented validated pin belongs to the prepared React prototype route. The installed Pages workflow still awaits a complete distribution and its exact browser receipt.

The Chrome startup transfer probe passed against a local page with a known script. It counted completed same-origin requests and their transfer bytes against requests independently seen by the server. The preview pack now passes the same startup-root option as the static-site command, so both flows preserve that part of the packing contract.

The browser smoke now opens the Resources section after archive import, selects the named image, and checks that its accessible inspector thumbnail decodes at the neutral fixture dimensions. The expanded archive input check passed. Installed Chrome independently decoded the exact fixture JPEG at 7 × 3 pixels. The editor-side thumbnail interaction remains part of the unrun full smoke.

The bounded GLB framing cursor is mounted in tests. It uses caller-owned pages and contiguous span copies while retaining the existing format constants. Its independent reference parser and glTF Transform check passed. The native harness now exercises the actual cursor against independently verified canonical frames across five page widths, with denied and changed-source turns. Its standalone compilation remains queued.

The [FileWork archive integration](file-work-archive-integration.md) batches shared model testing types, an original-operation paid exclusive transfer, and real staged single-archive preflight with ordered paid close. The independent ZIP oracle and Rust syntax checks passed. The former native request was formed before these test manifest changes and was still in Cargo admission. It was cancelled with exit 130. At 13:21 UTC a fresh exact model and editor test request was submitted with the updated archive, Source permit, GLB cursor, and malformed corpus selectors. Live file routing is unchanged, and the staged integration has no completed member-decode or snapshot frontier.

The native standalone export proof compiled and passed. The real Rust cursor matched all six neutral byte fixtures and three independently Khronos-validated exports across the configured five bounded page widths. The known source identity denial and zero-work paths were exercised by the same binary. A further exact test-owner check showed that the three framed-export unit selectors belong to the schema crate's export component, so the former request was superseded before compilation. The corrected request selected ten tests across the model, schema, and editor crates. The descriptor retry had emitted 589 compiler artifacts at 13:28 UTC. A local status sample reported no orphan and one transient zombie; a direct process lookup showed both that PID and its parent had already exited, and no process was terminated.

The corrected release snapshot linked its descriptor emitter at 13:31 UTC and completed source admission. At 13:39 UTC the live lease graph showed the glTF descriptor command queued for the release Darwin emitter singleton behind a progressing Draw descriptor build. The wait edge has no reported cycle. No session or lease was interrupted. The separate g1-m21 model test attempt reached remote admission and was refused with 229 MiB available against its 2,560 MiB request, leaving the exact local job in place.

The [Source-bound candidate frontier](archive-candidate-frontier.md) now drives the original intake to the first normalized archive candidate with funded stable path storage. The independent ZIP oracle passed. [Package custody review](archive-candidate-index-custody.md) found the candidate must enter a single private package actor that owns the actual index and prior quota. Global admission and decoder completion are still pending.

The GLB stream now shares framing with the slice cursor, meters JSON EOF and checks the measured extent. Its standalone native verification is queued. A neutral UTF-8 GLB fixture covers a node name containing German text, Japanese text, an astral character and JSON escapes. Independent Python framing produced the expected bytes, Khronos Validator accepted the GLB and glTF Transform read back the exact name.

The descriptor release cleared the Darwin emitter singleton around 13:41 UTC and moved into component planning and build-record validation. At 13:49 UTC the corrected emitter was being read as a shared browser release artifact. Both selected component receipts were still absent on the last check, so the Vite bundle and Pages smoke remain pending.

The [staged package actor](archive-package-custody.md) receives the existing collection through paid original construction, derives quota from that collection, and routes the candidate through its actual index and reservation. The staged duplicate fixture checks refusal before opening the local header. Independent ZIP input validation and Rust syntax checks passed. Native execution is pending, including the additional three archive selectors and the three measured GLB selectors.

The [borrowed JSON subtree adapter](gltf-retained-export.md) uses the real bounded sink over the glTF JSON enum. Independent Node validation passed nine neutral vectors. The exact adapter and mount parse in Tree-sitter, and both test includes resolve. The test file exercises a generic associated type that the local Tree-sitter grammar rejects; native Rust must verify the fixture. The review found that repeated source-path walks can use more per-edge work than the sink reports, so this adapter is still test-mounted.

A defensive ZIP source review found that the current local-range checks cover signature and bounds. A follow-up should share budgeted local/central field and name checks across both directory paths while respecting descriptor flags and the existing explicit ZIP64 limits. PKWARE documents the role of bit 3 and the CRC/size representation when a descriptor follows the file data. [PKWARE ZIP APPNOTE](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)

The [Source-bound member verifier](archive-source-member-verification.md) now drives the held intake through the local range and bounded stored/deflated decoder, verifies CRC, and closes the decoder before MemberReady. The neutral ZIP oracle and Rust syntax checks passed. The staged path deliberately stops before adopting the verified body into the collection, completing the package, or enabling the live file command.

At 13:54 UTC the selected browser component pass had processed 47 Cargo units and reused 46, with two fleet units active. The native follow-up test requests were still live. The fallback Cargo store rejected additional lanes while projecting roughly 4 GiB of writes in the running flavour and finding no idle lane to retire. Read-only storage checks found about 16 GiB on the host volume, 1.2 GiB free in the mounted products volume and 5.5 GiB free in the adopted compiler volume. The retired-cache dry run found no candidates. The local worker's separate managed reclaim dry run returned request `1e9d4e8c8f54` without an answer in 30 seconds. No cache was manually removed.

The test-mounted [member adoption](archive-source-member-adoption.md) transfers the verified body into the same owned collection, funds its slot and commits its reserved quota once. The cancellation path retires a body that was never adopted. Independent ZIP fixture checks and syntax parsing passed. Native execution, intake acknowledgement, the next-member loop, completed snapshot creation and live publication remain pending.

At 14:02 UTC the selected browser component pass remained live at 695 units processed, 491 reused, with no Rust error reported and no selected component staged yet. The local native test and standalone GLB stream checks remain live. The managed reclaim dry-run status still showed only the outstanding request and no claim by an owner. No caches, worker grants or active release products were removed.

At 14:03 UTC the selected browser component pass remained live at 720 processed units, past the previous constructor error at 696. No new Rust error was reported and neither component was staged yet. The initial focused, continuation, borrowed subtree and standalone stream jobs all remained live. The build remains on the corrected frozen release snapshot; the newer archive and export work is test-mounted and does not change its live file commands.

At 14:05 UTC the component pass deferred before linking either selected component. Its detailed report `wJGaocg/r/report.md` records zero failed compiler units and identifies compiler-admission timeouts, including the actor input wire. The original process automatically re-entered the warm component build. At 14:06 UTC it acquired 387 MiB of compiler growth. The previous missing-field error did not recur in this pass.

The three queued native model/editor/subtree requests had produced no test result. I cancelled those requests with exit 130 to remove their queue and lane reservations while the release retries. The smaller standalone GLB stream check remains active. I will rerun the merged exact native selectors when the release compiler clears admission. Other workers and shared services were left running.

Restated the declared release artifact preflight from the current glTF contribution and production paths. All ten engine, font and Canvas requests had the expected receipt owner and all listed physical files. This did not substitute for the two browser component receipts or final Vite build.

The managed release retry is live at the compiler writer headroom gate. At 14:17 UTC it reported 2.79 GiB free against 4.00 GiB required. Its adopted compiler store and a progressing Draw build have shared writer leases on separate release lanes. The gate already runs its policy-managed relief. The clean skill excludes mounted build-cache partitions, and neither targeted dry run identified removable data for this compiler image. No live process or cache was manually altered.

The standalone GLB stream check reached memory admission twice but returned exit 75 on an incoherent sealed tool partition group. I used the reported queue timestamp for the one retry. A separate light `rustc -vV` succeeded and establishes binary availability only. The revised stream cursor has no native result from those two attempts.

The [multi-member archive continuation](archive-multimember-continuation.md) retains one collection and advances the same funded intake through two members to a private completed package. The [snapshot lending bridge](archive-snapshot-typed-join.md) lends the actual package's paged glTF entry and sidecar under original Source checks. Their independent ZIP, glTF Transform and Khronos fixture validation passed. The [typed receive review](paged-json-typed-receive-next.md) identifies the remaining contiguous typed receiver boundary and missing accounting for paged source reads. These Rust integration tests were authored but have not run.

The [canonical export work](gltf-retained-export.md) corrected the camera content roles, morph and primitive ordered maps, and staged a complete borrowed asset subrecord. Independent neutral JSON vectors and scoped syntax and whitespace checks passed. The release still uses the earlier sealed source. Native verification of the newer production projection changes and the full live export connection remain required.

At 14:25 UTC the original descriptor retry still held live compiler writer custody with 2.75 GiB free against 4.00 GiB required. I confirmed with a temporary case probe in this ticket that the checkout volume is case-insensitive. The repository Rust store path currently resolves to that same device, while the adopted APFS compiler image is separate. The substrate layout requires a detached image for resizing and pins a funded child to its current size. An independent audit found no supported online resize or separately scoped eviction command for this active image. The checkout and compiler stores were left intact.

The standalone GLB stream check is queued through one direct managed Rust invocation, avoiding the earlier nested tool startup. It is still waiting for its memory grant. The [paid paged-member span tests](archive-paged-json-span.md) add original-source admission, deny, ordinal, range, epoch rollback, cancellation and split Unicode checks. The snapshot package also gained a paid two-pass GLB fixture with separate measured and emitting canonical cursors over one retained document, bounded JSON and output pages, cancelled-cursor close and original-source close. Independent format oracles and Rust syntax checks passed for those fixtures. Neither has a native execution result yet.

At 14:27 UTC the adopted compiler image was at 2.35 GiB free with the same 4.00 GiB threshold and both release writers still active. A read-only count of the two `cleared-units-*` directories found about 46 MiB of allocated file blocks combined, far below the shortfall even if fully reclaimable. Their `moved.json` files identify the adopted unit-store root. I did not establish safe removal authority or delete either directory. The managed standalone GLB stream check reached a 3,584 MiB capacity request and continued waiting for memory.

The [generic JSON work review](json-generic-read-accounting.md) traces demand-time and post-admission source lookups in the actual grammar. It stages two ignored desired-contract regressions and keeps the paged typed receiver gated. The [retained export work](gltf-retained-export.md) adds a test-mounted URI cursor that accepts at most one paid prefix or Base64 quartet operation per turn over borrowed bytes. Neutral JSON and Base64 vectors passed independent checks. The new Rust tests have not executed, and the canonical URI projection and live export remain pending.

At 14:30 UTC the original descriptor retry had passed its space gate. The adopted compiler image had 6.36 GiB available, and the same frozen attempt resumed with 748 reused units and one fleet unit active. Neither component had been staged at that observation. No manual cache deletion or resize preceded the recovery. I cancelled the optional direct standalone stream compilation with exit 130 to leave memory admission to the release. It produced no Rust result.

[The WebAssembly session probe](release-wasm-session-smoke.ts) passed on the actual published editor and Graph packages. Bun instantiated both JavaScript bindings, edited Unicode text, exercised Graph coordinate and selection state, and round-tripped a DAG host snapshot. Installed Chromium independently loaded both JavaScript bindings and both real WASM binaries over a per-run loopback origin with the WASM MIME type. All four responses were HTTP 200, and the browser sessions returned the expected UTF-8 editor text and Graph selection state. This is engine runtime evidence. The `stdio-gltf` Vite site still needs both component receipts, the full Chrome workflow smoke, and an installation smoke in the Pages checkout.

At 14:34 UTC the resumed component pass reported 19 newly processed units, 748 reused and four active fleet units, with neither component staged. The current authored glTF subtree has 22 modified and 27 added source or fixture files compared with the sealed build input. This includes the newer canonical serialization changes and test-mounted archive and export work. The release observation applies to the sealed input only.

The [Pages smoke harness](pages-smoke.ts) now records first visible viewport time and observed WASM requests and transfer sizes at both OS readiness and first visible viewport. The archive input validator passed after that edit. Static tracing confirms that the Graph binding is registered as a dynamic import, and the Graph surface creates its session on mount. This does not establish a home-page transfer count. The new timing fields will provide the actual request evidence when the glTF site is built.

The [paid lookahead](json-paid-lookahead.md) stages a bounded test-only primitive for initial JSON delimiters. The [retained buffer lens](gltf-retained-export.md) validates and borrows an index-aligned source buffer, pays for cursor state and retires the alias before its root. Independent neutral checks passed. Native execution and the live grammar and canonical URI integration remain pending.

At 14:42 UTC the frozen compile reported three E0277 variants and one E0308 from the RetireOwned derive of GltfAttributeTree. The immutable source used Array(Vec<Self>) without recursive retirement. The live source already uses #[retire_owned(recursive)], Vec<GltfAttributeTree> and the shared derive Self rewrite. I collected the diagnostics, cancelled the old job with exit 130 while it waited for unrelated Cargo growth, and at 14:43 started the same supported command with a fresh source capture. Its log is `🗑️generated/release-browser-descriptors-live-recursive.log`. The earlier sealed source was left intact. Neither browser component receipt was present. A separate React rig test request timed out after 300 seconds with no result.

The authored local-site selector resolved the same full stdio and stdio-mesh owners on both live and frozen source. The direct full owner import currently fails on missing descriptor.ts, and the native browser-site driver also lacks its generation module. No partial alternate products were written.

At 14:45 UTC the fresh descriptor invocation was still in source and resource admission. It recorded automatic source-capture retries when `bun.lock` changed under observation. I did not edit the lockfile. The Pages checkout still contained only `.git`, `CNAME` and `README.md`. The latest [BasisU notice](basisu-editor-notice.md), [archive original-source lookahead](archive-original-json-peek.md), and [canonical reference vectors](gltf-retained-export.md) are awaiting native execution. Scoped whitespace and Rust syntax checks passed.

At 14:47 UTC the fresh descriptor attempt captured `/Users/ueli/.l/3f08/c/be6ea7926ce6` with digest `be6ea7926ce6a67d97b11ebecd38082785a9011f915ac8664d3ccf34bd7d492c` and obtained Cargo lane `q499be5`. The immutable attribute recursion fix, new recursive-retirement test, canonical projection and BasisU inspector source all match their live files byte for byte. The report [snapshot retirement](snapshot-recursive-retirement-release.md) records the first failure family and the fresh case to verify. No component linking or Pages output has been claimed.

The [local-site descriptor proof](local-site-descriptor-proof.md) gained its missing exact JSON/pack byte check and closed selection envelope. The existing held integration test passed one test and 12 assertions on the live source. Its requested frozen source could not seal because of a separate missing task receipt import. That leaves no frozen integration result for this check.

At 14:59 UTC the fresh emitter had emitted 519 compiler artifacts with no Rust errors reported, and the compiler image had 4.96 GiB free. The earlier completed emitter emitted 1,240 artifacts, which is not an exact denominator for the fresh source. Both browser components and the Pages installation remain pending.

At 15:01 UTC a live dependency probe loaded the browser-build catalog and builder. The Pages pack and publish modules could not load because their new shared `📐️policy/🟦️.ts` dependency was absent. The older packer establishes a 20 MiB maximum and positive safe integer sizes. I restored that exact shared bound with a neutral 12-case fixture. The new focused test passed with Ajv as the independent oracle, both live modules loaded, and the 29 existing publication and 18 pack tests passed. The smoke and publish chain still requires the actual glTF browser output. At 15:05 UTC the fresh emitter had emitted 617 compiler artifacts and the adopted image had 4.65 GiB available.

At 15:14 UTC the fresh frozen descriptor emitter reported `stage: complete` and `result: built`. Its executable was 5,159,920 bytes, and the compiler image had 4.66 GiB available. Both browser component receipts are still required.

The [native browser-site plan](browser-site-plan-data.md) passed four tests and 22 assertions. The [native-site collector](native-site-generation-audit.md) passed six real managed Bun tests and 58 assertions on the live source. Its browser-site module imported successfully. This confirms focused behavior and the import path. The full glTF release remains pending.

At 15:15 UTC the fresh source entered the warm two-component browser pass after the native emitter receipt completed. The selected pass had not staged either component. The earlier MCP renderer test request timed out, so I ran the same four source files directly through the managed Bun test runner. All 31 animation lane, transport, stage and pose tests passed with 4,510 assertions, including independent Three.js comparisons. This is renderer logic verification. The built-site Chrome workflow remains pending.

## 29 December release verification

Current component receipts exist from 21:43 UTC on 28 December. The held Vite output and packed candidate followed at 22:17–22:18 UTC. The existing candidate identifies itself as preview release `2405d57416743e7d…`. The later [native test and correction report](native-test-results.md) and [receiver/codec report](receiver-codec-pairing.md) record source changes after this candidate. This candidate does not prove those corrections.

Reproduced the candidate failure against its actual receipt and assets. Chromium reached the editor shell with an unfinished Untitled document, zero 3D viewport hosts, and an Outliner rejection for `unnamedControl` at node 21. A separate direct open attempt against the same candidate never produced a file chooser. It does not write a verification receipt. See [runtime diagnosis](runtime-diagnosis.md). The current source already names the Outliner controls and supplies an empty-document scene. A fresh compiled browser run is required. The Pages checkout holds `.git`, `CNAME` and `README.md`.

The full smoke now includes an edit after the final drop and repeats the GLB export after an offline reload to check actual persisted scene state. The independent archive and malformed GLB input claims passed again. The new offline edit check remains unexecuted against a qualified candidate.

At 11:37 UTC I started a fresh canonical descriptor build, with its output in `🗑️generated/release-browser-descriptors-dec29.log`. The compiler volume had 7.19 GiB free. At 11:39 UTC its live command was waiting for 768 MiB of local admission while the host was swapping. No stale component was substituted. The direct [native verification](native-verification-selectors.md) and the successful authoritative browser workflow still have to be proved from the new generation. The [release publication instructions](publish-chain-readiness.md) specify packaging with `SEMIO_RELEASE_KIND=release` and promoting the exact candidate by its smoke-generated receipt SHA-256.

The local `leaked-processes` dry run `be028e211154` remained unclaimed when checked. It reported no verified orphan to stop, and I did not signal any process. The fresh descriptor attempt was verified live while still waiting for its initial memory grant. The offloaded editor regression attempt is queued after worker drain refusals.

The next packed candidate can live at `🗑️generated/c`. The existing candidate inventory at this location would fit in 245 UTF-16 code units, including the longest path. The current pack command permits a distinct output under the workspace. Its production invocation needs `SEMIO_RELEASE_KIND=release`. Use the receipt pin written by the complete Chrome smoke when running the site `promote` dry run and installation. The existing preview remains separate.

The document-opening watchdog now rechecks ownership and edit state after the asynchronous browser-storage lookup, and ignores a late confirmation from an opening that a newer one replaced. The shell checks the same opening identity before clearing its loading state. The authorized auto-reload runs in the turn that decides it, closing the separate 400 ms window in which a new opening or edit could arrive. Three regressions failed before the production fixes and pass afterward. The final start-watch suite passed 34 tests, using SQLite for the storage-lookup cases. The separate guest-recovery suite passed 11 tests. Focused load outcome, selected-file lifecycle, commit ordering and independent hex parsing checks passed 41 tests. The hex interaction check now exercises the current exported component with a real English locale in the isolated jsdom environment, and passed.

The full browser smoke adds numeric transform commit, Escape, undo and redo with independent GLB inspection. It also opens and reopens actual textured GLBs of 3,152,720 and 12,605,992 bytes, then compares their embedded PNG SHA-256 after export. [Fixture recipe](pages-large-input.json) and [fixture verification](pages-large-fixture.ts) validate both original models with Khronos and glTF Transform. Neither the new browser edit journey nor the large browser reopen has executed against a current candidate. The existing candidate failure remains distinct from these checks.

The glTF alternate [held-plan substitution](variant-release-audit.md) passed six tests. The [prepared activation custody repair](variant-activation-custody.md) passed three activation tests and four completion/forged-cut tests. These prepare a smaller genuine glTF route. The canonical Pages build still selects the ordinary release components. The same canonical command remains live in local admission, and the separate remote editor regression has reached cargo-test preparation on g1-m21.

The scoped orphan dry run expired unclaimed. The release waiter was still live after re-polling, and I did not start a duplicate or change any other process. The focused source whitespace check passed. The Pages checkout remains unpromoted.

The g1-m21 native editor suite completed with 138 passing and 14 failing cases, including the intentional panic digest. Open over existing edits passed the undo and redo regression. Corrupt-file recovery failed on the first input with `turn.demand-exceeds-turn` instead of the named invalid-document fault. The corrupt-file regression now mounts a prior document before opening the invalid inputs, asserts that the prior document stays open, and prints the complete fault. Khronos and glTF Transform verified the two good fixture documents and refused the malformed assets with missing sidecars. fflate independently refused the invalid ZIP. The same-worker native rerun was refused for headroom. The any-worker rerun found no ready checkout and reported a local fallback. No new native test result was available at this checkpoint.

The seven live-edit failures reached mounted cleanup. The close diagnostic now records the first occupied backing alongside the outstanding demand. The original failing operation has not been re-executed with that diagnostic. The [staged archive follow-up](staged-archive-native-failures.md) documents the retained Source binding in the shared constructor. The helper now settles that binding before reporting success, with strengthened deadline and grant assertions. The [bounds and receiver follow-up](native-bounds-receiver.md) documents the independent Three.js Z-up check and the fixture retirement route that now carries the required Source turn. Those Rust changes still require a native run.

The browser release smoke now selects the shipped Demo and checks actual viewport mesh and instance output. It re-exports the asset, independently verifies the existing neutral manifest, and compares embedded texture digests with the source GLB. The original Demo passed Khronos and glTF Transform verification with one embedded image. The browser smoke also checks that the edited model stays rendered and exports identically after switching to Viewer and back. Animation transport checks exercise utility overlap, the visible scrollport and pointer hit testing at desktop and 375 by 740 CSS pixels. [Selector and geometry audit](smoke-layout-design.md) records the source evidence. These browser journeys await a current release candidate.

The original g1-m21 run passed the focused import test that reports the corrupt filename and localized reason in both languages. The mounted command regression remains the failing path. The live-edit tests were closing with a different policy from the one they mounted and settled with. Their close now uses the same interactive policy as mounting, without changing production grants. The [fleet result](native-fleet-followup.md) records the exact demand and the pending native confirmation.

The [prepared Pages route check](prepared-pages-route.md) verified with the actual public parser and Ajv that the current signed source-cut request is authored specifically for the Layout Hub workflow. The prepared glTF alternate component custody does not expose a public route to promote a Pages artifact. A qualified release remains dependent on the ordinary component descriptor chain. Recent read-only process checks found a large active system file-event daemon and no memory-bearing zombie to reclaim. The canonical descriptor waiter remains live.

The browser smoke also opens an independently assembled required-BasisU GLB, checks its decoded inspector thumbnail colour against the ETC1S reference and re-exports the original embedded KTX2 bytes. The 1,668-byte GLB fixture passed Khronos and glTF Transform verification, including the extension and the retained 600-byte image. ktx-parse independently checked the original image dimensions. The browser thumbnail and round-trip await the rebuilt candidate.

Fleet blocker `g1-m10-1057` records the native rerun issue. Blocker `g1-m10-1059` records the absence of an exact portable descriptor action and the current local memory wait. The latter is accepted at priority p1 under this ticket.

The [optional WebP fallback](webp-fallback-work.md) now carries the declared core image into the renderer and retries it if the preferred WebP fails decoding. Valid WebP remains preferred. Required WebP does not silently use the core fallback. The focused renderer and image-store suite passed 8 tests and 47 assertions, including independent Sharp and Ajv checks. The new Rust scene regression remains pending.

The expanded smoke harness passed strict TypeScript checking with the local test-only Khronos declaration. Its standalone archive, Demo and BasisU inputs passed verification. The exact local native fallback was traced from its original fleet invocation to a live 768 MiB wait. The free hosts in the latest fleet sample included a worker whose readiness roles are disabled and one whose readiness record is stale. The Pages checkout still contains its CNAME and README with no promoted site.

The [portable descriptor operation audit](fleet-browser-describe-audit.md) confirms the existing emitter offload requires an already-built component. It records the dedicated retained-source worker precedent, the closed operands, worker-signed content manifest and authenticated local publication adoption needed for full offload.

The canonical descriptor process briefly entered source admission at about 12:20 UTC. It automatically restarted when a concurrent source update interrupted its module imports. A fresh Bun import confirmed the reported `refuseCargoManifestV1` export is present. The same owned process has a new live 768 MiB waiter, `ZkZAF1EiQ_MtW3Eqrb4WJQ`, and has yet to produce fresh descriptors.

The local editor rerun received an outer capacity grant at 12:22 UTC. Its exact process tree then reached `repo tools verify rust`, PID 42038 and 512 MiB request `59014ba11f1fb57ad192af84a05275b7`, which is still waiting. It has not produced compiler or test output. Its captured source predates the final constructor accounting repair. The current [staged archive correction](staged-archive-native-failures.md) pays for retiring the Source binding in the same-turn quote, keeps the completion witness until a funded settlement action clears both, and covers an unrelated prefilled candidate. It needs a native run from the corrected cut.

The Source preview and Apply now share a borrowed node-name preflight and the exact 1 MiB pretty-source gate. The preflight avoids full serialization when node names alone exceed the limit. The current JSON representation and scalar offsets are preserved. The independent TextEncoder and Ajv oracle matched five cases at both gates, including the case where names alone equal the threshold and JSON structure puts the source over it. [Source admission evidence](source-admission-audit.md) records the still-unbounded work for other metadata and the outstanding Rust run.

The Pages smoke now pastes and applies real Source drafts through the editor's clipboard route. It checks that malformed JSON leaves the exported document byte-identical, that Discard restores the previous draft, and that a valid non-BMP node rename appears in the Outliner and survives export, a Viewer/Editor switch, and offline reload. Khronos and glTF Transform independently verified the valid input fixture and Khronos rejected the malformed draft. Strict TypeScript checking passed. The interaction itself awaits a rebuilt release candidate.

The [incremental pretty-writer design](source-pretty-projection-design.md) identifies an existing paid pretty cursor. The current borrowed glTF camera representation includes absent optionals that the Source formatter omits. A source-specific projection and exact byte-parity checks are prerequisites to replacing the current formatter.

At approximately 12:29 UTC the restarted descriptor request received its grant. It published the browser support shims and shard worker, then entered the canonical component description stage. Cargo preparation detected shared source changes and retried; its latest output reports an assembled stdio catalog and composition. The original command remains active with its grant. No newly completed descriptor set or Vite build has been verified. [Component receipt checks](component-output-custody.md) identify both exact owners and show why the existing mesh output cannot supply a current release.

The descriptor command ended with exit 1 during source collection at about 12:38 UTC. The store backbone declared a new unconditional `replay_ordinary` module whose Rust file was absent. The declaration was its only source reference found across framework, Hub and products. Running the production WASI closure reader directly reproduced the same error. Removing the two dangling lines made that focused closure resolve seven sources; the independent Rust parser also accepted the file. The corrected canonical invocation is running under a new handle with log `🗑️generated/release-browser-descriptors-dec29-store-fixed.log`.

The [meshopt export repair](meshopt-placeholder-export.md) preserves missing required fallback buffers in glTF and GLB. The expected wire layout passes Khronos and glTF Transform with the meshoptimizer decoder. Leading placeholders can be moved when all declared extensions are EXT meshopt, with core and meshopt indexes remapped. GLB export refuses that remap if other extensions are declared. The existing native test cut predates the repair. Repo dry-run routes the new export regressions through native `semio-s-artifact-stdio-gltf-model-schema` tests.

The large browser reopen cases now capture frame gaps and visible import/handoff status during actual file opens and GLB downloads. These observations need a rebuilt site and cannot establish cancellation on their own. [Live file work boundary](file-work-current-boundary.md) records why the test-only retained actor cannot yet replace the live route. [Source smoke review](source-smoke-check.md) confirmed the canvas editor's paste handler, local rejected-draft custody across tabs, and the separate Inspector tab needed for export. The browser test now returns to Inspector for downloads and checks the failed draft on returning to Source. Strict TypeScript and the independent source input check passed again.

The corrected descriptor retry received its 768 MiB grant and reached component preparation again. The scoped [module-mount scan](rust-module-mount-audit.md) found a separate missing production replay probe in the Store engine. The same WASI closure reader reproduced it directly. The missing module is publicly re-exported, a native Store test already calls its method, and the adjacent implementation is actively claimed. Its pending publication is tracked by fleet blocker `g1-m10-1061`. The current descriptor run is still active; no fresh component receipt has been confirmed.

The older local editor rerun ended with exit 2 after its 1,980-second budget elapsed while running locally. No native test results were emitted. A fresh standalone exporter test is active in its own local memory wait. The actual crate mount includes the export regression file. The missing test-only atomic inbox [replay frame fixture](replay-frame-input.md) is in source and all 14 cases pass the independent protobufjs reader/writer oracle; its Rust execution is still pending.

The Chrome smoke now opens required meshopt geometry with a leading URI-less fallback buffer and saves both glTF and GLB. The checks require preserved fallback semantics, preserved unrelated buffer bytes and identical decoded triangle positions. The 910-byte input passed Khronos and glTF Transform with the meshoptimizer decoder. Strict TypeScript passed. The browser round-trip remains pending.

The corrected canonical attempt ended with exit 1 around 12:50 UTC on an unresolved `replay_source` mount. The shared backbone subsequently contains three unconditional replay declarations, including the previously removed `replay_ordinary` declaration, whose implementation files are absent. The lifted `replay_probe` source is also absent. The relevant claims belong to active Store work and two authorized fleet checkout reads found no published implementation. [The focused Store closure check](verify-store-replay-closure.ts) confirms that both production WASI entrypoints still refuse. Keep the next descriptor attempt behind fresh green checks for both closures so it can spend its capacity on build work.

The meshopt smoke now uses the combined leading-placeholder and unlit fixture. Its 1,016-byte glTF input passed Khronos and glTF Transform, with independent meshoptimizer decoding and the authored unlit material. The exporter now has a model-owned reference contract for those two extensions. Unknown extensions remain refused for a leading-placeholder GLB remap. The [meshopt regression evidence](meshopt-placeholder-export.md) separates the independently validated output layout from pending actual native execution.

The browser suite now exercises deterministic cancellation before guest decoding. It holds a later chunk of one synthetic dropped GLB, checks partial byte-read progress in Tasks, clicks Cancel, verifies the prior document export stays byte-identical and then opens the normal large fixture. The test-local browser adapter restores native reading during cleanup. Strict TypeScript passed over the full smoke harness. The browser journey awaits a rebuilt release and does not establish interruption of synchronous guest parsing. The focused native exporter run remains queued for 768 MiB.

The [incremental pretty-writer work](source-pretty-projection-design.md) adds an opt-in bounded two-pass collector and a neutral Rust regression for an exact UTF-8 limit, refusal, cancellation and no partial publication. Independent JavaScript encoding matched the fixture. The Rust suite and exact Source projection parity are still pending, so the new collector is separate from the live Source path.

The editor's Open and drop byte-read phase now publishes real byte progress and Cancel in the shell's inline import status. The strip shares the existing transfer's abort owner and retires before guest dispatch. Its rows and cancellation lookup are scoped to the exact shell's stable transfer ref. The latest neutral Vitest suite passed both tests, including cross-shell isolation. The focused real drop integration passed its selected test, confirming progress before dispatch and cleanup. The browser smoke now targets that inline strip, cancels after a held partial read, and checks for a distinct cancelled-model sentinel after recovery and reload. The 3,152,728-byte held GLB passed Khronos and glTF Transform and kept its original PNG digest. Strict TypeScript passed; rebuilt Chrome execution remains pending.

Save now classifies missing required meshopt fallback buffers with the model writer's authoritative predicate before refusing missing resources. The command regression imports the combined fixture through package assembly and covers both download formats, plus ordinary and optional missing-resource refusal. The changed Rust files passed syntax parsing. The independent Khronos and meshoptimizer oracle validated the input and expected output layout; it did not execute the Rust command.

The refreshed Store check at 13:02 UTC still refused both production closures at `replay_large_source` and `replay_probe`. The unclaimed `parent-replay-probe.json` test fixture also remains missing. Its required Debug strings name refusal variants from the unpublished implementation, so the test input could not be established from the existing caller. The native exporter process remained live in its 768 MiB wait.

The local exporter run received its 768 MiB grant at about 13:04 UTC after 1,250 seconds of memory admission. It captured source snapshot `sha256:3bfc1c26f3a1`. Its live managed Rust verifier, PID 85574, is queued for a tool-query grant. No compiler or test results have appeared.

The real bounded-reader cancellation integration passed with a held second browser-style Blob slice. It confirmed the exact per-shell task was cancelled, no import dispatched, and a subsequent GLB reached the mocked guest sink. A further regression now stops a superseded intake after its current slice settles, before it reads another one. The focused drop run passed all three selected cases. The Pages cancellation adapter now uses the same File instance returned by the drop, preserves native reads for unrelated Blobs and restores its test hook. Strict TypeScript passed. [File intake evidence](file-progress-release-audit.md) distinguishes selected-byte work from guest parsing.

The Pages smoke now checks preferred optional WebP and corrupt optional WebP with a valid core PNG. It samples the actual WebGL canvas and checks the exported PNG and WebP bytes individually. The independent Khronos and Sharp checks accepted the valid case, and the corrupt case produced the expected image truncation error and decoded core PNG. Strict TypeScript passed. The release Chrome journey still needs a current build. [WebP fixtures](pages-webp-fixture.ts).

The inspector now keeps the focused-field name during mixed selection and says delete and duplicate apply to the existing selected nodes. When the selection contains only resources, the statement is omitted. Resource names and their fallback labels use the selected language. The five neutral fixture cases passed the independent glTF Transform identity check and the three changed Rust files passed syntax parsing. The native inspector regression and mounted accessibility check remain pending. [Inspector action scope](inspector-selection-accessibility.md).

At 13:11 UTC both production Store closures still failed admission on absent replay modules. The focused native exporter progressed through Rust tool verification into a new 1,024 MiB compile admission wait. No Rust execution or new Pages candidate appeared.

An isolated Chrome run of the production selected-file reader passed with the exact Pages drop adapter. It read 256 KiB, aborted the held native FileReader path, restored the prototype and read the following GLB byte-for-byte. The harness supplies a small standalone progress surface, so it leaves the shipped shell, guest and release route to the full Pages smoke. Strict TypeScript passed for both harnesses. The [paid buffer URI cursor](gltf-retained-export.md) is now available from production code. The Base64 oracle and Rust syntax checks passed, and the live download path still requires canonical tree and publication integration. Both Store production closures continued refusing at 13:17 UTC. The native exporter reached its 300-second 1,024 MiB compile-admission deadline without launching tests. Fleet readiness showed the free g1-m12 host's readiness loop is stale and g1-m21's native readiness is degraded.

The [camera instance repair](camera-instance-smoke.md) gives each rig camera a node-based ID with a distinguishable label. The actual stage suite passed 8 tests and 101 assertions, including Three.js projection parity for three viewpoints across two scenes and returning to the free view. Khronos accepted the shared-camera model with its green marker. Rust syntax and the full smoke harness's TypeScript checks passed. The full Pages browser test now selects the viewpoints, changes the default scene, checks the old camera clears, and verifies that the export still references one authored camera definition.

The [isolated Chrome WebP test](pages-webp-browser-check.ts) used the actual mesh appearance and native image decoder, drawing the preferred red WebP and the recovered green PNG center pixels. Removing the fallback kept the decode fault observable. The test substitutes the standalone Three.js adapter for the React scene host. It still leaves full glTF import, mounted editor and export to Pages smoke.

The intake Cancel stays keyboard-focusable with an accessible disabled state while cancellation is pending. When it retires, focus returns to a still-eligible prior element in the same shell if the user did not move focus. The mounted focus suite passed all three cases. No exact event yet covers every way the underlying effect owner can become stale, so already-running reads check retirement at their next progress boundary.

At 13:23 UTC the production lifted Store closure resolved nine Rust sources. The previously missing replay probe mount was removed by shared Store work. The production backbone still refused. At 13:26 UTC a scoped check found three absent unconditional targets, all absent in an authenticated g1-server read as well. The ordinary replay target remains claimed by active Store work. No release promotion or current candidate was made.

At 13:27 UTC the authenticated fleet accepted the combined native exporter and scene-assembly test request on g1-m21 and froze `sha256:262c6643a707` (213,911 files). The older local run remained in post-deadline compile admission, so it was cancelled to remove the duplicate. The fleet run remains live in preparation with no Rust results yet. A fresh Pages checkout inspection at 13:30 UTC showed only `.git`, `CNAME` and `README.md`.

At 13:36 UTC both production Store closures resolved, with 10 backbone and 9 lifted source files. A canonical interactive descriptor run started, received its 768 MiB grant, and entered components:describe after synchronization around 13:45 UTC. Its log is 🗑️generated/release-browser-descriptors-dec29-current.log. No new descriptor receipt set had settled at that checkpoint.

Viewer previews now keep a local per-document scene choice with a way back to the authored default. Assembly and lane caches include the visible scene. Framing and view presets use the visible scene in both roles. Khronos accepted the new scene fixtures and Three.js independently matched both authored framing centers. Rust syntax and the full smoke harness TypeScript passed. Live browser verification and native Rust execution still await a fresh artifact. [Viewer scene preview](viewer-scene-preview.md).

Guest import cancellation now scopes the operation strip, Cancel and shell busy state to their own shell. Focus returns within the originating shell when a pending or cancelling strip retires. Six mounted focus and isolation tests, nine operation lifecycle tests, four chooser/drop cases and the import-band law passed. [File intake evidence](file-progress-release-audit.md).

Optional meshopt can render a valid core bufferView when its compressed stream fails. Required compression still reports that decode fault. Legal absent required fallback buffers now pass editor Open/Add and the reusable file-set loader. Actual Rust execution of these new cases is pending; independent Khronos, glTF Transform and meshoptimizer oracles passed. [Compressed geometry](compressed-geometry-release-audit.md) and [meshopt admission](meshopt-placeholder-export.md).

At 13:49 UTC the admitted descriptor build ended with exit 1 during its native emitter prerequisite. The SPR archive has an unconditional replay_coverage_wire mount whose Rust file was absent. Its frame and command codecs and app paths already reference the wire types and limits. Both Store production closures still resolved. The extended preflight reproduced the archive failure for WASI and native aarch64-macOS. The new fleet blocker is g1-m10-1063. Descriptor work must restart only after the new archive preflight also passes.

The Pages smoke now opens the optional meshopt model with the intentionally damaged compressed stream, checks that the viewport draws the green core geometry, and inspects a GLB save for the original damaged payload and correct core positions. The fixture and expected export layout passed Khronos and glTF Transform; meshoptimizer refused the damaged bytes as intended. Actual browser execution remains pending.

An authenticated g1-m02 worktree read restored four byte-identical missing sources: the Rust archive wire, TypeScript wire codec, policy and shared coverage bounds. The restored Rust source passed syntax parsing, the TypeScript wire round-tripped a begin tuple, and the canonical archive source closures now resolve on native Darwin and WASI. A new canonical descriptor invocation is active under session 30212, with log 🗑️generated/release-browser-descriptors-dec29-replay-restored.log. At 14:02 UTC it was still in local memory admission. The browser build additionally needs replay-coverage/client.ts.

Authenticated peers published three different versions of the browser client. The shared coverage driver matched byte-for-byte on g1-m18 and g1-m20 and was restored. The local backbone message authority is now byte-identical to both peers. The g1-m22 client passed three cooperative lifecycle cases but wrongly accepted a begin reply naming a different operation. It was excluded. The guarded peer recovery used the exact SHA-256 receipts and created only absent paths. [Archive recovery evidence](archive-replay-wire-audit.md) and [lifecycle checks](replay-client-lifecycle.md).

The g1-m21 native test request exceeded its 1,920-second deadline after freezing the source cut. Its progress stayed at source preparation and no compiler or test result was returned. Fleet blocker g1-m10-1065 records that observability failure. The camera stage and material extension suites passed together after the Viewer changes. The retained-file reader independently passed the real production browser bundle check for a cancelled late keeper result; full Vitest remains pending.

The matching g1-m18 client and wire codec were restored after comparing three peer versions. The chosen client uses the shared bound policy and the live backbone atomic-part classifier. It passed scripted bounded append, read/ack, cancellation during begin and append, wrong-operation rejection, and the wrapped atomic-part exclusion. The g1-m20 client fails that atomic-part probe; g1-m22 accepts a wrong begin operation. The paired g1-m18 wire adds the outer envelope helpers already required by the live command/frame codecs. The actual AppChannel facade imports, and an independent protobuf writer agreed with its outer command bytes. The live codecs round-tripped command and reply and refused noncanonical, trailing and truncated data. All seven release source checks passed.

After the AppChannel repair, the normal light Vitest entrypoints passed three retained-reference chooser checks, four drop and cancellation checks and six mounted focus and shell-isolation checks. The restored descriptor request received its 768 MiB grant after 497 seconds, synchronized and reached components:describe. A separate exact native editor import attempt was sent to g1-m18 after the earlier g1-m21 timeout. Its log is 🗑️generated/native-gltf-import-fleet-dec29-1407.log. Both build and native test results are still pending.

At 14:09 UTC the live descriptor run captured snapshot 2577242dab8f at /Users/ueli/.l/3f08/c/2577242dab8f. Thirteen checked files matched the workspace bytes, including scene and camera code, Open and Save admission, optional meshopt, the byte reader, and all restored replay sources. This is a source comparison, not a component publication result. The descriptor emitter reported 60 changed source files, started its rebuild, and received a repository cargo-image growth reservation. Both final module receipts were still pending.

The pinned g1-m18 native test request was refused because the worker is drained by the hub. An unpinned one-file native retry was accepted and captured sha256:fe56f7be4d12. It is checking managed Rust tools. No native test result has yet arrived for that cut. The remote operation notified the CLI of unread fleet messages, but the currently promoted local repo CLI does not expose the agents subcommand. Authenticated mesh reads and ticket-based coordination remain available.

At 14:26 UTC the local descriptor emitter still owned its compiler lane and had emitted 49 Cargo artifact records from the frozen source. The controller repeatedly requested grant growth before its serial fallback. Its policy is frozen at broker startup and provides no supported live adjustment. An authenticated local host status showed zero owned orphans, stopped processes or zombies. A supported readiness restart request on the otherwise free g1-m12 did not alter it because no readiness agent is installed. There is no verified spare worker for this exact descriptor build.

The second native fleet attempt also ended at its 1,020-second infrastructure deadline after the source cut was captured. No current native test output was returned. All five standalone release fixture checks passed again for archive, BasisU, Demo, meshopt and Source. These prove the independent driver inputs, not a compiled Pages journey.

At 14:36 UTC the live emitter had emitted 156 Cargo artifact records from snapshot 2577242dab8f. The renderer test run completed with 15 passing cases and 143 assertions across the stage and material extension suites. The intended Pages checkout contained only CNAME, README.md, and .git. Existing reusable browser-engine and canvas asset directories were present, but the per-owner browser module outputs still dated from December 28.

At 14:49 UTC the active frozen descriptor emitter had produced 237 Cargo artifact records with no terminal result and no new component publication. The release page smoke now checks release kind and the variant’s declared 300 MB publish budget, reports startup and payload milestones, and counts completed requests at the local host, including worker fetches. Its exact old preview was accepted for receipt-only shell diagnostics and refused for release. No current Pages candidate has been built. See [performance audit](pages-performance-audit.md), [engine publication audit](engine-publication-audit.md), and [native editor audit](editor-native-release-audit.md).

The direct-actor host now ends the transfer presentation when the exact guest sends an authenticated terminal fault, reports the localized fault immediately, and closes the preview guard against delayed image sniffing. The pick and cancellation signal remain held until cleanup confirms its own terminal. Eleven targeted tests passed. The full browser gate now drops the neutral corrupt ZIP, demands its named archive error and an unchanged previous GLB, and drops a valid GLB into the same window afterward. Strict TypeScript and the independent archive inputs passed, including rejection by the third-party ZIP reader. The authentic terminal repair does not infer nonpublication from a missing terminal. See [import terminal custody](import-terminal-custody.md).

The complete light browser intake/drop suite passed 47/47 after the final authenticated-fault deduplication and preview changes. The live replay source and facade preflight again passed all seven checks. At 15:06 UTC the descriptor emitter had produced 381 Cargo artifacts, including output beyond the retained archive and manifest input packages, and remained active under serial memory fallback. The memory warden held two read-only infrastructure probes before their actual queries, so those probes were cancelled. The active compiler was left running and no Pages promotion occurred.

The cold-path audit identified overlapping foreground and background requests in one worker generation. The worker now coalesces each verified fill across install, demand and offline-cache callers, retaining per-caller cancellation and leaving the digest checks in place. Eight single-flight cases passed, including replaced aborted work and verification/Cache.put retry, plus one existing real staged-worker integration case. The Pages harness now records each served Wasm file interval against the same navigation clock as shell readiness. The real HTTP probe and strict TypeScript passed; timings for the intended build remain pending. See [cold-path audit](pages-cold-path-audit.md) and [offline single-flight](offline-single-flight.md).

At 15:37 UTC the active emitter had produced 437 Cargo artifact records and the restored Store backbone compiled under snapshot 2577242dab8f. The tool is still building its native dependencies. The emitted internal crates are intermediate evidence only; neither final component receipt has been reproduced by this run. The CLI’s `--compiler-placement=repository` selects a different local compiler backing, not a remote release build, so it does not offer a spare worker for this run.

The combined release, bootstrap, offline worker and browser support run passed 31 tests across five files after the shared-fill change. The descriptor emitter had produced 450 Cargo artifact records at 15:45 UTC. No new site candidate or promotion receipt exists.

The publication gate checks the 256-unit path limit conservatively in UTF-16 for the actual staging and Pages checkout locations. An independent Python projection of the old preview inventory measured a 245-unit maximum at the ticket staging location and 156 at the Pages checkout. The strict TypeScript and read-only preview publication checks passed again. This is path evidence for the prior inventory only until the new candidate is produced.

At 16:05 UTC the same source-frozen emitter process reached 500 Cargo artifact records. Its recent outputs included the Store engine bundle, stage and close packages and the UI declaration and tool-run packages. The process remains in the emitter build. The GitHub Pages checkout has no published build from this run.

The emitter prerequisite exited 1 before component publication. The compiler reported two E0425 errors in Store `engine/derived-replay/replay-probe`, lines 79 and 248 of snapshot `2577242dab8f`, both referencing the missing `semio_os_spr::ids::EDIT_MAXIMUM_BYTES` export. The exact diagnostic follows the restored archive and Store backbone compiles. The terminal phase report recorded 273 published compiler units and 214 restored fleet units, so a supported retry can try its normal cache admission. Two components and the Pages candidate are still pending.

The failing frozen cut used the older replication facade. The current workspace already reexports the same authoritative `semio_framework_replication_ids::EDIT_MAXIMUM_BYTES` through the intended replication IDs module, which the SPR facade uses. The earlier cut predates that reexport. A fresh canonical `dev browser-describe stdio-mesh stdio` retry started at 16:06 UTC in session 12671, with log 🗑️generated/release-browser-descriptors-dec29-current-spr-ids.log. It uses the same registered compiler route. An independent runtime-assets refresh started just ahead of it under session 62910. Neither has a terminal result yet.

The independent `browser-assets release` invocation completed successfully at 16:08 UTC, including the compiler font asset capture. The retry entered source admission after a 121-second memory wait and captured `57a34f7fb826` at 16:13 UTC (208,538 files). Seven files matched the workspace bytes, including the reexport and its exact caller, both glTF editor test files, the host's authenticated-fault handling, and both offline fill sources. A shared scheduler receipt was reported and the new local lane reserved 2.1 GiB of growth. Module publication remains in progress.

The retry passed the previous failure at 16:58 UTC. The Cargo log contains a compiled artifact for `semio_os_store_engine_derived` from the new cut. At that sample 513 Cargo artifact records had been emitted, and later dependencies including `wasmparser` were running. This verifies the reexport correction through the actual failing caller. The descriptor emitter and both component publications have yet to finish.

At 17:11 UTC the build had emitted 539 Cargo artifact records and the framework kernel requested another 789 MiB of compiler grant. The 17:14 local host inventory showed no owned orphan, stopped process or zombie to reclaim. Fleet telemetry newly listed g1-m01 as physically free. Its scoped editor test and Rust-tools setup were both refused because the checkout setup record was stale. The authenticated readiness-only restart succeeded, and the next worker query still showed stale readiness while the replica caught up. No native test was executed and no remote source or active build was modified.

The framework kernel's growth wait expired after 15 minutes. Its solo admission then passed the normal host checks after 94 seconds, and `semio_framework_kernel` emitted an artifact by 17:28 UTC. `wit_bindgen_rust` followed for 541 artifact records total. The active build remained under the repository governor throughout. g1-m01 still reported the same stale setup record after its readiness-only restart, so no rerun was dispatched there.

At 18:30 UTC the retry emitted the `semio_plugin_describe` library and `semio-plugin-describe` native executable under snapshot `57a34f7fb826`, with 620 Cargo artifact records total. The repository was reading the Cargo provenance records immediately afterward. The native prerequisite has built; the final mesh and stdio browser artifacts have not yet been verified or staged.

At 18:37 UTC the canonical run moved past native emitter provenance and acquired the browser component compiler lane with one local job and no idle fleet slot. The native prerequisite's phase report recorded 360 local cache restores and 41 fleet cache restores. Both browser component receipts and the packed Pages candidate remain pending.

The component pass exited during authored-source admission, at unit 682 of 833, before component compilation. It reported 4,007 active lines against the editor crate's 4,000 limit. The lightweight check using the production Rust closure reader and counter reproduced 4,007 on `57a34f7fb826`. The duplicate command-ID list was replaced by a compile-time derivation from the existing retained tool list with the seven same IDs inserted in their existing positions. The live closure measured 3,977 active lines and 260,047 authored bytes. A new component retry in session 61356 is queued, with log 🗑️generated/release-browser-descriptors-dec29-editor-boundary.log. A separate verified browser-engine refresh is queued under session 22175. The native emitter had completed on the preceding run.

The exact frozen list comparison reproduced all 53 command IDs in their original order, and the editor's exact library closure and syntax checks passed after the reduction. Against the successful emitter receipt, a live source check found nine changed framework and Store inputs independent of the glTF editor change. Its own exact frozen cut passed that same freshness check. The new descriptor command will make the normal emitter-freshness decision on its new cut. The browser-engine refresh never received a grant and was cancelled to remove the earlier queued request ahead of canonical component work. The previous owned tool outputs remain present. A fresh authenticated 18:48 local host inventory found no owned abandoned process to reclaim.

The advisory WASI source scan covered all 45 non-test glTF library entrypoints under the active 2.0 any-subset tree using the repository closure reader and source counter. No sampled closure exceeded 4,000 active lines or 262,144 authored bytes. The editor was the largest at 3,977 lines and 260,047 bytes; the snapshot-model crate followed at 3,803 lines and 236,175 bytes. The complete compiler graph still performs its own effective per-unit cfg and ownership checks. The retry has not yet been admitted to capture its new source cut.

At 19:10 UTC the latest descriptor attempt was still waiting for its initial 768 MiB grant after about 30 minutes. No new source cut had been captured. Local authenticated inventory had reported zero orphans, zombies or stopped processes. The fleet's only physically free host in the 18:51 sample was g1-m12, which still lacked an active build readiness agent, and g1-m01 had not recovered its stale checkout. The latest full renderer intake pass is 47/47 and the distribution pass is 31/31. There is still no fresh packed Pages artifact or verified promotion receipt.

## 30 December continuation

The previous component retry was absent from managed sessions and the live process table after the session change. Its log ended during initial memory admission and both browser component receipts remained old. The intended checkout still contained only `.git`, `CNAME`, and `README.md`. A new canonical root invocation in session 98389 is waiting for its initial memory grant. The authenticated local host check found zero owned orphans, stopped processes, or zombies. The newly available g1-m17 accepted the editor unit suite in session 57520, captured `5246b730377e` and began Cargo work. The captive cut predates the new meshopt correction.

The viewport image store now removes a texture lease's queued decode listeners at release. The focused run passed 3/3 with a single Vitest thread after one fork-worker process exited unexpectedly. The related camera stage and material extension suites passed 15/15 with 143 assertions. The meshopt decoder now checks the current document's aggregate decoded-size budget before consulting the shared decode cache. The independent meshoptimizer fixture and Rust syntax checks passed. The new Rust regression awaits native execution.

The Pages publication check now requires that the offline manifest cover the same application files as the promotion receipt, and that the entry and both HTML pages be marked for offline startup. Strict TypeScript passed. A prior preview passed in diagnostic mode. A temporary copy with a Wasm row omitted from the offline manifest and a matching new promotion digest failed the inventory check as intended. No current release or verified promotion receipt was produced.

[Viewport image lease](viewport-image-lease.md) · [Meshopt cache budget](meshopt-cache-budget.md) · [Fleet release recheck](fleet-release-recheck.md)

The g1-m17 native build exited 1 before running editor tests. Its captured caller referenced `ClipboardSource`, `ClipboardSourceOrigin`, and `ClipboardWriteFromOperation`, which the compiled kernel did not provide. Afterward, authenticated readback verified that the worker's live completion caller still contained that operation variant (SHA-256 `43191cf8…6747`), while our live caller and the previous local snapshot matched each other (SHA-256 `1d1923a4…06bd`) and used `ClipboardWrite` alone. Our live kernel and prior local snapshot also matched. No shared clipboard contract was changed. All five standalone release fixture checks passed again. See [clipboard source-cut comparison](clipboard-source-cut.md).

Authenticated peers g1-m18, g1-m21 and g1-m22 had the same observed completion and kernel bytes as the local workspace. The scheduler refused g1-m21 for memory headroom and g1-m18/g1-m22 because they are drained at the hub. The generic fleet snapshot pin only accepts a snapshot already retained on the worker, so it cannot carry this workspace cut. Session 98389 was polled live and continues to wait for the local memory grant. No current native suite passed and the Pages checkout was verified to contain no staged release. See [fleet snapshot and kernel audit](fleet-snapshot-and-kernel-peer-audit.md).

## German Pages recovery gate

The full smoke’s German deep-link context now opens the shared native recovery corpus using the German button. It submits the malformed JSON input and checks the named localized fault. It checks that saving still yields the prior node and that opening and saving the next valid file succeeds. Both exported GLBs are validated with Khronos and read independently using glTF Transform. The new `--check-corrupt-input` verifies the two valid fixtures and the invalid JSON input and passed alongside strict TypeScript. The browser route itself awaits a release candidate.

The large-file cancellation scenario takes its baseline from the optional meshopt file that is mounted immediately before the cancelled drop. Previously it compared the post-cancellation download against the different required meshopt document used by the preceding scenario. The standalone Khronos, meshoptimizer, and glTF Transform fallback fixture check passed again.

The local editor closure preflight remains green at 3,977 active lines and 260,047 bytes. The local canonical descriptor session was confirmed live again. It remains at the initial memory grant and has no current component outputs.


## Viewport keyboard ownership and meshopt scene validation

The viewport now leaves authored editor bindings, already-consumed keys, and IME composition with their existing owners. Focused binding tests passed 3/3. The mounted viewport suite passed 22/22, including an unbound arrow moving a selected object, a bound arrow reaching a surrounding binding handler without a nudge or a camera dispatch, and an unbound arrow moving the camera with no selection. The mounted test uses a surrounding binding handler and does not instantiate the shell shortcut dispatcher. It also covers Escape and context-menu ownership. See [viewport keyboard arbitration](viewport-nudge-arbitration.md).

When the decompression budget is exceeded, meshopt validation now checks stored-core eligibility using the same view-range predicate as rendering. It checks the aggregate budget once for validation and retains required compression, missing or invalid fallback, and Draco errors. Rust syntax parsing passed for all three changed files. Khronos, meshoptimizer, and glTF Transform passed the fixture oracle including preserved positions for the optional oversized view and rejection of its required counterpart. The oracle does not run the Rust implementation. See [meshopt budget finding](meshopt-budget-finding.md).

Authenticated live SHA-256 readback from g1-m14 and g1-m17 matched all three changed Rust files and the budget fixture. A focused native model suite was submitted to g1-m17 in session 73022. Matching those live files alone does not freeze its subsequent Cargo cut. The local canonical release session 98389 remained queued for memory with no captured new cut. There is still no fresh Pages candidate or promotion receipt.

The signed native file-test route verifies an existing worker cut, whereas the separate carried Cargo route verifies files transferred in a manifest. The earlier descriptor cut is stale, lacks the new budget test fixture, and contains nonexcluded links that the carried route refuses. See [native source transport audit](fleet-native-source-transport.md).


The g1-m17 request was accepted and then refused before native execution. Its repo implementation refresh could not resolve the new stage-run `🧺️batch-input/🟦️.ts` import. The live stage runner and lock both import the same missing module. Fleet blocker `g1-m10-1073` was recorded. g1-m14 and g1-m06 had coherent sampled source bytes but were drained at the hub, so the editor suite did not start there. No worker state was changed. The local canonical descriptor attempt continued to wait for its own memory grant.

The missing stage-batch source later appeared locally and on four peers with matching bytes. The local authenticated inventory at 00:41 UTC showed zero orphan, stopped, or zombie processes and about 24.8 GB free. Scoped dry-run collector request `b88bee92e254` timed out awaiting a response. It was a preview request and no cleanup was executed. See [stage-batch preflight audit](stage-batch-preflight-audit.md).


Scene assembly and validation now share one document-bound decoded-byte total. Each mesh-body request shares its own total across accessors, including Draco reads. The existing public reader entry points still establish admission from their input document before consulting shared decoded results. Separate mesh-body requests still each calculate a total. A new Rust assertion checks one calculation across 100 reads, and the neutral scene test alternates admitted and oversized documents. The five edited Rust files passed syntax parsing. The advisory release closures passed at 2,482 lines for model and 3,858 for snapshot, with the editor at 3,977. The independent Khronos, meshoptimizer, and glTF Transform fixture oracle passed again. These checks do not substitute for native compilation or browser runtime verification. See [scene budget audit](meshopt-scene-budget-audit.md).

After the stage-batch source arrived on the worker, the native scene suite was submitted again to g1-m17 in session 59431. The Pages checkout still contained only `.git`, `CNAME`, and `README.md`. The local canonical descriptor process remained live and queued for its first memory grant.


The g1-m17 retry captured `f92fbeb5bb69`, selected the requested scene assembly Rust test, and reached Cargo. Authenticated readback of its live checkout around capture matched the neutral budget fixture but differed for the five Rust files changed during the operation-scoped budget work. That limits the retry's source coverage. The later readback is not a measurement of the held cut. No native test terminal was observed at 00:48 UTC. Both session 59431 and the local release descriptor session 98389 were still live. The local process had waited about 1,904 seconds for memory, and no new candidate or verification digest existed.

All six standalone Pages input fixture checks passed. Strict TypeScript passed with JavaScript imports enabled to infer the shared `.mjs` fixture helper. A diagnostic invocation that omitted JavaScript imports rejected the untyped module. Neither command executes the browser journey.


The g1-m17 retry ended at 00:49 UTC without running the native test. Rust compilation failed in `semio-plugin-operation` because the worker's completion caller expects `ClipboardSource`, `ClipboardSourceOrigin`, and `Effect::ClipboardWriteFromOperation`, which its compiled kernel lacks. The live comparison still found the local and worker completion files differed while their kernel bytes matched. This is the same worker-specific mismatch recorded earlier, so there is no evidence for replacing the coherent local caller or adding a contract stub. The g1-m11 comparison matched local clipboard caller and kernel bytes, although it still had older copies of the newest scene sources. The broader editor suite was submitted there separately in session 88589.

The g1-m11 hub drain refused the editor test before execution. No current native suite passed. At 00:50 UTC the local canonical descriptor attempt still waited for memory, about 2,042 seconds into that queue. No verified release has been staged in the Pages checkout.


## Self-contained glTF browser round trip

The release smoke now opens the real archive, saves its self-contained `.gltf`, temporarily opens a different GLB to prove replacement, then opens the exact downloaded JSON through the normal file chooser. It waits for the restored node and viewport mesh and verifies the subsequent GLB using Khronos and glTF Transform. Both paths check node and mesh counts, position and color attributes, absence of stale animation, and exact texture bytes. The corrupt-file tests then compare against the reopened model's binary output. Elapsed time for reopening the JSON is recorded separately.

Strict TypeScript passed (`20261230T005346265Z-69693-hwejzb`). The independent archive fixture check passed (`20261230T005232863Z-3867-nbg9m2`). The new round-trip browser sequence awaits a current Pages candidate. The products volume had about 2.17 GB free at 00:53 UTC, with about 25.9 GB free on the Pages checkout volume.


The archive fixture check now validates both the original external-reference document and an independently assembled self-contained form. Khronos validated the embedded document, and glTF Transform decoded the same node, mesh, vertex attributes, and texture bytes using the same semantic checks as the browser smoke. The updated archive check and strict TypeScript passed (`20261230T005709800Z-34348-v8mwnj`, `20261230T005709814Z-34350-11pb7y`). The independent embedded fixture is separate from the exact bytes that the editor will produce and reopen in the release smoke.

## Document-load cancellation focus

The shell document-load row now keeps its Cancel button focused while cancellation is pending. When the row settles or yields to a matching guest control, it can restore a connected, enabled previous control in the same shell while leaving user-moved or foreign-shell focus alone. The real load continuation still owns cancellation and settlement.

The mounted regression reproduced three pre-fix failures and passed 11/11 after correction. The isolated headless Chrome check passed with the real component and load owner and a substituted unrelated PDF worker URL. See [document-load focus audit](document-load-focus-audit.md). Full Pages verification remains pending.

Fresh authenticated m11 and m17 readbacks lacked the new glTF reader context and both regressions, so their current source cannot verify those changes. The local canonical descriptor request remained live and queued at its initial memory grant. No current candidate or verification digest was present. See [meshopt scene budget audit](meshopt-scene-budget-audit.md).

The main session independently reran the mounted focus suite (11/11). The adjacent WGPU settlement suite passed 5/5 after updating its ticket Vitest path to the repository's current renderer location. At 00:57 UTC, the Pages checkout still contained only `.git`, `CNAME`, and `README.md`. The fleet's only physically free machines in the latest sample had no execution readiness record.


## Viewport touch cancellation and packaging path

The actual viewport pointer-up handler now skips padded object picking on a cancelled touch. Ordinary release and cancellation cleanup retain their existing paths. The original mounted reproduction selected an object on pointercancel and emitted scene-mock errors. After correcting that mock setup and retrying following a warden cancellation, the two real mounted touch cases passed (`20261230T010413792Z-72923-3thbaj`). See [touch cancellation](touch-cancel-selection.md).

The split candidate script now computes the managed Vite output after the build by using the repository cache partition and Vite storage layout APIs for `os-dev:stdio-gltf:react`. It keeps the explicit path override. Its helper resolved the existing artifact directory and independent manifest readback confirmed the expected owner and 240 files (`20261230T010323716Z-25014-guv4qh`). Both shell scripts passed syntax checks. The existing artifact is historical and was used only to verify path selection. Normal browser packing retains its issued release Vite artifact reader and checks that the supplied source is that held artifact. The native `repo dev browser-site stdio-gltf release` also reports its Vite destination when successful and has its own generation collector, but no successful current run of that route was observed. The active standalone descriptor invocation remains live and waiting on local admission.


The full mounted viewport suite then passed 24/24 (`20261230T010443333Z-1644-hykbsi`).

## Meshopt geometry cache identity

The scene body cache key now reflects meshopt decoder options, selector presence, required-extension policy, the existing document-wide decode budget decision, and optional stored-core fallback ranges. This prevents a reused geometry body from surviving changes that decode the same payload differently or switch the rendered geometry to core fallback. The independent Khronos, meshoptimizer, and glTF Transform check passed again (`20261230T010630677Z-3805-tx9lte`). It distinguishes valid filters on identical compressed bytes and checks the core geometry of malformed optional declarations. Rust parsing passed for the two changed files, and advisory model WASI source size was 2,503 active lines and 134,927 bytes. Native compilation and execution of the new regression remain pending. See [meshopt render cache key](meshopt-render-key.md).

At 01:05 UTC the canonical descriptor session was independently polled live and still queued under local swap pressure. The products partition path check did not build or certify a release. The Pages checkout still contained only `.git`, `CNAME`, and `README.md`; no current candidate or verification digest was found.


## Packed core identity and Draco cache correctness

The release driver now passes its successful descriptor log into the candidate step. The verifier resolves the unique frozen source root and checks its recorded digest before checking both glTF component receipts, optimized Wasm cores, descriptors, and source rows. It then requires the release manifest's exact component core inventory and decoded metadata, streams each candidate gzip, and compares its actual decoded byte count and SHA-256 with the verified build. It accepts both gzip produced by the Vite artifact stage and digest-named gzip created in the pack stage, at most one per source core. The full browser smoke still runs afterward.

The neutral fixture passed seven packaging cases, including extra nested Wasm, duplicate encodings, wrong manifest content digest, and changed decoded bytes. A separate input checks the snapshot log resolver against a path with spaces and rejects a different digested snapshot. The fixtures use Bun's Node-compatible gzip writer and the independent Python streaming decoder. Final fixture run `20261230T011422012Z-32029-lkp6wa` and shell syntax checks passed. The current split process can use the same gate by setting `SEMIO_GLTF_DESCRIPTOR_LOG` to the canonical successful descriptor log before the candidate driver. It must not be used with a still-waiting or failed descriptor job.

A Draco scene cache key now includes the decoder-admitted attribute map, in addition to compressed bytes and accessor declarations. Khronos accepted both neutral mappings and the independent Draco decoder through glTF Transform decoded two distinct POSITION arrays from identical bytes. The main session reran the oracle, Rust syntax check, and 2,513-line WASI source advisory. Native compile and tests remain pending. See [Draco render key](draco-render-key.md).

Authenticated readback from g1-m11, g1-m17, and g1-m21 at 01:07 UTC matched five previously mismatched glTF inputs, including the snapshot reader and scene regression file, while the scene assembly implementation still differed. The apparent progress in replication remains insufficient for an exact local-cut native result. The eligible sampled peers were busy or lacked headroom, and physically free peers had no execution readiness record. The local canonical descriptor session was independently confirmed live, with no candidate or verified release produced. The Pages checkout remained unstaged.


## Current fleet and component-route evidence

Authenticated m17 and m21 readbacks at 01:15 UTC match the glTF IO reader, validation and body files. Both still differ on scene assembly and its test file. The m17 clipboard completion caller still differs from local, while the m21 caller and both sampled kernel files match. The lockfile and direct manifests confirm that both the glTF model-snapshot and model crates reach the divergent caller through unconditional production dependencies. A package, feature or test filter cannot remove that compile path. See [clipboard dependency audit](gltf-clipboard-dependency-audit.md). No expired or unmatched native result was counted.

The native site selection currently resolves its source closure through the ordinary component registry. The narrower glTF component packages are authored in the variant configuration. A supported end-to-end release path using them with the same held artifact guarantees remains unverified. In the historical Vite product, the two ordinary stdio components contain 59,597,968 compressed bytes and 241,052,201 optimized decoded core bytes. These figures describe that artifact, not the current release or its startup transfer. See [component route audit](component-route-audit.md).

The standalone release descriptor session 98389 was independently polled live again and remained at local memory admission. The checkout still contained only `.git`, `CNAME`, and `README.md`, with CNAME `gltf.semio-tech.com`.


The shared viewport now excludes provisional instances from projected fallback picking just as its ray path does. Context IDs and interaction aliases are applied before shared picking so an unknown preview cannot select itself or suppress a real drawn hit. Ordinary disabled behavior and instance indices are preserved. The pure and mounted reproductions failed before the change, then all 33 focused tests passed. See [provisional picking](provisional-pick-fix.md).

At 01:21 UTC the m17 and m21 scene implementations included the reader context and the tests included the reader isolation and first meshopt key regression, but neither sampled peer contained the later malformed-selector key or the Draco regression. Their live source is still insufficient for an exact release-native result. The canonical descriptor invocation was freshly polled live, about 3,909 seconds into local memory admission. It had produced no current candidate or verification digest.

The separate outside mouse release sequence is now reproduced in the mounted host harness using a mouse orbit followed by a touch press with a different pointer ID. In-host mouse release permits the subsequent touch marquee. An outside release leaves the earlier mouse pointer tracked, producing a false pinch. The real r3f controls adapter deliberately gives up mouse capture, which is why the host has its own retirement responsibility. See [viewport pointer retirement](viewport-pointer-retirement-audit.md).


The host now retires only its owned mouse-orbit pointer on outside release, cancellation, or blur. Normal in-host delivery is preserved; a post-dispatch identity check handles a stopped in-host release without losing a newer gesture that reused the ID. The shared Alt engagement-orbit lane is also covered. The mounted multi-touch suite passed 15/15 and the real Three.js adapter's two capture suites passed 11/11. These do not replace a real WebGL Pages run. See [viewport pointer retirement](viewport-pointer-retirement-audit.md).

At 01:30 UTC authenticated g1-m21 readback matched the complete sampled scene set including the three neutral fixtures and the clipboard caller. The exact focused native suite was submitted without changing admission policy. The scheduler refused it before execution for worker memory headroom. Local canonical session 98389 remained live under swap pressure, around 4,412 seconds into its starting memory wait. No current candidate, verification digest, or staged Pages build exists.

The bounded Open/Save review was refreshed against live sources. The package collection and snapshot projection are separate prerequisites for genuine cancellable import, and the renderer's native segmented download still lacks the exact typed exchange that pairs instance and operation identity. The current import/export route continues to use synchronous reducer turns. See [live file-work boundary](file-work-current-boundary.md) and [package receiver frontier](package-receiver-frontier.md).


At 01:43 UTC the candidate directory and smoke verification digest were absent. The Pages checkout still contained only `.git`, `CNAME`, and `README.md`. The release descriptor request (98389) had been queued roughly 5,220 seconds under managed memory admission. The native scene watcher (90138) still observed g1-m21 as busy or refusing requests.

The Pages candidate helper now requires its readable descriptor transcript before building and always checks both packed core sets against the exact frozen source and module receipts before smoke verification. Shell syntax and missing, directory and absent descriptor path checks passed. The lightweight release continuation (46627, started at 01:44 UTC) watches only the live canonical transcript for its official two-component release report followed by the terminal completion event. When these appear, it runs the managed Pages candidate helper with that same transcript. Published checkout promotion and verification remain pending. The gate accepted a recorded successful release transcript and rejected two recorded failed attempts and the currently queued transcript.

The retained package lookup now supports paid cancellation that preserves the index. Its Rust syntax and cross-library fixture checks passed. Production Open still needs the staged source owner handoff and native test execution. See [retained package lookup cancellation](package-lookup-retirement.md).


The current WASI source-cap advisory passed for the editor (3,977 active lines, 260,047 bytes), glTF model (2,513 active lines, 135,454 bytes) and snapshot (3,868 active lines, 239,838 bytes), including concurrent source changes visible to the scanner. This check is independent of native compilation.

The shared verification and release capacity blockers already exist. Confirmed `g1-m10-1057` with the exact g1-m21 dispatch refusal and `g1-m10-1019` with the live canonical admission evidence. The 01:48 UTC full host sample showed no worker with executable headroom. The two hosts reporting physically free had distinct operational constraints. g1-m01 has its readiness roles disabled by operator configuration. The authenticated g1-m12 state showed intentionally paused synchronization and free disk below the hard floor, alongside a stale readiness record. Neither host qualifies for an exact current verification run.


The final Source Apply cancellation focus change passed an independent coordinator rerun of 68 tests across three mounted and adjacent suites (run `20261230T015330762Z-87659-rsr96q`). It covers the fallback, paged, and mocked WASM input surfaces, explicit focus movement, and owner replacement. See [Source Apply focus](source-cancel-focus-audit.md). These tests use jsdom. Six smoke input checks passed separately for meshopt, Source, BasisU, demo, archive and malformed inputs (run `20261230T015152752Z-16683-1o94ew`). The real packed browser journey has no candidate yet.

At 01:52 UTC canonical session 98389 had been waiting about 5,739 seconds for its first memory grant. Native scene watcher 90138 and Pages continuation 46627 were still active. The intended checkout contained only `.git`, `CNAME`, and `README.md`. The current candidate and its smoke verification receipt were absent.


At 01:55 UTC the descriptor request remained in memory admission, with no candidate or verification digest. The Pages continuation now runs in session 57764 and supersedes the earlier candidate-only watcher 46627. It uses the same canonical descriptor invocation (98389). Once the candidate passes exact core and full browser verification, the continuation reads the smoke receipt digest, invokes official Pages promotion with a dry run, stages the build in the authorized sibling checkout, and runs the browser smoke against that checkout. No commit or push is part of this sequence. A mocked command-order check passed candidate failure, invalid digest, dry-run refusal, and successful dry-run/promotion/checkout-smoke paths. No real promotion has run.


The first native scene watcher finished at 01:55 UTC with exit 2 after its observation deadline. It saw g1-m21 briefly report an idle execution state without the required headroom, then refuse again. It did not submit another native action. The next readiness observation is live as session 1239 and retains the same authenticated source gate before dispatch.


The current turn fixed file-camera replacement control ownership and short or off-grid timeline endpoints. Independent reruns passed 33 stage/transport/pose/lane cases, including all three camera replacement regressions, and 6 mounted timeline cases for keyboard endpoints, accessible values and retained focus. Neither suite substitutes for a packed release browser. See [file-camera controls](file-camera-controls-replacement.md) and [timeline endpoint](timeline-endpoint-fix.md).

The glTF resource paths now share mixed-case data URI recognition. Four neutral case combinations matched Node's independent decoder. Rust syntax and the WASI size advisory passed. The existing browser verification will now open and render its meshopt case with mixed-case resource headers before testing its exports. Its input gate passed for the same compressed bytes. The local codec probe is still waiting for managed host recovery (85909), and full native typecheck and browser verification remain pending. See [mixed-case data URI resources](mixed-case-data-uris.md).

The test-mounted bounded root-policy comparison now stages the candidate name in paid scratch and accepts the current winner one byte at a time, in the order required by a single name cursor. The updated law also settles the scratch owner after ties. Syntax parsing passed and Python reproduced nine neutral selections and a 4,096-candidate common-prefix exercise. This proves the fixture data and syntax only. Native execution and the integrated root selector remain pending. The separate [paged JSON source alias](json-alias-path.md) provides another test-mounted prerequisite while the complete source projection is being built.

The four active local handles were polled. At 02:05 UTC the canonical descriptor request (98389) had been queued more than 6,500 seconds, the scene watcher (1239) saw g1-m21 refusing, and the staging continuation (57764) was still waiting for official descriptor completion. The candidate, verification digest, and staged Pages files were absent.


The test-mounted package root owner now selects through the original ZIP snapshot, pays for pending name bytes and tie comparison, and returns the original package after selection or cancellation. The archive owner holds the selector internally while the original slot is out. Rust syntax and independent SQLite/ZIP fixtures passed. The browser ZIP fixture now includes both a deeper competing document and a lexical tie, and its independent input gate passed. See [owned package root selection](owned-package-root-selection.md).

The new preview regressions cover detached animated geometry and point/line alpha. An independent coordinator rerun passed 23 tests and 4,420 assertions. Per-slot texture selection and transform matrices were separately compared with Three.js, and constant stroke emission has a focused fixture. Morph-weight animation creation and append now route through the existing keyframe controls. The Khronos validator and glTF Transform fixture checks passed. The current editor advisory remains under its source budget at 3,994 active lines and 260,208 bytes. Native/browser workflow verification is pending. See [detached animation](detached-rig-instance.md), [point and line alpha](stroke-alpha-fix.md), [mixed texture slots and stroke emission](mixed-texture-stroke-emission.md), and [morph animation authoring](morph-animation-authoring.md).

The prior scene suite was admitted by g1-m21 and began compiling at 02:18 UTC from the authenticated selected scene inputs. It stopped before glTF tests in `semio-plugin-decl-media` because its prepared download module file was missing. The file and tests now have one owner. Picked-file ingress was split along its existing module boundary to keep both packages within WASI limits. Both closures and all dependency records passed static checks. The new managed watcher (87645) will offer the package and scene tests after the matching sources and runtime admission are available. See [prepared download ownership](prepared-download-owner.md).

The local canonical descriptor session (98389) remains in initial memory admission. The first promotion watcher reached its observation deadline and exited before doing release work. Its replacement (72088) is active with the same descriptor transcript and checkout. The isolated data URI compiler was briefly admitted, but found a missing standard base64 table in the standalone harness. The fixture harness now supplies that dependency, and retry 68501 is queued under the same managed budget.

### December 30 at 02:49 UTC

The independent mounted Open cancellation suite passed four tests. The morph demo input passed the independent offline Pages check at 1,108 bytes. The browser morph authoring and export journey still requires the new packed candidate.

The third registered native attempt obtained an idle worker and confirmed its selected source bytes before dispatch. The fleet upload returned HTTP 507 with 27.77 GiB free against a 27.79 GiB hard reserve. The action never reached compilation. The repository cache cleanup preview was queued and the browser descriptor and guarded staging processes remained live. The Pages checkout still contained only its original files.

### December 30 at 02:56 UTC

The Import Document chooser now binds its transfer to the invoking editor, editor instance, handle and host. It checks ownership before the supersede gate and again when that gate resolves. The mounted regression and adjacent keep-open checks passed independently, nine tests across two files.

The test-only archive source now records its highest admitted epoch and rejects an earlier epoch on subsequent copy turns. Syntax checks passed after this change. The latest ZIP fixture still awaits native compilation.

The local bounded cache preview identified 122,880 bytes eligible for reclaim. The fleet hub cache confirmed its guard-sweep lock and declined the concurrent preview. A fresh matched-worker native attempt and a local native fallback are live. The browser descriptor command still waits for host memory, with guarded Pages staging waiting on its success. The release receipt is absent and the Pages checkout has its original three entries.

### December 30 at 03:09 UTC

Playback now steps to the adjacent frame in the requested direction when the current time falls between frames. The mounted timeline passed 15 tests, including timestamp tolerance and sub-frame clip bounds. The independent stage and transport run passed 20 tests and 188 assertions. A Three.js animation mixer confirmed the resulting poses.

The retained ZIP test connects the selected original archive member to the real editor JSON receiver. The editor law compares the stable wire and typed document, checks release proof on success and cancels while receiving. The latest scanner also checks original GLB chunk boundaries against a fixture of two valid and nine malformed cases. Syntax and the independent validators passed. The cross-crate native checks are pending. The archive work remains under the testing feature.

A read-only g1-m21 comparison matched all 03:02 selected sources, including the editor conformance test. The worker declined admission at that sample. The local browser and native commands continue to wait for capacity. No release candidate or verified receipt has appeared, and the Pages checkout has its original three entries.

### December 30 at 03:14 UTC

The selected archive GLB now reaches the editor's typed receiver through a same-source conformance route. Scanned JSON and BIN ranges are checked before copying. The native laws cover stored and deflated archives, a competing nested root, exact extent refusal, stale epoch refusal, valid decode and cancellation. The archive assembly remains under the testing feature. Independent ZIP, Khronos and glTF Transform validation passed, alongside Rust syntax checks.

The Pages smoke now imports the morph model through a ZIP containing its top-level GLB and a valid nested glTF. The offline fixture and both export oracles passed. The full packed browser run is pending. The checked WASI editor closure remains under the per-crate limit at 3,994 active lines and 260,208 bytes. The descriptor source preflight also passed for the Store, SPR archive and imported browser modules.

### December 30 at 03:20 UTC

The retained archive path can now move the declared BIN bytes into the editor's existing buffer and snapshot owners. The conformance law checks the original three-byte payload and allocation identity through the resulting GLB snapshot, and includes cancellation while BIN capacity is denied. A separate bounded lookup tests present, missing and replaced normalized sidecar keys against the existing ZIP index. The editor test path and model changes passed syntax checks. Python, fflate, glTF Transform and Khronos independently checked the fixtures. Native execution and the live archive integration remain pending.

### December 30 at 03:25 UTC

Cancelled viewport textures now have a Retry action. It queues the exact cancelled visual, preserves geometry, and ignores a newer visual that replaces the old one during a gesture barrier. The independent retry run passed four tests, including the mounted shared decoder and keyboard cases and the original barrier identity check. The adjacent material and extension run passed ten tests.

The browser descriptor, guarded staging, matching fleet watcher, and governed native model and editor runs were checked live. The latest exact fleet comparison still saw six stale archive sources and a worker admission refusal. No verified Pages candidate or receipt is available.

### December 30 at 03:33 UTC

The large Source editor now keeps the correctly clamped page after deleting the former last page and editing the remaining content. The independent Source suite passed 69 tests across three files.

The test-only archive path now resolves an encoded external buffer URI from the selected nested glTF document. It checks the original directory and typed buffer on each turn. Syntax and the independent ZIP and URI fixtures passed. Delivery of the external member body and native execution still remain.

The governed isolated Rust data-URI job completed successfully with the original codec modules and four mixed-case inputs. This is native evidence for that codec, with the wider model and editor native suites still queued.

### December 30 at 03:38 UTC

The retained archive test now carries an external buffer from the exact selected member to the resulting snapshot. It checks refusal before allocation for an insufficient budget, a single handoff, and allocation identity through the editor's existing buffer rows. The ZIP oracle verified the original 13-byte sidecar independently. Rust syntax and whitespace checks passed.

The full Pages smoke now includes percent-encoded nested buffer and image URIs, a relative parent segment and a query/fragment. The offline archive check passed with Khronos retrieving each exact member from the ZIP. No packed release browser run has started.

The glTF numeric inspector now leaves Arrow, Page, Home and End handling to the input method while composition is active. The independent mounted and number-control run passed 15 tests across two files. No real-browser IME run was available.

The live descriptor, release continuation, fleet observer and local native requests were confirmed active. The candidate and verified receipt were still absent, with host capacity holding the initial descriptor work and the selected fleet worker refusing admission.

### December 30 at 03:45 UTC

The retained archive test now resolves and streams a PNG sidecar from its original pages into a single data URI allocation and moves that allocation into the snapshot. It uses the same typed lookup as external buffers. Independent tools verified the encoded PNG, its exact ZIP path and pixels, and ten encoder cases. Ten touched Rust sources passed syntax checks. The production integration and native archive laws still await verification.

The generic resource-backed inspector image reader now retires its previous request and URL on window, semantic node or local document owner changes. Nine mounted tests passed in the independent rerun. The glTF inspector currently supplies its thumbnails through an inline or retained source, so this test does not verify its thumbnail route.

The descriptor, fleet observer and local native requests remained live. The fleet observation listed no runner, and the local descriptor was still waiting for memory. The Pages checkout had no candidate or verified receipt.

### December 30 at 04:00 UTC

The retained archive FileWork route reaches typed snapshot admission through the existing decoder and snapshot owners. Stored and deflated JSON and GLB fixtures and a nested PNG fixture passed an independent ZIP and payload check. Sixteen touched Rust sources passed parser checks. The integration remains test-gated, and native Rust execution has not started.

The generic resource-backed inspector image owner passed all ten mounted tests, including the two-page continuation for the same owner.

The g1-m21 source-matching observer was renewed after its first observation expired. It includes the retained FileWork tests. The canonical descriptor was still waiting for local memory, and the Pages checkout did not yet contain a verified build.

### December 30 at 04:12 UTC

The retained package test path now merges loose files and ZIP entries before electing a single root. The model's fflate oracle passed nine cases. The new FileWork law connects a loose buffer and an archived PNG to an elected ZIP document. Rust syntax checks passed for the coordinator, owner and editor test cut. The separate browser mixed-input fixture passed its offline input check and awaits the packed browser journey.

The advisory WASI closure remains below the per-crate limit with the test mounts disabled. Native execution and the canonical release still await admission. The renewed matched fleet observer declines mismatched source and the guarded Pages continuation keeps waiting for the canonical descriptor.

### December 30 at 04:20 UTC

The live shell intake exposes cooperative metadata preparation and encoding progress under the same cancellable owner. Independent Node Base64 verification, 3 intake-state tests, 13 mounted status/focus tests, and 48 document-load tests passed, including cancellation during encoding and a clean subsequent GLB drop. Nine archive picker and kept-open tests also passed.

The dormant snapshot Pack projection gained a resumable metadata traversal with independent fixture checks. Retained command intake now borrows authenticated argument storage through a small test-mounted editor adapter. Neither change has run natively.

The renewed native observer checks 108 local source paths and 16 file selectors. The guarded Pages continuation was renewed against the original canonical descriptor request for a longer observation window, preserving exact component checks, candidate and checkout smoke tests, and the same destination. It still awaits the descriptor, and no candidate receipt exists.

### December 30 at 04:22 UTC

Preparation progress now rechecks the same selected-file owner at the cooperative encoding boundary. A superseded GLB pick stops reporting and retires before completion or dispatch. The final mounted document-load run passed all 49 cases after a host pressure cancellation of the earlier forked invocation.

### December 30 at 04:32 UTC

The final renderer cut passed all 49 document-load tests and the nine Bun picture metadata tests. The standalone mounted intake and focus suites also passed. The mixed-archive Pages fixture passed its offline input check.

The retained sole-file package route now reuses the exact released typed document for self-references and unresolved external resources. Verified GLB BIN can advance independently of allocated JSON wire. Three independent validator and Base64 cases passed, and the Rust sources passed parser checks. The neutral nested metadata fixture also has a separately computed 171-byte Pack record body for the authored native comparison.

The renewed native observer recalculates its matching path inventory at admission. Its current inventory is 17 file selectors and 115 paths. No native admission has been observed. The canonical descriptor remains queued under the host memory warden, the authorized Pages destination still awaits a verified candidate, and the extended guarded continuation remains live.

### December 30 at 04:38 UTC

Open now frames the camera with a bounds-only scene traversal sharing the renderer's drawable checks. The independent glTF Transform check matched the existing three.js fixture. Rust parser checks passed and the modeled WASI closures were 3,994 active lines and 260,191 bytes for the editor and 2,551 lines and 137,435 bytes for the model. Native parity and timing remain pending.

The canonical descriptor process received its initial 768 MiB grant after 15,414 seconds and reached source admission. Its first attempt encountered a temporarily missing browser bundle module during a shared edit. The repository retry loop returned to admission, and a direct Bun import confirmed the current actor-loading module resolves. The guarded staging continuation remains live. There is no verified candidate or staged build yet.

### December 30 at 04:43 UTC

The framing traversal now also avoids building a parent map for a defined scene. The model remained within its advisory WASI closure at 2,557 active lines and 137,624 bytes. The neutral no-scene, duplicate/cyclic node and explicit-scene parity law is authored and parsed.

The completed-pick mode and dynamic metadata root owners have independent fixture checks. The native observer's current scope includes 20 test selectors and 126 source paths, with the path inventory recalculated at admission. Native execution and the canonical release retry remain pending.

### December 30 at 04:50 UTC

The staging chain now selects the successful retry's frozen cut and checks declared component sources against the current workspace before promotion. The stale-source, retry, and independent packed-core cases passed. The older real mesh receipt was rejected. The renewed continuation remains attached to the original canonical process and the authorized glTF checkout. The descriptor retry is still waiting for memory; no candidate has passed or been staged.

### December 30 at 05:03 UTC

The bounded required-buffer rule now lives in the model's testing surface and shares meshopt decision primitives with the shipped synchronous predicate. The 14-case independent oracle passed. The retained Pack index has a paged alias path for deep metadata and now quotes actual paged access depth, with the independent 257-root law passing. Rust execution remains pending for those test-mounted paths, and mode-specific mutation planners and atomic Open presentation publication remain open.

The current native observer recalculates its exact input list before admission. Its current scope is 22 file selectors and 135 source paths. g1-m21 still refuses admission, and the latest fleet query found only receive-only g1-m12 free. The local memory sample was 2,968 MiB available and −1,294 MiB effective headroom. There is no verified candidate and the Pages checkout still contains only its existing metadata, CNAME and README.

The original canonical descriptor process is session 98389. The guarded staging continuation is session 87457. Local model and editor native observations are sessions 81629 and 69416, and the exact-source fleet observer is session 55484. All remain active. The updated continuation checks the canonical retry's source and receipt, then requires packed candidate smoke, live-source freshness and promotion dry-run before changing the checkout.

## December 30 at 05:28 UTC

The canonical browser-descriptor build remains live in session 98389. Its latest retry still awaits the 768 MiB grant under swap pressure. Both local native test requests are still waiting for a runtime (81629 for the model, 69416 for editor wire). The fleet observer now selects any admitted source-matched Darwin runner. Its refreshed session 53429 monitors 34 selectors and 190 related source paths, including the owned/bounded Source writer, shared GLB validation, retained editor and Pack laws. The previous live observation found no eligible runner. A fresh scoped leaked-process dry run did not return a result before cancellation. No process or cache was reclaimed.

Guarded candidate and staging continuation session 87457 remains live. The latest inspection found no candidate directory or release digest. The Pages checkout still contains its tracked site setup files only. A complete browser smoke run and local staging follow the verified candidate automatically.

The light mounted Source suite passed 69 tests, its cancellation/focus companion passed 1, and mounted document load and drop passed 49. The offline archive smoke passed with the incomplete-image and complete mixed package pair. The JSON length and ownership cases passed their independent fixture checks and Rust syntax parsing. The new Add, Image and Pack work is test-mounted, and its exact native laws remain outstanding.

## December 30 at 05:51 UTC

Canonical descriptor session 98389, guarded Pages continuation 87457 and both local native requests were polled and are still live. The latest descriptor retry status is waiting for host memory. The fleet inventory reported no admitted runner. The refreshed selector watcher is 26130 with 36 test files and 203 matching source paths. Candidate inspection still finds no candidate or verified release digest. The local Pages checkout has only its original setup files.

Source preview and Apply now bound both owned conversion and pretty output. The independently checked fixtures cover deep metadata, wide ordered objects with duplicate names, and both camera shapes. The Pages smoke gains a real camera rename and export assertion. Asset version admission is shared by file import and Source Apply, with a paged retained-wire law and a packed-browser refusal case. The Source offline command, the fixture oracles and the 11-file Rust syntax check passed. Native and packed-browser execution remain outstanding. See [Source admission](source-admission-audit.md) and [asset version compatibility](asset-version-compatibility.md).

Test-mounted Add placement now uses an authenticated destination snapshot and the production binary election, and Image placement consumes the associated compatibility receipt. The Pack team's funded writer still needs a source-aware record-framed retained sink. Their independent fixture checks passed within the scopes recorded in [Add placement](retained-add-placement.md), [Image selection](retained-image-selection.md) and [selected Pack sink boundary](selected-paged-handoff-boundary.md).

## December 30 at 06:08 UTC

Large inline glTF download delivery now yields between bounded decode windows and exposes live byte progress and cancellation in the shell. The first mounted export and focus runs passed 14 and 15 cases respectively. The final reruns stopped at a missing shared React drawing cylinder import. The packed smoke now checks cancelling a large GLB download and verifying the successful retry. See [cancellable downloads](inline-base64-download.md) and [shared source review](source-bounded-review.md).

The new test-mounted Add stage funds private page copies and a typed buffer-view draft. The Image stage moves its selected bytes into a typed private mutation input without copying its allocation. Independent fixture checks and Rust syntax checks passed. Native execution and the production mutation handoffs remain pending. See [view copy](retained-add-stored-view-copy.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389 and guarded staging session 87457 are running. The descriptor retry is still queued under host memory and swap pressure. Both local native observations are queued, and exact-source fleet observer 26130 found no eligible runner. The five active MCP grants still have live parents and processes. The release guard has produced neither a candidate nor a verified digest. The Pages checkout still contains its existing setup files.

## December 30 at 06:18 UTC

The shared drawing source was restored. The live retry passed 17 export-effects cases and 15 mounted focus cases, including the final cancellation and owner-retirement races. See [cancellable downloads](inline-base64-download.md).

The viewport now draws glTF cameras with an omitted far plane using the infinite projection. The new regression failed before the fix, then passed with the full 15-case rig-stage suite. The five ambient-occlusion tests passed. A standalone Chromium WebGL render showed the same distant marker and background with occlusion enabled and disabled, while a finite camera clipped the marker. The packed smoke now checks camera and light creation, independent GLB inspection and history. The standalone GLB oracle and strict TypeScript check passed. See [camera depth and scene creation](camera-depth-preview.md).

The retained Add test stage now transfers the drafted view, physical page storage and both snapshots under one paid owner. The Image test stage binds replacement metadata to the transferred pick and verifies cancellation after a denied handoff. Their independent fixture oracles and Rust parsing checks passed. Native execution and the production mutation handoffs are outstanding. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389, guarded staging session 87457, native sessions 81629 and 69416, and source-matched fleet watcher 26130 were all polled live. The descriptor retry is still queued under host memory and swap pressure, and fleet admission reported no eligible runner. The release guard has produced neither a candidate nor a verified digest. The Pages checkout holds only its original setup files.

## December 30 at 06:27 UTC

The viewport now draws authored base-color and emission textures on glTF lines and points and applies the line alpha cutoff. The standalone Chromium WebGL check passed six cases. The adjacent material suite passed 15 cases. The packed smoke now opens and re-exports a textured line and point GLB, and its offline glTF Transform and Khronos input check passed. See [point and line texture previews](stroke-texture-preview.md).

The retained Add test stage now prepares the actual create-buffer-view payload with paid box capacity and controlled retirement. Retained Image can now cancel after vector ownership moves but before the separately paid output handoff. Their independent fixture oracles and Rust syntax checks passed. Native execution and the production mutation handoffs remain outstanding. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389, guarded staging session 87457, native sessions 81629 and 69416, and exact-source fleet watcher 26130 are live. Host memory and swap still gate the local builds, and the fleet watcher still reports no eligible runner. There is no verified candidate or digest and the Pages checkout still contains its original setup files.

## December 30 at 06:38 UTC

The material picker no longer stops at 30 short names. It uses bounded pages and original variant ordinals, including duplicate labels and long Unicode names. The three mounted renderer tests, the independent 65-variant GLB fixture, strict TypeScript and six-file Rust parsing checks passed. The new packed journey checks material pixels and unchanged model bytes after preview. Native UI and packed browser execution remain pending. See [material variant browsing](variant-page-preview.md).

The new exact-source fleet observer is session 19853. Its expanded test scope includes the viewer configuration, panel and view-command laws, bringing the current request to 39 selectors and 225 existing source paths. It reported no eligible runner before the earlier subset-only observer 26130 was retired. The release descriptor and guarded staging processes, along with both local native requests, were polled live. Local swap and memory pressure still gate execution. The Pages checkout holds only its existing setup files, and no candidate or verified release digest has been produced.

The retained Add tests now cover a one-shot claim of the settled boxed view mutation, its private physical pages and both snapshot owners. The Image tests now cover a paid private handoff that lends the original image metadata from the bound snapshot without copying it. Their independent checks and Rust syntax parsing passed. Native execution and the production mutation handoffs are still open. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

## December 30 at 06:45 UTC

Opening or reopening a glTF now starts a new playback session even when the file reuses animation and camera IDs. The two mounted regressions failed before the change and passed after it. Seventeen mounted timeline cases and 21 adjacent rig cases passed. The packed smoke now checks time, pause state and camera after a replacement Open. Independent GLB, strict TypeScript and four-file Rust syntax checks passed. See [animation and camera ownership](animation-open-ownership.md).

The retained Add tests now prepare an exact paired buffer/view plan while holding the private pages and both snapshots. The retained Image tests add a funded UTF-8 owner for the original name, including round trips for absent and empty names. Their independent oracles and Rust syntax checks passed. Native execution and actual mutation payload publication remain open. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Descriptor session 98389, staging session 87457, native sessions 81629 and 69416, and fleet observer 19853 were polled live. The fleet inventory now covers 40 selectors and 228 existing source paths and still shows no eligible runner. Local memory and swap continue to gate the descriptor and native work. No candidate or verified release digest exists. The Pages checkout still contains its setup files only.

## December 30 at 06:53 UTC

Each viewport now shares one parsed rig across animation, picking and material preview. Alternating two unchanged fixtures triggered 16 decodes in the former reader and two after the change. The mounted timeline and viewport-reading suite passed 18 cases. The adjacent rig and locale suite passed 55, including the corrected rest-pose fallback. The independent parse-count reference and renderer TypeScript syntax check passed. See [concurrent viewport decoding](concurrent-rig-preview.md).

The retained Add test path now encodes a funded base64 word from its original private pages at the live chunk boundary. The retained Image test path now transfers the funded image name and MIME into a typed private owner. Their independent fixture checks and Rust syntax checks passed. Native execution and the production mutation handoffs remain open. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389, guarded staging session 87457, native sessions 81629 and 69416 and fleet watcher 19853 were polled live. The fleet inventory now has 40 selectors and 230 existing source paths. It still reports no eligible runner. Local memory and swap continue to gate the descriptor and native work. No candidate or verified release digest exists. The Pages checkout holds only its setup files.

## December 30 at 06:59 UTC

Large viewport textures now yield between bounded Base64 decode pages. Releasing the last lease can discard partially decoded bytes while shared leases continue. The image and material suites passed 15 cases, the mounted retry suite passed 4, and Chromium drew the independently checked 223,086-byte fallback PNG. Strict TypeScript passed. The same GLB is now included in the packed import and export journey. See [large preview textures](large-preview-textures.md).

The retained Add tests now prepare one actual append-buffer payload from paid words over the held pages. The Image tests now stage the actual paired buffer-view and image-change payloads with the transferred name and MIME and the original metadata snapshot. Their independent fixture oracles and Rust syntax checks passed. Native execution and atomic publication remain open. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389, guarded staging session 87457, native sessions 81629 and 69416 and fleet watcher 19853 were all polled live. The fleet inventory now covers 40 selectors and 232 existing source paths and still reports no eligible runner. Host memory and swap pressure continue to delay the release and local native work. No candidate or verified release digest has been produced. The Pages checkout holds only its setup files.


## December 30 at 07:11 UTC

Authored glTF lines and points now render and pick in their animated morph pose, and framing includes their posed bounds. A 4,100-point test exercises the bounded moving-pick path. The adjacent rig and rendering suites passed 38 cases, including the two new morph checks, and the material fixture passed two Vitest cases. Chromium WebGL confirmed motion and restoration of both primitives. Authored stroke skinning and skin influences beyond four remain open. See [animated points and lines](morph-stroke-preview.md).

The retained Add tests now claim the paired append and buffer-view payloads together with the private backing owners. The Image tests stage the original metadata snapshot and paired image and view payloads. Independent fixture oracles and Rust parsing passed. Native execution and the production mutation handoffs remain open. See [view placement](retained-add-placement.md) and [image selection](retained-image-selection.md).

Canonical descriptor session 98389, guarded staging session 87457, native sessions 81629 and 69416 and fleet watcher 19853 are live. The fleet still shows no eligible runner. Local memory and swap continue to gate the descriptor and native work. No candidate or verified release digest exists. The Pages checkout holds only its setup files.


## December 30 at 07:22 UTC

The glTF renderer and native body now preserve every paired skin influence set. Triangles, lines and points render and pick from the full pose. The depth and distance materials use the same deformation. Forty Bun tests passed, including a third-set pose, expanded corners, picking during playback and shadow-material ownership. Chromium WebGL2 confirmed triangles, lines, points, and a directional shadow, with independent weighted positions. glTF Transform matched the native fixture and two Rust source files parsed. Full native execution and the packaged journey remain pending. See [multiple joint sets](skin-influences.md).

All five active descriptor, staging, local native and fleet handles were polled. The fleet inventory includes the new test file and fixture across 40 selectors and 234 source paths, with no eligible runner. Local memory and swap still gate the build. No verified release digest or build candidate exists, and the Pages checkout holds only its setup files.


## December 30 at 07:29 UTC

The native skin packer decodes one accessor at a time into checked vertex-order buffers and validates integer normalization. Rust compiled the isolated production packing functions, and their wire bytes matched the independent reference for float and normalized-byte weights. The full native test remains queued. Chromium WebGL2 verified a point-light shadow in the animated pose. The Pages smoke now includes a validated GLB driven by the third joint set and checks export preservation. See [native skin transport](skin-influence-transport.md) and [renderer and Pages checks](skin-influences.md).

The retained Image test path can now move a new-buffer replacement into a private, ordered three-event batch. The independent fixture check and Rust syntax pass. Existing-buffer replacement, old-view cleanup, revision validation, native execution and production publication remain open. See [image selection](retained-image-selection.md).

The canonical retry still resolves the static-site module and is waiting for host memory. The descriptor, staging, local native and fleet wait handles all remain live. There is no eligible fleet runner or verified candidate. The Pages checkout holds only its setup files.


## December 30 at 07:37 UTC

The viewport now uses WebGL2 texture arrays for skins that exceed one texture. Chromium matched pixels against the ordinary texture path and checked both shadow types. Device-limit notices leave the rest of the scene usable. GPU resources retire synchronously on context loss and the stage reconstructs the pose on restoration. Thirty-three Bun and 20 mounted Vitest cases passed. The store replay closure preflight also passed. See [skin limits and graphics recovery](skin-texture-limits.md).

The retained Image test path now scans old-view references in bounded steps and can claim the optional delete-view mutation after the image change. The ten-case independent fixture and four Rust syntax checks passed. Native execution, existing-buffer append events and the complete production handoff remain open. See [image selection](retained-image-selection.md).

All five live release and native handles were polled. Fleet audit found no verified alternate execution host. Capacity and swap still gate the local descriptor and native builds. No candidate or verified release digest exists, and the Pages checkout holds only its setup files.

Fleet observer 19853 reached its one-hour observation deadline and exited with code 2 without finding an eligible runner. A new four-hour observer, session 88143, now monitors the same current-source suite.

The production rig stage also passed a Chromium context-loss and restoration test using a layered texture and a paused animated joint at 0.5 seconds. The posed raster was identical after restoration and the source geometry and material returned on release. Both the draw and release reported zero WebGL errors. See [production stage recovery](skin-gpu-browser.md).


## December 30 at 07:48 UTC

Viewport textures now share decoded pixels while each canvas owns its GPU uploads. Context loss retires only that viewport's uploads and preserves its decoded picture. Image-based lighting and ambient occlusion now dispose their GPU targets during context loss, before Three restores the renderer. The production image store and mounted lighting and occlusion effects passed Chromium recovery checks with identical pixels and no WebGL errors. The adjacent image, device, and render suites passed. See [texture and render-target recovery](image-texture-recovery.md).

The retained Image test path now pays for bounded base64 chunks and stages a complete single-chunk append, view, image, and optional old-view deletion batch. The independent fixture oracles and Rust parsing passed. Native execution, multi-chunk append, revision validation, and production publication remain open. See [image selection](retained-image-selection.md).

The descriptor, guarded staging, both local native test handles and fleet observer 88143 were polled live. Host memory pressure still gates the build, and the fleet found no eligible runner. There is no verified release digest or staged Pages build.


## December 30 at 07:55 UTC

Decoded GLB previews preserve physical material maps, including clearcoat on TEXCOORD_4, and retain their loader-owned source while clone uploads retire during context loss. Fallback metallic lighting rebuilds on restoration. Chromium checked two simultaneous decoded-GLB viewports, physical shader compilation on the extra UV channel, source ownership, and byte-identical metal lighting after context recovery. The adjacent tests passed 27 cases. See [GLB textures and context recovery](glb-texture-recovery.md).

The retained Image test path now stages multiple append mutations at the shipped 16 MiB boundaries before the view, image, and optional delete-view mutations. The independent boundary oracle and Rust parsing passed. Revision validation, the live command handoff, and full native execution remain open. See [image selection](retained-image-selection.md).

The descriptor, guarded staging, both local native tests and fleet observer 88143 remain live. Host memory pressure continues to gate local workers and the fleet shows no eligible runner. No verified release exists in the Pages checkout.


## December 30 at 08:07 UTC

The live picture picker now checks the mounted document identity and canonical content revision before accepting the selected file. The compiled Rust leaf fixture passed eight cases, and the shell transport suite passed 15 tests. The packed Pages smoke now checks a stale selection and a successful retry through preview and export. Its independent export oracle passed and the packed browser run remains pending. See [picture picker revision](image-picker-revision.md).

The retained Image test path now also checks the captured snapshot owner, operation, revision and collection identities when claiming the exact staged batch. The independent identity fixture and Rust syntax checks passed. Native execution, the FileWork handoff, and atomic Store publication remain open. See [image selection](retained-image-selection.md).

The descriptor, guarded staging, both local native tests and fleet observer 88143 remain active. The host still reports insufficient memory and swap headroom, and the observer has found no eligible runner. No candidate or verified release digest exists. The Pages checkout contains its setup files.


## December 30 at 08:12 UTC

Animation playback now follows a uniquely matching clip when insertion or deletion changes its positional ID. A removed or ambiguous clip returns to the rest pose. The neutral fixture passed against the Three.js pose oracle and the mounted world rig verified the actual draw transform and controls. The focused suites passed 41 Bun and 21 mounted cases. See [animation clip reindexing](animation-clip-reindex.md).

The descriptor, guarded staging, both local native tests and fleet observer 88143 were polled live. Build capacity remains unavailable. The staging continuation has no candidate or verified release digest, and the Pages checkout contains only its setup files.


## December 30 at 08:16 UTC

The authored camera now follows its unique matching node through index changes and restores the free view if the selected camera disappears or cannot be identified. All five regressions reproduced before the change. The mounted suite passed 26 tests and the adjacent rig suite passed 41. The camera test compares the actual stage to a Three.js camera and hierarchy. See [camera viewport reindexing](camera-viewport-reindex.md).

The release and native sessions remain active. Fleet status recovered after a transient missing store report, but the only free worker has unverified readiness and deliberate replica sync pause. The local memory warden still prevents admission. No Pages build is staged.


## December 30 at 08:21 UTC

The installed camera view now publishes stable identities from the editor's existing node lineage, including same-content reorders of identical camera mounts. The lane cache distinguishes these histories. The mounted renderer passed 28 tests including the two new red-to-green cases. The compiled Rust leaf and independent Python oracle passed four states. The full native law and packed browser run remain pending. See [camera node identity](camera-node-identity.md).

The release descriptor, guarded staging, both local native tests and fleet observer were polled live. Local swap and memory pressure still prevent admission, and the fleet found no eligible runner. There is no candidate, verified digest or staged Pages build.


## December 30 at 08:30 UTC

Animation playback now follows the edited document's clip identities across insertions, moves, permutations and deletion. It distinguishes duplicate clips and keeps the selected playhead through a rename and move. The transport suite passed 16 tests, the mounted suite passed 28, and the compiled Rust leaf harness and independent oracle passed six animation edits and four camera states. The packed smoke now exercises deletion before and at the active clip. The complete native and packed browser runs remain pending. See [stable animation clips](animation-node-identity.md).

The shared B-rep preview decoder now reuses the topology owner's byte limit and passed boundary and admission checks. The adjacent run passed 22 transport and pose tests, and three stage suites are blocked by a separate drawing export mismatch. That repair is in progress.

The descriptor, guarded staging, both local native tests and fleet observer were polled live. Local swap and memory pressure still prevent admission, and the fleet found no eligible runner. There is no verified candidate or staged Pages build.


## December 30 at 08:34 UTC

The viewport now reuses exact unchanged animation and skin arrays across same-file edits, with a bounded viewport-local cache. The mounted suite passed 30 tests and the restored stage, pose and transport suite passed 44. A 65,536-key Bun benchmark completed 24 prepared scene edits in 11.64 to 18.51 ms with reuse and 69.82 to 100.08 ms with the direct reader. See [rig sample reuse](rig-sample-reuse.md).

The shared drawing import now resolves and the focused drawing suites passed 14 tests. Its contour comparison yields and checks cancellation within the scan. See [drawing repair](drawing-cylinder-repair.md).

The descriptor, guarded staging, both local native tests and fleet observer were polled live. Build capacity remains unavailable. There is no verified candidate or staged Pages build.


## December 30 at 08:40 UTC

Pose-only rig edits now keep the mounted skin geometry, skeleton and shader material. The mounted and adjacent suites passed 31 and 44 tests. A layered WebGL2 skin shifted by the expected 29 pixels when edited at the same paused time, retained its GPU objects, and passed context restoration and release without GL errors. See [retained rig resources](rig-stage-resources.md).

The new shared torus drawing import resolves. The focused drawing and rig-stage suite passed 37 tests, including exact equatorial cuts and the existing mesh fallback for oblique cuts.

The descriptor, guarded staging, both local native tests and fleet observer were polled live. Build capacity remains unavailable. There is no verified candidate or staged Pages build.


## December 30 at 08:44 UTC

Held skin and morph poses now reuse their bounds and matrices across camera-only draws. An independent Three.js ray confirmed that dragging a skinned mesh at the same pose still picks the visible triangle. The adjacent run passed 50 tests, the mounted run passed 31, and the Chromium layered-stage recovery harness passed again. See [held rig deformation](held-rig-deformation.md).

The release descriptor, guarded staging, both local native tests and fleet observer remain active. Local memory pressure and the lack of an eligible fleet runner still gate the release. There is no verified candidate or staged Pages build.


## December 30 at 08:47 UTC

The glTF stage now uploads a changed bone texture only when joint matrices change. Chromium observed zero real bone texture submissions during camera and mesh-transform redraws, one after a joint edit and zero on the next draw. Its layered skin still passed context restoration and release. The related Bun suite passed 51 tests and the mounted suite passed 31. See [bone texture updates](rig-bone-texture-updates.md).

The release descriptor, guarded staging, both local native tests and fleet observer remain live. Local memory pressure and the lack of an eligible fleet runner still gate the release. There is no verified candidate or staged Pages build.


## December 30 at 08:50 UTC

Camera-only redraws of a held rig now reuse the applied rigid node and authored light transforms. The fixture first recorded five unnecessary node updates and now records zero, while a host transform replacement and a scrub still update the scene. The focused suites passed 52 Bun and 31 mounted tests. The Chromium layered-stage check passed. See [held rig transforms](held-rig-transforms.md).

The release descriptor, guarded staging, both local native tests and fleet observer remain live. Local memory pressure and the lack of an eligible fleet runner still gate the release. There is no verified candidate or staged Pages build.


## December 30 at 08:58 UTC

The browser now shows counts and offers Cancel during dropped-folder discovery, before it reads or submits the model and sidecars. Superseded and unmounted scans retire, and sidecar relative paths are preserved. The drop listener, mounted progress and adjacent host tests passed 87 cases. The Chromium reader check passed with real browser File objects and controlled delayed callbacks. See [folder drop discovery](folder-drop-discovery.md).

The same-owner natural-file action audit found that React checks mounted owner but carries no pick generation through admission. Native sequence propagation still needs verification. See [source review](source-bounded-review.md).

The descriptor, guarded staging, both local native tests and fleet observer remain live. Local memory pressure and the lack of an eligible fleet runner still gate the release. There is no verified candidate or staged Pages build.

## December 30 at 09:09 UTC

Same-instance browser Open requests now supersede older choosers and in-flight reads. Both host dispatch paths use the admitted operation identity for cancellation. The 90 focused tests and the Chromium reader and picker check passed. See [superseding a glTF Open](superseding-gltf-open.md).

The local native suites, source-matched fleet admission and canonical descriptor run remain queued. The guarded staging job continues to watch the canonical run. No verified candidate or staged build exists.

The adjacent natural-source sender now validates that a completion received during cancellation belongs to its active transfer before reporting success. All 24 sender tests passed. See [natural-source cancellation receipts](natural-source-cancellation-receipts.md).

## December 30 at 09:19 UTC

The chooser now enforces the declared combined set byte limit before reading any document or sidecar. The boundary fixture accepts an exact-limit selection and rejects one byte over before a browser read or native dispatch. The 54 import, 22 folder listener and 16 mounted intake tests passed. See [superseding a glTF Open](superseding-gltf-open.md).

The native browser Base64 encoder and the portable fallback produced identical strings. Chromium measured 11.1–12.0 ms and 112.2–124.4 ms respectively for a 12 MiB data URL encoding, with the read and codec outside that measurement. The Chromium fixture verified the controlled replacement interaction. The packed Pages smoke now includes it and has passed a syntax check. See [browser glTF import encoding](browser-import-encoding.md).

The canonical descriptor process, guarded Pages continuation and both native test processes remain live. A separate [release capacity audit](release-capacity-audit.md) found no eligible alternate executor and no complete source-matched output. The Pages checkout therefore still contains no staged build.

The retained native import now checks its original job cancellation during data-URL or text decoding. Production source-count preflight passed at 3,918 editor, 2,626 viewer and 500 shared Base64 active WASI lines. The full native and packed guest runs remain queued.

## December 30 at 09:33 UTC

React now retires a partial glTF transfer before dispatching its successor. It reserves each fragmented file by run ID, uses the framework staging cancel for that run, and awaits the editor's separate file-set abort. Mounted local and browser actor tests reproduced the previously stranded stage and passed after the change. All 79 focused tests passed. See [retiring partial glTF imports](partial-import-retirement.md).

The canonical release, two native runs, guarded staging and fleet observer were confirmed live. Host memory still gates local compilation. No eligible source-matched fleet runner, verified candidate or staged Pages build is available.

## December 30 at 15:29 UTC

Chunk planning now yields between bounded scans and builds payload strings as they are sent. Current browser and shared-wire tests passed. A duplicate document-set limit export in the shared worktree prevented the import suite from loading. Consolidating the declarations restored the 57 intake tests, and the 22 folder and 26 port tests passed. See [browser import chunk planning](import-chunk-planning.md).

The former descriptor, staging and local native handles were absent from both the command session inventory and running processes. The previous fleet observer exited without an eligible worker. A fresh canonical descriptor, guarded staging continuation, focused native editor run and fleet observer were started. The descriptor and native editor run are waiting for memory capacity. The Pages checkout still contains no verified build.

## December 30 at 15:33 UTC

The local import bridge now waits for a member to settle before sending the rest of a glTF document set. A cancelled member retires the partial set and preserves its notice. The 59-case intake suite and the isolated Chromium replacement check passed. See [retiring partial glTF imports](partial-import-retirement.md).

Fleet worker g1-m18 source-matched the native input files, accepted the 44-file test request and reported snapshot `5a4f4ca864a7`. A terminal verdict is still pending. The separate release descriptor and guarded staging processes remain live, with local capacity gating the descriptor. The fleet route has no verified transfer and adoption path for the full release descriptor outputs. See [fleet descriptor audit](fleet-descriptor-executor-audit.md).

The route, component selection and prepared boot catalogue checks passed eight of nine cases. The full registry projection correctly withheld `stdio-mesh` because its committed descriptor declares app channel 28 while the framework requires 29. The separate source declaration and prepared browser catalog checks passed. The canonical descriptor build is the existing route that regenerates the verified pair from new release component bytes. See [route projection admission](route-projection-admission.md).

The running native suite has returned repeated lib-test compiler failures from its pinned source. The visible diagnostics identify type inference in the retained direct-member reader, missing trait scope on the retained byte list, ignored boolean results in test loops, and an image range-read test mismatch. The current source is being repaired while the runner continues reporting the rest of its pinned batch. These are native compile failures, separate from the stale descriptor currently withholding the Pages route.

## December 30 at 15:45 UTC

Selected nodes retain keyboard access to viewport orbit and pan. The mount tests, independent Three.js camera calculations and focused nudge checks passed. The packed smoke now also checks that navigation preserves the exported GLB bytes. See [selected-object keyboard navigation](viewport-selected-keyboard-navigation.md).

The current native source addresses the diagnostics surfaced by the pinned fleet run, including the framework job dependency in the crate that mounts the export oracle. The lock includes that direct dependency. The four edited Rust source files parsed. The full model diagnostics command and the focused WGPU test are in progress. The fleet run has also passed 75 framework JSON checks on its pinned source.

The canonical descriptor build and guarded staging script are still live. Local memory admission is holding the descriptor build. The Pages checkout has no verified candidate yet.

## December 30 at 15:49 UTC

The animation preview now disambiguates repeated clip names in the picker and in fault notices. The 17 mounted transport cases and 16 transport reducer cases passed. The wider mounted rig run also exposed three skin test failures under current shared source. Those have been isolated for follow-up. See [animation clip labels](animation-duplicate-label-audit.md).

The native WGPU command reached the compiler lane pool and is waiting for its lane. The lightweight source and API checks passed, alongside independent Node Buffer checks. The WGPU Rust target verdict is pending. See [WGPU native encoding cancellation](wgpu-native-encoding-cancellation.md).

## December 30 at 15:51 UTC

The four-file viewport regression check passed 23 cases against Three.js after restoring the surface and indexed-normal fixtures. The preflight confirmed the browser store replay routes. The two real Chromium pixel checks have started using the repository-managed Playwright browser. See [viewport surface regression checks](viewport-surface-regression-checks.md).

The canonical release is still waiting for local memory. The older fleet test cut also encountered the worker's hard disk floor at 6.8 GiB while admitting native tests, leaving several cases incomplete. See [release admission audit](release-admission-owner-audit.md).

## December 30 at 15:54 UTC

The WebGL viewport suite passed 287 tests across 63 files, including its two Chromium pixel checks. All 75 rig unit tests and 65 mounted viewport and rig tests passed. The skin repair now retains extended joint sets for GPU rendering and CPU picking. Image previews with conflicting records under one ID are withheld until they resolve. See [mounted skin checks](mounted-skin-regressions.md) and [scene image previews](webgl-scene-image-preview.md).

The packed smoke scenario now selects the second of two identically named animation tracks, verifies its distinct duration, then checks that opening another file retires the playback and file-camera state. The independent Khronos validator and glTF Transform check passed for both generated inputs in run `20261230T155421456Z-13329-u590c2`. Execution on the packed release still requires the canonical descriptor output.

The Pages target still contains its repository metadata, CNAME and README. The guarded staging job remains live. The fleet collection plans found no reclaimable leaked images or worktree cache on g1-m18. See [native worker reclaim audit](m18-owner-reclaim-audit.md).

## December 30 at 15:59 UTC

Chromium rendered the repaired extended-influence stage and recovered the identical raster after restoration. Camera movement triggered zero bone texture uploads, a pose edit uploaded once, and presenting the same edit again triggered zero uploads. See [mounted skin checks](mounted-skin-regressions.md).

A valid GLB fixture with an unknown chunk loaded in the independent glTF Transform check. The Khronos validator reported only the unknown chunk diagnostic. The original source retained its bytes, while re-encoding omitted the chunk. The editor's source-custody and save behavior is being evaluated separately. See [GLB opaque chunk preservation](glb-opaque-chunk-preservation.md).

## December 30 at 16:00 UTC

A skin with fewer joints than its assigned mesh requires now leaves that draw visible without skin deformation, preserves morphs and other valid draws, and reports the existing localized skin finding. The suite also verified recovery after restoring a valid skin. The current rig passed 75 unit and 69 mounted viewport and rig tests. The Chromium stage recovery test passed again. See [mounted skin checks](mounted-skin-regressions.md).

The four-file retained import verification passed 50 tests, covering handoff, media encoding and cancellation, terminal custody, and native source cancellation. Chromium confirmed that preview conflicts never show an unrelated picture and that both stale and retired object URLs are revoked.

## December 30 at 16:13 UTC

The WebGL viewport passed 288 tests with owner-bound image previews. A Chromium run confirmed that two documents can publish different pixels under the same image ID without sharing URLs or revocation. The packed smoke also has validated oversized JPEG and WebP assets and checks the panel image’s decoded size and exact source bytes. See [multi-document image previews](multidocument-image-preview-audit.md).

The shared GLB range scanner now counts opaque chunks without an extra scan. The independent oracle matched 14 fixture outcomes, and the Khronos validator accepted the four valid inputs. Persisting and presenting an export warning remains pending. See [opaque GLB chunk preservation](glb-opaque-chunk-preservation.md).

The older 44-file native run finished with pinned compile failures and nine snapshot-root test failures. An updated seven-file native run is waiting for a source-matched fleet worker. The local WGPU test acquired its compiler lane and populated the registry, then returned to memory admission. The canonical descriptor and guarded Pages staging continuation are still live. The Pages checkout has no verified candidate.

## December 30 at 16:15 UTC

The independent Chromium registry check decoded the 92,027-byte JPEG and 196,688-byte WebP at 256×256 from document-scoped blob URLs and recovered the exact encoded bytes. The two-document isolation and URL retirement checks passed in the same run `20261230T161420164Z-41279-yj7mjz`.

The snapshot-root test corrections address finite grant stock, allocation observation, and producer authority in the nine failing cases from the previous source cut. All three edited files parsed. Execution is pending on the source-matched native rerun. See [snapshot-root native failures](snapshot-root-native-failures.md).

## December 30 at 16:42 UTC

Opaque chunks now retain provenance through direct and archived GLB import, including reused archive preflight. The source remains editable, ordinary saves are guarded, and users can explicitly export a GLB or glTF copy with a localized warning. The neutral direct and archive fixtures passed against the Khronos validator and independent decoders. English and German mounted controls each dispatched the intended copy command. The packed proof is written and awaits the release build. See [opaque GLB chunk preservation](glb-opaque-chunk-preservation.md) and [opaque export warning](opaque-chunk-warning-surface.md).

The logical provenance field is covered by SQLite and neutral wire-format checks. The demo DSL golden now carries the required field. The demo and Metabolism Pack goldens still need regeneration with the current native codec, followed by byte equality and round-trip checks. Rust syntax checks passed for the touched code. The revised focused suite now waits for a source-matched fleet worker. See [snapshot-root test boundary](snapshot-root-test-boundary.md) for measured target size and a possible test-only split.

Local memory admission still holds the descriptor job. The fleet worker remains under its disk floor, with zero reclaimable bytes in the audited owned caches. The guarded staging job continues to wait, and the Pages checkout has no verified candidate. See [worker capacity and reclaim audit](m18-owner-reclaim-audit.md).

## December 30 at 16:45 UTC

The snapshot-root test split has an explicit Cargo integration target. The measured library test falls to 30 source files with no over-limit rows. Cargo metadata recognized the new target and both shells passed Rust syntax validation. The focused fleet observer includes the integration target and verifies 268 pinned paths before dispatch. Native execution remains pending. See [snapshot-root test boundary](snapshot-root-test-boundary.md).

The packed-core receipt verifier passed seven cases, including decoded core mismatches and unexpected core entries. The browser smoke input preflight and provenance wire test passed again. The Metabolism Pack test now emits numbered chunks from the canonical encoder when its golden drifts. The audit found no source-matched cached codec to regenerate either Pack golden. See [Pack golden regeneration audit](pack-golden-regeneration-audit.md).

## December 30 at 16:54 UTC

The pinned native log also contained a viewer test compile error for the expanded scene-cache signature. The corrected test receives camera and animation lineage and exercises separate cache entries. Rust syntax validation passed. The focused observer follows explicit editor integration targets and pins the animation fixtures. The animation commands now use a separate Cargo integration target with the independent glTF reader checks retained. Cargo metadata recognized it. The editor library-test closure still exceeds admission limits. See [editor animation test boundary](editor-animation-test-boundary.md).

IFC conversion now populates the shared glTF snapshot provenance field. Its GLB reader detects skipped unknown chunks, its byte writer requires explicit acknowledgement when exporting an affected copy, and glTF-to-IFC conversion reports the loss. Two focused files passed all five tests and 68 assertions, including independent Three.js parsing and four Khronos samples. See [opaque GLB chunk preservation](glb-opaque-chunk-preservation.md).

The warning now applies to both an opened file and content added to another model. The English and German mounted controls passed. Packed smoke now covers both explicit copy formats, checks position edits, adds the flagged source into an ordinary model, and checks warning retirement and restoration through undo and redo. The input preflight passed. The real packed browser proof still awaits the descriptor build. The current [local capacity audit](release-admission-memory-current.md) found the wait is host memory and active swap even after subtracting known managed grants. The guarded Pages staging process remains live.

## December 30 at 16:59 UTC

Explicit model copy now has a retained command registration and a host-only publication contract. The natural save stays guarded, while the pure encoder retains its existing call contract for the import and export laws. The active shipping preflight measured 18 files, 259,358 bytes and 3,942 lines. Rust syntax checks passed for the changed editor, command and integration sources. The command-plan tests also moved to an explicit Cargo target. Its metadata passed, but the library test closure remains above the source-admission limits. See [editor test boundaries](editor-animation-test-boundary.md).

The shell passed 32 export and ZIP delivery tests with 160 assertions, including owner replacement, exact source intervals, and cancellation between base64 pages. This verifies delivery after the effect arrives. The active glTF planner still prepares the full encoding before that effect. In-progress work is moving source-bound encoding onto the existing retained download path.

Native WGPU World3d currently discards the out-of-line image body the inspector needs. The transport requires bounded content reception and document-owned retirement before resolving inspector image references. See [WGPU scene image ownership](wgpu-scene-image-ownership-audit.md). Native source dispatch and the release descriptor build are still waiting for admission, and the Pages checkout contains no build.

## December 30 at 17:09 UTC

Compressed views now reject invalid declarations before decoding and invalidate a cached mesh when switching to a core fallback. The shared meshopt and Draco cache skips entries above its retention capacity. The independent fixture checks passed. Moving compilation of the unchanged meshopt codec into the existing glTF 2.0 base crate restored the snapshot shipping preflight to 3,667 active lines, below the 4,000 cap. See [compressed geometry](compressed-geometry-release-audit.md).

The production import rejects explicitly malformed file indices and counts while retaining staged bytes for the next valid file. Its neutral custody test awaits native execution. See [controlled import counts](controlled-import-counts.md). The source-bound export buffer overlay now has a separate integration target, with its independent neutral oracle passing. The live export path still uses the existing encoder. See [retained export](gltf-retained-export.md).

The focused fleet observer watches 21 test entry points and 292 source paths. Local descriptor and native test jobs still wait for capacity, and the guarded staging job remains live.

## December 30 at 17:13 UTC

Seven public meshopt and compressed-scene regressions now have the separate `meshopt-scene` integration target. The target resolves the four existing neutral fixtures and passed syntax validation. Its 15,054-byte test source is isolated from the oversized aggregate model library-test source. The private document-context test stays beside its implementation. The model-schema native import suite also moved to an explicit target and brought its library-test advisory to 3,916 active lines with no over-limit rows. Both targets still need native execution. See [model-schema import test boundary](model-schema-import-test-boundary.md).

The new focused observer reads explicit Cargo integration targets and pins 295 files for 23 entry points, including model-schema import, exporter overlay, meshopt, and editor plans. No ready fleet worker has dispatched the batch. The canonical descriptor process is still alive and waiting for memory; the release checkout remains unstaged.

The WGPU scanner can feed the retained scene cursor into the authenticated checkpoint in bounded turns. Its neutral carrier fixture and independent owner check passed, and the changed Rust files passed syntax parsing. The top-level scheduler, inspector publication and native execution remain pending. See [WGPU scene image ownership](wgpu-scene-image-ownership-audit.md).

## December 30 at 17:25 UTC

The thumbnail decoder accepts percent encoding, MIME parameters and mixed-case headers. Buffer-view thumbnails use the scene's validated image read, and large JPEG and WebP data can defer without another full decoded copy. Node and Sharp agreed on three neutral PNG fixtures. The packed inspector scenario is written and its input preflight passed. See [inspector thumbnail URIs](thumbnail-uri.md).

The snapshot native library-test advisory now passes at 30 files, 238,803 bytes and 3,937 active lines. The two new integration targets keep source and ownership laws grouped. The one scoped lock edge cleared the advisory. Managed lock verification and native compilation remain pending. See [snapshot native test boundary](snapshot-native-test-boundary.md).

Canonical JSON has authored prefixed-octet and short-read checks through the text cursor, and independent Base64.js verified the neutral strings. The paid placeholder resolver has parity tests. Live glTF export still waits on actual source-backed field ownership and its explicit close sequence. See [retained export](gltf-retained-export.md).

The new focused observer pins 323 paths across 26 test entry points. The previous observer briefly lost the fleet store mount, recovered, and still found no eligible worker. The release descriptor producer and guarded staging continuation are alive. The target Pages checkout remains unstaged.

Strict TypeScript also passed for the current Pages smoke after the skin fixture declared its owned ArrayBuffer types. The canonical text tests now exercise original glTF buffer octets through a paid lens, including denied and retried retirement. These tests are authored and syntax-checked, with native verdicts pending.

## December 30 at 17:39 UTC

GPU-instanced glTF previews now preserve authored node selection, placement bounds, ancestor animation and the original export extension. Khronos validation, the glTF Transform and Three.js oracle, 65 browser rig and interaction tests, and strict Pages smoke TypeScript passed. Native and packed-browser execution remain pending. See [GPU-instanced previews](gpu-instancing.md).

The local descriptor producer remains queued for memory and swap. The fleet reports no eligible native test runner. The guarded staging continuation is active and the Pages checkout still contains only its existing domain and README files alongside Git metadata.

The focused native observer was refreshed with all GPU instancing and split scene-law sources. Its 27 entry points and 330 unique pins resolve. The packed instancing case adds undo and redo checks and passed strict TypeScript again. The optional hidden-node rig records are covered by a native viewport law awaiting execution. The material and light audit found a packed end-to-end coverage gap. See [material and light integration audit](rust-material-light-integration-audit.md).

The real glTF material-and-light fixture now feeds the native scene law and packed viewport smoke. Khronos accepted it and glTF Transform confirmed its geometry, materials and light. The texture isolate renders green only when both the UV override and transform apply. The expanded Pages smoke type-checks. Native and packed execution remain pending. See [material and light fixture](material-light-fixture-report.md).

The latest native observer covers 28 entry points and 332 exact paths, including the viewport visibility law and material fixture. The previous queued observer had no dispatch and was replaced. Strict packed-smoke TypeScript passed in run `20261230T174524665Z-68075-lay061`. The current memory check found no zombie processes. The canonical descriptor producer and guarded Pages continuation remain active.


## December 30 at 18:00 UTC

Large instanced draws now index picking incrementally as slots are published, including during replacement. Three.js parity, the mounted fill test and strict TypeScript passed. The same check exposed a duplicate browser shell import and a mismatched request cancellation API. The repaired shell preserves per-requester cancellation, its reason and cleanup, and passed the inbound lifecycle suite. See [progressive picking and shell verification](gpu-instancing-progressive-pick.md).

The native viewport now carries authored matrices through its bridge and adds winding-aware pipelines for reflected instances. Three.js confirmed the placement, bounds, winding and tangent fixtures, and Rust syntax checks passed for 19 affected files. Native GPU creation and pixel behavior still require execution. See [native matrix placement](wgpu-matrix-placement.md).

Original glTF export bytes can now be lent through an explicitly retired retained projection and a canonical buffer-object wrapper. Six neutral cases matched Base64.js. Native compilation, document-level projection, output framing and publication remain pending. See [retained projection](projection-retirement.md).

The focused native observer was refreshed after confirming its previous process had not dispatched. It now covers 29 entry points and 339 exact source paths, including the original projection retirement and buffer-object laws. The host-port repair also passed 42 tests with 4,098 assertions after reconciling its fixtures with the current contracts. See [host-port verification](host-ports-test-reconciliation.md). The canonical build and guarded Pages continuation remain active. The native fleet still has no eligible runner. The Pages descriptor producer passed its memory wait at about 18:01 UTC, published browser support assets, and entered the native component descriptor step. The guarded staging continuation is waiting for its terminal report. The target Pages checkout remains unstaged.

At the next observation the descriptor job had captured immutable source cut `7741b59ae64e` and Cargo was compiling the release prerequisite. Six sampled production files matched the freeze at 18:05 UTC. The retained buffer-list selection check changed after that observation, so its current source differs from the frozen source. The build remains useful for compiler feedback, and promotion remains subject to current-source receipt verification. Cargo had emitted 105 new artifact targets and recorded no compiler error at that observation. The descriptor terminal report, packed smoke, promotion and installed smoke remained pending.

The active continuation now has an early source-receipt gate before Vite and candidate creation. The packed-core and promotion gates still recheck the same inputs later. This avoids spending a browser build on a descriptor that must be refreshed. The guard regression and Zsh syntax checks passed. See [release retry guard](release-retry-guard.md).

During the early-gate check, the same source-frozen build remained active and Cargo had emitted 214 new artifact targets without a compiler error at that observation. No terminal descriptor report or checkout staging had occurred. The native texture reader now ties the retained cursor, page checkpoint and original verified bank to one paid owner. This is a tested reference and syntax boundary pending native execution and receiver activation. The retained buffer-view work has ten independently validated neutral vectors. See [native image reader](wgpu-scene-image-ownership-audit.md) and [buffer-view remapping vectors](buffer-view-remapping-fixture-report.md).

At 18:19 UTC the frozen descriptor prerequisite had emitted 238 new Cargo artifact targets. Its Cargo process and guarded staging continuation were still live. Memory growth was delayed for some units, with no terminal compiler failure observed yet. The Pages checkout remained unstaged.

The release retry can now bind a fresh producer run and the promotion chain to a single, exclusive descriptor log. The guard regression passed. The Pages smoke also launched the pinned repository-managed Chromium even though the queued watcher had no browser-cache setting. The strict Pages smoke TypeScript check passed. At 18:25 UTC the original descriptor prerequisite continued compiling and had emitted 303 new Cargo artifact targets without a compiler error at that observation. See [release guard](release-retry-guard.md) and [browser runtime verification](pixel-browser-provision-audit.md).

At 18:27 UTC the original descriptor prerequisite still held the live Cargo process and had emitted 313 new artifact targets. No compiler error or descriptor terminal report was observed. The guarded staging continuation was live, the fleet reported no eligible native test runner, and the checkout still contained only its original files. The browser-runtime probe did not exercise the installed application.

At 18:30 UTC the live descriptor build had emitted 347 new Cargo artifact targets with no compiler error observed. The repository capacity report showed the browser descriptor as the active compiler owner, separate queued test requests, and no deadlock. There was no competing active test grant owned by this release task to reclaim. The independent current-source preflight returned all seven ready entries, including the browser channel facade import, in run `20261230T183036286Z-30117-78jtb0`. The stage watcher still awaited the canonical descriptor report.

Current browser regressions passed 82 rig, picking and request-activation tests (4,957 assertions) and 53 mounted tests in runs `20261230T183633809Z-78484-7eq4o7` and `20261230T183659951Z-6773-0z6uzb`. The current instancing and material inputs passed the independent Khronos, glTF Transform and Three.js fixture checks. The glTF static release now has its own Vite source witness and checks the same held startup bytes through packing. Seven focused Draw/glTF witness tests passed. A separate bounded Vite probe transformed the exact current contribution entry from its configured /@fs address in run `20261230T183841456Z-6386-24xvmb`. Actual held candidate packing and the managed witness typecheck remain pending. See [browser source witness](gltf-vite-witness-audit.md) and [alternate publisher comparison](browser-site-held-generation-comparison.md).

At 18:41 UTC the live release run had emitted 427 new Cargo targets, including the native descriptor executable artifact, and remained inside descriptor provenance work. No compiler error had been recorded. The Pages checkout remained unstaged. The browser-source witness ran under the bounded Vite and verifier suites; the managed TypeScript check was terminated by the 4 GiB host cap before returning a verdict. Full held glTF build, packing and installed-browser smoke remain pending.

At 18:47 UTC the old release reported descriptor-emitter prerequisite attempt `6eb2069a-8066-46cd-b562-0ecbefc663eb` complete with result `built`. The current model export entry differed from frozen cut `7741b59ae64e` and is a declared stdio-mesh receipt source. The obsolete producer then showed zero submitted component units and zero of two staged. It and its idle continuation were interrupted and both returned exit 130. The new bound producer and stager were started with an exclusive fresh descriptor log at 18:48 UTC. Its source cut and emitter reuse must be established by the new report; no old artifact was staged. The native watch was independently refreshed after confirming no dispatch, now selecting 29 entry points and 358 exact source paths including the retained export module and its independent fixture.

The new bound producer is waiting for managed command admission. Two older queued test requests owned by this task, the WGPU encoding check and the local editor test, were cancelled without a compile result so they do not precede the release. The source-pinned native observer remains active. The newly mounted retained document root and buffer-view projection passed syntax, source limits and independent neutral replay; native execution and the live export connection are still pending. See [retained export remapping](export-buffer-view-remapping.md).

At 18:52 UTC the fresh bound producer and stage controller were live, awaiting command admission. The published release emitter and its committed artifact manifest remained present after the obsolete producer exited. Freshness will be decided under the next source cut by the canonical emitter check. The local Pages checkout had no staged payload. The separate ticket-only framing replay passed 357 cases and is not a native transport result. See [output framing replay](output-framing-prototype.md).

At 18:54 UTC the fresh source producer acquired its interactive command grant and started component source admission. No scheduling override or alternate worker was needed. The bound stager had no candidate or verification digest and the Pages checkout contained its original three entries. A previous real descriptor log confirmed the terminal success sequence expected by the watcher. See [admission audit](release-admission-alternatives.md) and [emitter checkpoint](descriptor-provenance-checkpoint.md).

All 13 built-in fixture checks in the Pages smoke harness passed against current inputs in run `20261230T185621819Z-63497-oc0xtd`. The checks cover archive resources and malformed files, source and Demo assets, scene authoring, instancing, morphs, embedded textures, rigs, variants, strokes, meshopt and Basis Universal. The fixture checks use the independent oracles where defined. The candidate browser journey and installed checkout are separate gates and remained pending.

The descriptor producer captured fresh cut `a649582a3749` at 18:56 UTC. Seven changed retained-export sources, integration entries and tests were compared byte-for-byte to the live workspace and matched. Component build and the complete receipt check remain pending.

A full drift check against both previous component receipt path sets found zero differences between live and frozen `a649582a3749`: 15,350 stdio-mesh paths and 12,688 stdio paths in run `20261230T185823301Z-78362-kf0t71`. This established source stability for those paths, independent of the pending fresh build receipt.

The published emitter receipt did not pass the canonical freshness check for the new cut. The producer reported two changed emitter source files, first the shared app-surface layout/action resolution module, and is rebuilding the emitter. See [emitter rebuild diagnosis](fresh-emitter-rebuild-reason.md). No fallback to old bytes was used.

By 19:07 UTC the emitter rebuild had advanced from Cargo compilation to reading its provenance records. The autonomous controller remained live and no candidate had been created. The separately queued native check still had no eligible runner. Retained output transport and native image ownership drafts remain ticket-only while the release source hold is active.

The fresh emitter attempt `b21b3185-a03e-40ea-a2b7-7b27f6d0fd9f` completed with result `built`. The two-component release build began under `a649582a3749`, reporting both fleet cache reuse and local compilation. Four real publication tests passed pinned promotion, retained assets and foreign-edit refusal, static-local byte identity, and Draw contribution promotion in run `20261230T190901005Z-14074-ryj2en`. The full Pages smoke now includes an authored spotlight visual contrast check with same-camera and unlit controls. See [punctual light check](packed-punctual-light-assertion-audit.md). Native fleet observation continued to alternate between no eligible runner and an unavailable fleet-store mount.

The packed browser journey now verifies the same rendered document through desktop, touch phone and tablet layouts. The mounted breakpoint and focus tests passed 17 selected cases, and the neutral tablet edit round-tripped through an independent glTF library. Browser gesture, layout and edit assertions still require the release candidate. See [responsive workbench](pages-responsive-workbench.md). The [Pages origin audit](pages-origin-compatibility-audit.md) confirms the local host omits isolation headers and records the post-deployment checks that loopback cannot prove. At 19:27 UTC the bound release component driver remained live, with 678 units processed and 120 fleet cache hits.

The live custom domain is already served by GitHub Pages over verified HTTPS, including an HTTP redirect. Its existing deployment has no editor release manifest, offline worker or custom 404. The staging job will prepare only the local checkout, after its release checks. See [origin preflight](pages-origin-compatibility-audit.md#live-custom-domain-preflight).

A second exact drift check showed one source change since `a649582a3749`: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🦀️.rs` makes wheel zoom out the reciprocal of zoom in. Both component receipts and the emitter compilation receipt cite the old digest `67dc7b550222`; the live file is `c0fab0125a6e`. No component had staged. The superseded bound job returned exit 130 after an intentional interrupt at 19:31 UTC, with approximately 767 units processed and 120 fleet cache hits. Successful eligible units can publish separately before a component completes. Reuse will be determined by the fresh build. The replacement producer and guarded stager use an exclusive 19:31 log and capture the wheel change through canonical source admission. No checkout files were changed. See [component checkpoints](component-unit-checkpoint-token-drift.md).

The exact replacement command request `t3TUz0sLWFg6NNuUd3X-BA` was advanced through the supported scheduler priority control. It then acquired its normal 768 MB command grant. No peer work or capacity protections were changed.

Replacement cut `f10d18cf4d11` contains the wheel change. Capture refreshed a stale hub Cargo.lock inside the snapshot, which was the only mismatch on both previous component receipt path sets. Scoped dependency locking converged the store but left the live lockfile unchanged, so the live lock was reconciled atomically to the exact canonical resolver output. The semantic delta is one local Draw crate and one dependency edge. A subsequent audit found zero mismatches across 3,592 selected snapshot rows. Prior component receipts were no longer in the ordinary output root after the store changed; the guarded pipeline still awaits the new receipts. See [hub lock reconciliation](frozen-hub-lock-reconciliation.md) and [same-cut browser audit](same-cut-browser-release-audit.md).

The live 19:31 attempt selected cut `f10d18cf4d11` and reported that exactly one emitter source had changed: the shared wheel token. Its emitter rebuild remained live at 19:45 UTC with 542 Cargo compiler-artifact records and intermittent host memory admission waits. The guarded producer remained in session `33511`; its candidate directory was absent. The native source-pinned watch remained live separately.

On reconnect the 19:31 descriptor run was terminal. The fresh emitter had published successfully, then component admission timed out after 921 seconds with zero units started and exit 1. Its local pass estimate was 9,082 MiB and the host did not grant growth. The native watcher also ended, recording a g1-m21 mesh row without the expected `sha256` field before its deadline. The previously queued Chromium WebGL check exited successfully. The production spotlight stage and the independent Three.js glTF loader both illuminated 901 pixels and retained all 901 unlit control pixels. This check is independent of the still-unrun Pages application journey. The current managed release receipts differ from live in 485 stdio-mesh paths and 386 stdio paths, so the existing caches are not a current release candidate. The Pages checkout still contains its metadata, CNAME and README.

A fresh canonical producer was started at 04:50 UTC on January 1 after the previous run's terminal capacity failure. The seven descriptor preflight inputs passed, the command acquired admission and source capture was running. A separate current rig test exposed an actual skinned-instance placement error. The browser stage now retains the authored offset, and the expanded independent Three.js fixture passes at three animation times and validates posed bounds. The previous managed native receipts do not list this TypeScript stage path. The frontend source witness will verify the eventual Vite build. See [skinned instance regression](skinned-instance-placement-regression.md).

Fixed the mesh watcher to handle refused or incomplete mesh rows and to verify the bytes before admitting a native test. Python passed 13 cases and independent Ajv and Node replay passed the 12 shared vectors. The restarted native observer was live at 04:53 UTC and reported no eligible runner. See [native watcher verification](native-worker-mesh-review.md). The component capacity audit established a misleading failure message but did not prove the actual grant request was incorrect. See [capacity audit](CAPACITY-AUDIT.md) and [component admission investigation](component-admission-investigation.md).

The 04:50 attempt sealed cut `c16c6ded2650` and began the emitter check. A full comparison of the previous stdio-mesh (15,350 paths) and stdio (12,688 paths) receipt source sets found no live-to-frozen drift. The skinned rig stage also matches that cut. The current seven-input preflight passed. The 13 built-in Pages fixture checks, 14 picking/material tests and six startup/publication tests passed on January 1. See [preflight](RELEASE-PREREQUISITE-PREFLIGHT.md). Future staging invocations pin the same expected destination receipt through dry run and actual promotion. Its controller and installer regressions passed; the current producer remains live. See [destination receipt pin](release-retry-guard.md#destination-receipt-pin).

Added a Pages browser scenario that loses and restores the active textured preview's WebGL device while checking the accessible graphics alert and byte-exact download before, during and after recovery. The instrumented context cases and the strict Pages smoke type check passed. See [packed context recovery](pages-context-loss.md). At 05:02 UTC the 04:50 release job remained live with 384 emitter Cargo artifacts observed. The isolated skinned GPU raster comparison also remained live, waiting for host memory; the focused native observer still had no eligible worker.

### January 1 renderer regressions and release status

Selection focus and automatic fit now include authored edges in edge-only and mixed meshes. The neutral fixtures exercise transformed mixed meshes above the scan budget and compare with Three.js Box3. The focused run passed 11 tests and 90 assertions. See [fit fix](focus-edge-only-fix.md).

The shared NodeGraph tidy module was restored on the existing action-journal route. Nine focused Vitest tests passed. All 29 mounted World3d tests also passed when run on their own (run `20270101T051054424Z-99744-9a0m90`). The combined renderer run reaches a separate set of missing WebGPU action imports in the inbound-request suite. The workspace browser-entry import probe loaded 240 workspace sources with zero WebGPU or NodeGraph sources. It omits generated inputs and canonical Vite alias behavior, so the actual Pages bundle remains authoritative. See [tidy repair](flow-tidy-repair.md) and [WebGPU import audit](WGPU-ACTION-IMPORT-AUDIT.md).

At 05:10 UTC the 04:50 release process remained active on cut `c16c6ded2650` and had produced 513 Cargo compiler-artifact records. No release candidate had reached staging; the Pages checkout contained only `.git`, CNAME and README. The isolated skin GPU check still waited for host capacity. The native validator still reported no eligible runner.

The live release entry and React renderer passed the distribution's own workspace linker in run `20270101T051215809Z-68720-wx8jir`. It resolved 2,632 modules with zero missing files or exports, including the selected virtual renderer and authored worker entry points. This verifies the actual pre-Vite linkage step. The generated inputs and final transformed Vite output still need the end-to-end Pages build.

### January 1 packed animation and focus gates

The full Pages smoke now checks canvas pixels for a paused translation at its first and last keyframes and after returning to the first. It verifies the fixed camera and checks that playback did not edit authored node transforms. The neutral image comparison passed against Sharp-rendered input and the mounted transport/rig suites passed all 37 tests (run `20270101T051552598Z-51225-44lqlw`). See [animation preview](PACKED-ANIMATION-VISUAL-GAP.md).

The textured point-and-line smoke focuses the selected node with Shift+2 after panning, waits for the Three.js-checked bounds center and confirms an unchanged export. The fixture and glTF validator passed. The glTF preview uses the normal position lane for lines. The independent edge-only lane regression is the earlier neutral focus test. See [keyboard focus](packed-strokes-focus.md). Strict TypeScript passed for the assembled smoke with both additions (run `20270101T051621896Z-76037-mvwoy2`).

At 05:16 UTC the exact release process remained live and the descriptor emitter had produced 603 compiler-artifact records. The kernel compile was selected for solo admission after waiting for memory. The Pages checkout still had no candidate. The separate skin GPU run was live and still queued, and the full packed browser scenarios had not run.

### January 1 mixed geometry and texture previews

Projected picking and marquee selection now include authored edges alongside faces, even when a section plane clips the faces away. The mixed bounds and clipping fixture passed 14 cases and 35 assertions with a Three.js edge-visibility comparison. See [mixed geometry picking](mixed-edge-picking.md).

The GLB preview now clones and binds the physical-extension material texture roles through the common UV-channel path. A clearcoat texture on TEXCOORD_4 failed before the change against a Three.js GLTFLoader comparison and passed afterward. The existing GLB material suite passed 22 checks. See [physical texture UVs](glb-extension-uv-repair.md).

The external Basis Universal fixture now provides an independent glTF Transform roundtrip and Khronos Validator gate. Production file chooser and drop declarations still omit the external KTX2 companion; the native cut was left intact for the running release. See [external sidecar intake](basisu-sidecar-intake.md).

At 05:23 UTC the descriptor emitter had compiled its `semio-plugin-describe` binary on cut `c16c6ded2650` and was settling provenance. No candidate had reached the Pages checkout. GPU evidence and the full packed smoke were pending.

### January 1 external KTX2 intake and emitter handoff

The native glTF chooser and drop port now share the file extension declaration and accept external KTX2 companions. The packed smoke opens a separately selected glTF root, BIN and KTX2, checks the chooser filter and verifies the preview and byte-preserving export. The neutral fixture, strict smoke TypeScript and 31 drop port tests passed. The React distribution linker rechecked 2,632 modules with no missing imports or exports (`20270101T052846650Z-55511-xxgbxr`). See [KTX2 intake](basisu-sidecar-intake.md).

The exact old emitter attempt `4d56b710-ca49-4915-8503-6d6985882237` published its complete/built checkpoint at about 05:28 UTC. The handoff cancelled only the obsolete producer and confirmed its normal lease release and exit 130. The new normal release descriptor invocation began under supervisor session 83410 and log `release-browser-descriptors-jan01-0527.log`. At launch it was queued for its 768 MiB reservation. Its fresh snapshot and emitter freshness verdict were still pending. The controller checks the old attempt's exact terminal publication before cancellation; five neutral cases passed (`20270101T052739131Z-87692-lbrhpf`). It calls the existing canonical candidate and promotion chain, including source and destination receipt checks.

By 05:29:58 UTC the replacement had been admitted with a 768 MiB reservation and was active in the descriptor route. New cut capture and the emitter freshness check had not completed. The separate remote-only request for both KTX2 native test source files remained active. The Pages checkout still contained only its README, CNAME and Git metadata.

### January 1 new source cut and renderer checks

The replacement release captured `4e6ec5fd20a2` and the canonical checker reported its emitter prerequisite complete/fresh on attempt `b2434e10-eea3-475a-8436-c47ded7bb11a`. All five native KTX2 source and fixture inputs matched the live bytes (run `20270101T053342471Z-59047-uplzrg`). The component receipts and candidate remain pending. The separate remote-only native test call returned a transport timeout without a test verdict or a returned remote handle, and no matching local test process was found. The isolated browser GPU run still waits for capacity.

The mounted file intake now uses the browser size limit when only an aggregate document-set limit is declared. All 61 document-load tests passed, including byte comparison across the actual bounded reader. See [file limit regression](document-set-file-limit.md).

The progressive material preview now uses the declared fallback while the preferred image is still arriving. The independent sharp fixture and related suites passed 11 tests. The accelerated viewport picker also distinguishes topologies that share a position buffer, and the focused fixture matched an independent Three.js ray/triangle comparison. See [texture fallback](progressive-texture-fallback.md) and [picking cache](shared-positions-picking.md).

### January 1 native capacity and recovery keyboard

The active replacement release on cut `4e6ec5fd20a2` passed source admission for all 843 units. Its first component was selected for compilation and requested another 1,956 MiB. At 05:38 UTC the exact producer and controller remained live during the wait, with no compiler units running and no staged component. The separate skin GPU comparison was also queued. Fleet telemetry named four free hosts, but the readiness checks reported a degraded native stage for g1-m21 and unverified readiness loops for g1-m08, g1-m12, and g1-m22. The GPU waiter was behind current native growth in the latest scheduler view and held no grant. No duplicate producer or test was started.

The saved-picture overlay now passes the viewport's Alt+Arrow orbit and Alt+Shift+Arrow pan keys during recovery. The focused DOM-event fixture reproduced two refused camera gestures and passed all seven cases after the fix. See [recovery camera keys](recovery-camera-keys.md). The packed locator audit found no concrete stale selector in the new KTX2 or animation paths. The current sidecar, archive and malformed-file input fixtures passed again; the final installed UI remains unverified. See [locator audit](PACKED-SMOKE-LOCATOR-AUDIT.md).

### January 1 controller accounting follow-up

The active native build is still waiting for its initial component reservation. An independent OS sample identified a difference between the pinned controller baseline and its later measured footprint. The capacity port queues a fixed request, and the sample is insufficient to lower the reservation safely. The component timeout diagnostic now reports the actual minimum additional reservation and all 33 focused scheduler tests passed. The active release process retains the earlier admission code. See [capacity investigation](component-admission-investigation.md).

The packaged glTF path gates its scene on complete content and normally carries stable camera lineage. Conditional findings in non-gated content and index-only camera handling did not justify adding a mesh rescanning dependency or guessing camera identity. No runtime edits from those experiments remain. See [late mesh content audit](late-mesh-content-audit.md).

### January 1 one-slot release handoff

The previous canonical run planned a single Cargo pass for two components with zero extra jobs, four local slots and zero remote slots. After around eleven minutes waiting to add 1,956 MiB it had started zero compiler units and staged zero components. The same attempt had already published its fresh emitter prerequisite. The handoff checked the producer identity, exact published checkpoint and idle component state, then cancelled it through the normal SIGINT lease release path (old supervisor exit 130). The handoff will refuse a reported started unit, staged component, or new admitted growth. Its six idle-component fixtures and five emitter publication cases passed (`20270101T054708884Z-53211-ulouyz`).

The new canonical invocation started as session 91181 under `release-browser-descriptors-jan01-0546-serial.log`. It requests one local Cargo job and sets `SEMIO_OFFLOAD=finals`. The current release driver supports per-unit admission with these settings when the plan has one pass, no extra jobs or stage dependencies, zero remote slots and a verified parent allowance. The ordinary route still validates source selection, build/transpile product receipts and packed output before browser smoke and destination promotion. At 05:48 UTC the replacement remained in descriptor preparation before the fresh cut receipt. Selection and results of the unit-level route remain pending. See [release memory route audit](release-memory-route-audit.md).

### January 1 one-slot cut and texture retry

The replacement captured `3d90c618a7cd`. The two native KTX2 declaration files and three regression inputs match the working bytes (`20270101T055137052Z-21687-kwh4xd`). The canonical check found one changed emitter source, the shared SPR history module, and chose to rebuild it. At 05:53 UTC the emitter rebuild had obtained one compiler slot and logged 90 Cargo artifact records. The actual component pass and packed candidate are still pending. The separate skin GPU comparison remained queued.

A failed texture decode now exposes the localized Retry button. The mounted single-viewport retry and shared-cache cases passed along with existing renderer tests. The packed smoke now fails a known PNG decode exactly once and verifies keyboard retry, rendered pixels and unchanged model bytes. Its fault-injection check, fixture validation and smoke typecheck passed. See [texture decode retry](texture-decode-retry.md).

A fresh canonical React linkage probe resolved 2,632 modules and detected two new shared-source issues (`20270101T055226645Z-95873-v64k5f`). It reported a missing `EXPORT_PLAYBACK_FILE_ACTION_ID` export and a missing OBJ `texture-encoding.ts` module. Those source repairs are being traced independently while the emitter builds. The earlier linker pass is no longer the current result. The Pages checkout still contains only its README, CNAME and Git metadata.

By 05:54 UTC the same emitter invocation was still active and had produced 211 compiler-artifact records. The sibling Pages checkout had no uncommitted changes.

The missing OBJ texture-encoding module was restored using the pre-extraction PNG and JPEG checks. All seven existing OBJ resolver tests passed. A fresh canonical linkage run followed 2,633 modules and reported only the missing playback action export (run `20270101T055420785Z-63657-rfdjoi`). The OBJ import no longer appears in the release link report.

### January 1 history and playback source recovery

The 05:46 serial attempt stopped at the emitter with Rust E0432 on `RetainedAtomicHistoryPrepared` and `AtomicHistoryBatch` (exit 1). Its frozen history facade exported both names before the corresponding prepared module existed in that cut. The working tree now has the concrete prepared types and the mounted frame re-export. Both module files passed the syntax parser. Compilation of the corrected Rust source still needs the replacement. See [frozen emitter failure](SERIAL-EMITTER-HISTORY-FAILURE.md) and [live facade audit](history-prepared-facade-audit.md).

The manifest now defines the same `exportPlaybackFile` wire ID on the Rust and TypeScript sides for the existing native playback control and browser consumer. The focused neutral check passed ten assertions, and the fresh 2,633-module browser link no longer reports the missing playback export or OBJ texture module. It now reports a different missing shared worker module, `checkpoint-observation/🟦️.ts`, from two store imports (`20270101T055813668Z-15188-tt9hp1`). Its existing authority contract is being traced before any repair. See [playback contract](PLAYBACK-ACTION-CONTRACT.md).

The replacement canonical attempt started at 05:58 UTC with one local Cargo slot requested and finals-only offload. It is session 73996, descriptor log `release-browser-descriptors-jan01-0558-serial.log`. At 05:59 it remained live, waiting for the initial 768 MiB reservation. The separate skin GPU comparison's unadmitted 1,024 MiB request was ahead in the build's admission log. Its exact waiting process had no browser child and was cancelled to prioritize the actual release (run `20270101T045552421Z-90850-uxqd85`, exit 130). The GPU comparison has no raster verdict. The Pages checkout remains untouched.

Texture Retry now preserves keyboard focus when a different texture is still loading. Its focused mounted suite passed 14 cases; this is separate from pending packed verification. See [retry focus](texture-retry-focus.md).

The live replica still lacked the checkpoint-observation module at 06:02 UTC. Repository blocker `g1-m10-1124` was recorded and accepted at P1. The affected worker capability and action dispatcher need the real mounted checkpoint observation protocol. See [checkpoint link audit](checkpoint-observation-link-audit.md). At 06:02 UTC, exact session 73996 was still waiting for its initial memory reservation. No current frozen source receipt or staged build was produced by that session at this sample.

By 06:04 UTC the live store worker contained the checkpoint module, including the `semio.document.checkpoint-observe.v1` capability and mounted observation implementation. The immediate canonical rerun exited on a duplicate playback export on the manifest instead (`20270101T060423667Z-32459-u24402`), so full linkage verification is still pending. The native replacement remained queued as sampled at 06:04:35 UTC.

The live replica briefly contained both our playback manifest declaration and the matching peer declaration. The duplicate TypeScript definition was removed, leaving one matching declaration in each language. The canonical React linker then succeeded with 2,635 modules and zero problems (`20270101T060450986Z-65922-3xrjrs`). Resolved the checkpoint import blocker. This does not publish a candidate or supply browser evidence for the implementation.

At 06:05 UTC session 73996 passed the initial memory admission and published the browser-support shims and shard worker. It entered release component description and was still active on the managed Bun runtime, with no component provenance receipt or packed candidate yet observed. The Pages checkout was verified clean and still contained only its README, CNAME, and Git metadata. The amended neutral playback check still passed, requiring one declaration per language. The separate focused native fleet watcher remained alive with no eligible runner or test verdict.

### January 1 frozen release candidate inputs

The active descriptor run synchronized Cargo and captured source `6d20c4ea3c8283ac65d97d8141f7c1a91e358176a2e06c3a69acd0ff48b1b169` by 06:09 UTC after three observations (212,423 files, 1,985 MiB). The producer refreshed the Hub lock inside the snapshot copy. The old failed history snapshot was collected by the snapshot owner. The new emitter attempt is `ca60fe10-84bc-4a53-b16b-e8c01d1006d5`. The current-cut glTF editor advisory source closure stayed within both source budgets at 18 files, 259,460 bytes and 3,941 lines (live run `20270101T060701521Z-1065-tfrxpj`, frozen run `20270101T060952959Z-83355-87hpig`). This does not substitute for the authoritative compiler graph.

A byte comparison confirmed that the checkpoint observation worker and the manifest TypeScript module in the cut match the live files. The frozen manifest has exactly one playback action declaration (`20270101T061000913Z-91110-rq0lzl`). The products image had about 2.02 GiB physically free. No current storage failure was observed or cleanup run. See [process evidence](DESCRIPTOR-PROGRESS-0607.md) and [storage evidence](RELEASE-STORAGE-0608.md).

The frozen cut matches the live bytes for the five native KTX2 inputs, the three history files involved in the earlier E0432, and the Rust playback declaration. Both history types and re-exports exist in frozen source. See [exact frozen comparison](CURRENT-CUT-HISTORY-CHECK.md). The emitter's initial `proc_macro2` growth request timed out but the normal one-unit fallback compiled it, and by 06:12:57 the run had output 180 compiler artifacts. The request represented whole-grant cost and the log did not measure that crate's standalone memory use. See [admission diagnosis](PROC-MACRO-ADMISSION-0611.md).

The held large-deformation picking path previously selected triangles from the back regardless of material sidedness. The focused suite reproduced and fixed that mismatch against Three.js in both orientations, with mirrored transforms and mixed material groups. The fix is renderer TypeScript and predates the future live Vite stage, but postdates the native frozen cut. Packed browser verification is still pending. See [picking report](deformed-backface-picking-audit.md).

The frozen `semio-os-history` crate emitted a newly compiled artifact by 06:15 UTC. The emitter had 423 compiler-artifact records and zero compiler-error records at that sample (`20270101T061513000Z-13175-ayjhk6`). The earlier unresolved history imports are past compilation for this crate. The emitter and component publication gates are still running.

The material-aware picking change also covers large static meshes. Eight focused tests and 311 assertions passed against Three.js, including back faces, mixed groups, mirrored and translated transforms, near clipping, UV, normals and in-place draw-range changes (`20270101T061328126Z-4173-050gxk`). Exact first-hover indexing for very large surfaces remains a separate responsiveness gap. See [pick parity](deformed-backface-picking-audit.md) and [hover responsiveness](SURFACE-HOVER-RESPONSIVENESS.md).

A fresh canonical link identified a missing `TEXTURE_SIGNATURE_BYTES` export used for bounded glTF and OBJ texture reads. Restoring the shared length from the PNG signature kept PNG/JPEG detection and bounded reads aligned; the focused suite passed 9 tests. The canonical linker then resolved 2,637 modules with zero problems (`20270101T061502589Z-3652-yk7p3t`).

The existing ranged glTF validation suite also passed 18 tests and 72 assertions, including truncated and mismatched PNG inputs (`20270101T061511043Z-11465-zf8m4i`). At 06:16 UTC the live emitter had produced 446 compiler-artifact records. The candidate builder was still waiting for its descriptor report, and the GitHub Pages checkout remained clean.

The next picking regression proved that published vertex edits could move a triangle out of a cached hierarchy's leaf bounds. The large static picker now refits published position edits and rebuilds on index or topology changes. Nine focused Three.js differential tests passed, including index identity with the same version. Direct timing at 115,200 triangles measured 15–26 ms for the first pick and at most 0.051 ms median once prepared. See [pick edit revisions](surface-pick-edit-revision.md) and [hover responsiveness](SURFACE-HOVER-RESPONSIVENESS.md). At 06:20 the live frozen emitter had 533 compiler-artifact records and the release still awaited component publication.

Final edit revision verification covered packed and interleaved positions in all ten picking tests (353 assertions), and the current canonical React graph linked all 2,637 modules (`20270101T062135004Z-62462-p35s72`). The ticket-only worker proof built and restored the exact hierarchy from copied geometry, preserving Three.js group/UV/clipping behavior and rejecting stale or cancelled replies. Mounted hover and paint event gating remains in development. At 06:22 the live emitter was waiting to grow its existing grant by 284 MiB for a manifest compiler unit following 533 artifact records. See [exact long growth diagnosis](EMITTER-LONG-GROWTH-0619.md).

The focused native fleet watcher completed its observation window without an eligible worker or a native test verdict. A fresh fleet report at 06:23 showed no idle runner with verified headroom; the two hosts listed as free, g1-m08 and g1-m22, both had readiness loops without current records. The local release producer remained live. See run `20270101T062330884Z-4800-2nbqz3`.

The new neutral GLB fixtures and actual installed R3F ingress feasibility check are recorded in [hover responsiveness](SURFACE-HOVER-RESPONSIVENESS.md). Three Khronos-valid fixtures passed 21 assertions around the BVH size threshold. The separate R3F adapter test suppresses rear selection, missed-click clearing and late clicks with an injected pending condition. End-to-end discovery of pending surfaces and captured pointer handling remain unverified.

The live release moved beyond the manifest unit: its grant grew after 229 seconds, it compiled after the subsequent overhead-only request timed out, and the emitter advanced to 546 compiler records. At 06:28 the current kernel unit had a separate 863 MiB growth request with a 15-minute limit. The Pages checkout was still clean (`20270101T062848681Z-77570-pdl7oj`; admission detail `20270101T062854008Z-84579-b7x3ag`).

By 06:34 UTC the kernel unit acquired its initial growth after 283 seconds, compiled after the overhead-only growth request expired, and produced a current frozen kernel artifact. The emitter advanced to 548 compiler records, then requested memory for manifest actions. The separate packed viewport-picking command now type-checks and is ready to run against a published candidate. It exercises front/back camera hover and click and verifies the guest selection. See [hover verification](SURFACE-HOVER-RESPONSIVENESS.md).

The live sliced-surface index now retires superseded revisions and stops unfinished work when its last gesture cancels. The same change corrected a parallel ray at an exact box boundary. The direct suite passed 10 tests and 805 assertions. See [retirement evidence](sliced-surface-retirement.md).

At 06:39 the canonical link found four missing shared exports/imports. The document handover cover was restored as an extracted module using the exact frozen component and current imports (`20270101T064112004Z-41063-uhbd6a`), and the program interaction registry export appeared through the shared worktree. The rerun linked 2,639 modules and reported only the two missing solid-cut assembly proof exports (`20270101T064251359Z-67628-ff949x`). The repository blocker `g1-m10-1127` is accepted at P1. Same module prevents Bun from starting the affected mounted renderer suites. See [solid-cut audit](SOLID-CUT-PARTIAL-EXTRACTION.md).

The active descriptor emitter reached 561 compiler artifacts. Its manifest app-surface unit was still waiting for a 333 MiB growth request at 06:42. No terminal component receipt or staged candidate had been observed.

The shared solid-cut implementations restored canonical React linkage: 2,640 modules with zero problems. The previously blocked renderer suites passed in the 33-test batch, and blocker `g1-m10-1127` is resolved. Working-plane cold scans now use local ray arithmetic and marker placement uses the same affine conversion to preserve picks far from the origin. The exact test receipts and the direct performance probe are in [hover responsiveness](SURFACE-HOVER-RESPONSIVENESS.md). At 06:50 UTC the active emitter had produced 596 artifacts and awaited a 667 MiB growth request for the store-space unit.

The live source still linked all 2,640 canonical React modules after the marker affine fix (`20270101T065145730Z-74695-4garch`). Pages remained clean and had no publication receipt (`20270101T065145728Z-74696-sfvjzf`). At 06:51 the same release process was live at 596 artifacts; the fresh fleet check still showed zero verified idle runners with headroom (`20270101T065104945Z-17951-2gjoft`).

### 07:08 UTC browser release checkpoint

The release descriptor emitter completed with result `built` (attempt `ca60fe10-84bc-4a53-b16b-e8c01d1006d5`). The same invocation then admitted the source closure and started `release-00-lean-b0`, the first of two browser component batches. No component is staged yet. The Pages checkout has no publication receipt.

The latest live canonical React walk visited 2,643 modules and found two shared producer gaps (`20270101T070607553Z-54568-58psm5`): missing module `🛡️source-custody/🟦️.ts` and missing export `proveWholeAssemblyParts` from `🔪️solid-cut/🧩️placed/separation.ts`. Accepted repository blocker `g1-m10-1131` tracks both at P1. The source custody investigation has no verified owner or schedule. See [source custody audit](SOURCE-CUSTODY-IMPORT-AUDIT.md).

The new static picking adapter and separately emitted worker passed focused renderer verification. The worker executes and matches real Three intersections. The editor continues to use its existing mesh path while mounted browser capture verification is pending. See [hover verification](SURFACE-HOVER-RESPONSIVENESS.md).

At 07:13 the release was at 321 component units processed, 302 reused from fleet, and zero of two components staged. The peer implementation of `proveWholeAssemblyParts` then appeared. Canonical React linkage again walked 2,643 modules (`20270101T071350913Z-78464-qdqayc`) and now reports only the missing `source-custody` dependency. The component build continues on its frozen Rust source while the live frontend dependency is tracked under `g1-m10-1131`.

The candidate script now runs the focused packed viewport-picking journey after the component verification and before the full smoke writes the promotion-authorizing receipt. Both must pass for the automated Pages path to continue. Shell syntax and step ordering passed (`20270101T071624634Z-1524-50f000`). A packed candidate is still pending.

### 07:30 UTC frontend and native checkpoint

Canonical glTF React linkage now resolves 2,644 modules with zero diagnostics (`20270101T072916169Z-19232-psp8q7`). The remaining full-file texture encoding export was added, with PNG chunk framing and a focused OBJ resolver proof. JPEG fixture and structural checks are being strengthened separately before staging. The direct store/replay closure preflight passed all seven current entries (`20270101T072950511Z-55336-oaxgap`).

The actual mounted renderer passed 31 cases without shims. The repaired exact-worker runtime schema and restored neutral fixtures passed all 36 exact-worker tests / 183 assertions (`20270101T072750170Z-11358-si9gg7`). Scoped strict TypeScript for exact worker and source custody passed (`20270101T072908504Z-9655-rifjml`).

The native release advanced through the kernel after using the serial fallback and then reported 478 units processed and 391 reused from fleet. The manifest app-surface unit received 189 MiB of grant growth. No terminal browser component receipt or Pages candidate has appeared. The real pointer-capture probe advanced into the host memory queue, with scoped actual viewport typechecking queued separately.

### 07:37 UTC release and browser checkpoint

The first native component batch ended after 580 units with exit 101 and no linked hub component. The generation's `cargo-release-00-lean-b0.log` records that the host broker refused `semio_framework_manifest_arg_schema` after 120 seconds while Cargo held unit locks. The unit never ran. This was a temporary capacity refusal, and the second component batch continues in the same live driver. See [native diagnostics](B0-RELEASE-FAILURE.md).

Canonical frontend linkage resolved all 2,649 modules after the ordinary mesh callback integration and named worker entry (`20270101T073417428Z-1822-s05fl5`). Texture framing is repaired and passes OBJ plus embedded GLB checks. See [texture repair](TEXTURE-FILE-ENCODING-REPAIR.md).

Before authorizing promotion, the packed browser journey now requires the large static glTF fixture to launch the specific surface worker and the small static and held-morph fixtures to preserve their separate paths. The actual Vite-bundled worker name and eight oracle rays passed (`20270101T073346732Z-65759-4a78yp` and `20270101T073417428Z-1823-9prirq`). The packed probe TypeScript closure passed (`20270101T073417429Z-1832-vom1dy`). The real capture browser probe has still not started, and the editor's viewport provider is temporarily withheld so the new registration cannot activate before that check.

### 07:41 UTC retry checkpoint

The second native batch also ended exit 101 without a linked component. The component driver classified the completed attempt as temporary compiler admission/memory failure and automatically retried after releasing the earlier Cargo unit locks. The retry has reused 387 units and is still waiting for the host to grow the manifest argument schema grant. The existing job remains the sole descriptor producer.

The viewport journey now sends physical mouse input at the canvas bounds through the event-source wrapper, because the canvas itself has pointer events disabled by the R3F event source. The updated probe passed strict scoped TypeScript (`20270101T074059610Z-17826-qwhdyj`). The 32-case mounted suite passed after adding retirement for stale displayed geometry (`20270101T073929585Z-95550-01n2ma)). The 20-case static binding suite with the latest manager-point contract also passed (`20270101T074030417Z-77426-42welw`).

The real Chrome capture process remains in host memory admission. The available local browser surface does not offer an already-running browser in this chat. The fleet readiness store could not be read, so no additional verified runner was selected. No Pages receipt has been published.

### 07:45 UTC live picker activation

The Chromium pointer-capture probe exited 0 (`20270101T070751772Z-94434-ec863s`). It used the real connected R3F manager and verified capture acquisition, capture retirement on pending movement, suppression of the cancelled up/click, and a fresh successful click with no page errors. The isolated harness used a Three port fixture and host-style capture cleanup.

The live viewport provider is restored after rechecking both tested gate and event-adapter source hashes (`20270101T074321984Z-13042-5y7fay`). Canonical React linkage again resolved all 2,649 modules (`20270101T074410516Z-77380-kt1iki`), and the actual mounted renderer suite passed 32 cases (`20270101T074410519Z-77382-m201tl`). Scoped actual host/Canvas typechecking is in host memory admission. The packed release must still witness the correct worker and front/back selection paths.

The descriptor driver has automatically started another attempt after temporary compiler admission failures and switched to the single component pass. Its first report processed 13 units and reused 25. No verified Pages candidate or installed publication receipt has appeared.

At 07:51 UTC the current single native pass advanced beyond the previous manifest argument schema admission point. It recorded 458 units processed and 454 reused, and was requesting growth for the store engine owners unit (`20270101T075109905Z-33853-v89smg`). It has not yet published either browser component or produced a verified Pages candidate.

### 07:59 UTC fresh native source capture

The older immutable source cut failed with Rust E0521 in the window-kits media add-on. The live source already uses a fallible, owning action ID constructor. The ownership and diagnostic checks are in [WINDOW-KITS-LIFETIME-OWNERSHIP.md](WINDOW-KITS-LIFETIME-OWNERSHIP.md) and [WINDOW-KITS-RELEASE-DIAGNOSTIC.md](WINDOW-KITS-RELEASE-DIAGNOSTIC.md). That build cannot pick up the fix, so its watcher group was interrupted and returned 130. The replacement canonical descriptor-and-stage run `20270101T075859574Z-78591-6jgdnd` has passed the Store descriptor preflight and source admission. It is the only primary release driver.

The candidate smoke runs the large static glTF picking journey in a fresh context of the same admitted Chromium process as the cold startup, edit, export and offline checks. The verified receipt comes after both journeys. Strict smoke TypeScript passed (`20270101T075531144Z-91016-tgpjx1`). The updated promotion contract also requires an admitted installed-checkout smoke for later watcher starts. The watcher lifecycle and all seven packed-component byte/custody fixtures passed (`20270101T075933138Z-23474-h7xln6`). The live watcher predates the installed-smoke command edit, so its installed verification must be checked separately if that step fails.

The isolated production snapshot-to-submit comparison used an asset with 115,200 triangles and checked hit face and distance against Three. Packed submissions took 2.02, 6.35 and 1.88 ms, compared with 4.87, 3.88 and 5.13 ms for the generic path (`20270101T075436372Z-10644-3lm4bu`). These are submission timings. The packed browser journey measures visible hover and click responses independently.

The first live host/Canvas typecheck was stopped by the memory watchdog at 1,047 MiB RSS on a 1,024 MiB reservation. The supported default `repo typecheck` retry is waiting for capacity with the actual renderer import closure. There is still no installed release receipt in the Pages checkout.

### 08:05 UTC offline Cargo authority retry

The fresh 07:59 attempt reached live-workspace Cargo synchronization before it emitted a new immutable cut. The lease registry showed `repo:compiler-writer:headroom`, with no stale holders from the earlier interrupted producer and no lock wait edges. The preparation child had `CARGO_NET_OFFLINE=false`. That mode requests a full compiler allocation for possible registry writes. The offline mode retains the same canonical source custody and needs only the configured lock-publication storage. An earlier build populated the Cargo dependencies used by these targets. No safe material disk reclaim was found in the repository cache audit. See [FRESH-DESCRIPTOR-RETIREMENT.md](FRESH-DESCRIPTOR-RETIREMENT.md) and [DISK-RECLAIM-AUDIT.md](DISK-RECLAIM-AUDIT.md).

The online attempt was interrupted before descriptor production. The new primary controller is `release-stage-bound-jan01-0803-offline.log` with the matching fresh descriptor log, `CARGO_NET_OFFLINE=true`, one Cargo job, and the same attestation and promotion checks. The new controller also includes the admitted checkout smoke. It passed Store descriptor preflight and is waiting for host memory admission before taking the source cut. The Pages checkout still has no receipt. The fleet store answered status intermittently, with no eligible execution established for this release. The hidden inner progress reason was reported as `g1-m10-1141`.

The typecheck has not acquired a compiler process. A sampled stack at 08:04:51 UTC shows its native CLI parked in `script_runtime::parking::door::park` before dispatch (`20270101T080451988Z-64676-rvglmw`). No typecheck verdict is available.

### 08:09 UTC hub workspace membership repair

The first offline retry passed memory admission and browser support generation. Before source capture, Cargo synchronization refused the absent manifest for `semio-hub-inference-routes`, which the live hub workspace, routing crate and lock file already declared. The replica reported convergence and the exact restore dry run found no prior deletion. The package manifest was supplied from the current lock, source and nearby workspace conventions. Offline locked Cargo metadata confirmed the package's existing Rust root and 12 dependencies (`20270101T080809987Z-37880-tkkp68`). See [HUB-INFERENCE-ROUTES-MANIFEST.md](HUB-INFERENCE-ROUTES-MANIFEST.md).

The release preflight now invokes the same hub workspace-member arrival guard before descriptor admission. The guard passed against the repaired workspace (`20270101T080908199Z-14575-4pe1qe`). The updated release regression failed before adding the guard (`20270101T080853094Z-95135-kvhql8)) and passed afterward (`20270101T080908166Z-14588-m2cww7`). The absent-manifest blocker `g1-m10-1143` is resolved. Cargo compilation of this source is pending. The 08:08 offline descriptor-and-stage driver is the only primary release driver and is still in host memory admission. The checkout still has no publication receipt.

At 08:14 UTC an isolated two-state fixture exercised the release preflight against a simulated unavailable replica. Both the preflight and independent offline Cargo metadata rejected the missing member and accepted the same workspace after the manifest appeared (`20270101T081447598Z-84122-drfedn`). An exploratory run without a replica or tracked-file history established the underlying guard's intentionally different no-replica behavior. The test did not alter the live hub workspace. The compiler-specific cache collection dry run found zero eligible stale bytes and retained the active compiler lane. See [DISK-RECLAIM-AUDIT.md](DISK-RECLAIM-AUDIT.md).

### 08:15 UTC native preparation progress

The Cargo launcher now forwards filtered stderr while the child runs and retains bounded diagnostics for result handling. The real-child contract suite passed 12 tests and 171 assertions, including a child held open until its progress reached the parent, delayed sink ordering, admission-record filtering, and cancellation. The normal repo test-file request stayed parked, so the suite ran through a focused registered Bun invocation. See [CARGO-WRITER-STREAMING.md](CARGO-WRITER-STREAMING.md). The progress blocker `g1-m10-1141` is resolved. The 08:08 descriptor driver has not yet been admitted to capture the release source. The Pages checkout remains clean and has no release receipt.

### 08:21 UTC release preparation resumed

The 08:08 controller (`20270101T080829238Z-63171-3oq07w`) received its 768 MiB initial grant. Its first hub workspace synchronization finished and the driver now runs the separate `semio-plugin-describe` emitter workspace synchronization. No new immutable source cut or linked component has been reported yet. The expanded live preflight passed all eight checks, including the browser facade import (`20270101T082122606Z-29001-0q93e4`). The broader viewport typecheck is still parked before dispatch, and the final packed browser smoke and checkout installation are pending.

### 08:24 UTC immutable release input verified

The canonical 08:08 driver captured the source cut `b71578e054d6f91d4574730a51d795063d40f6f0461fbec817bef9beeeeed733`. Capture reported 212,560 files and 1,986 MiB in 100 seconds. Both the repaired window-kits media source and the newly mounted inference package manifest match the live bytes in this cut (`20270101T082433509Z-79440-79mnb0)). The cut contains the owning `ActionId::try_v1` call. Compiler storage verification passed. The linked components, packed browser smoke and installed checkout receipt are pending.

At 08:25 UTC Cargo was producing compiler artifacts for the captured source. The canonical descriptor invocation reports one Cargo job, offline Cargo and disabled incremental output. The release driver has not yet reported a terminal compiler result.

### 08:38 UTC emitter and durable preflight regression

The release regression now runs the absent/arrived hub member fixture directly and compares both outcomes with independent offline Cargo metadata. It passed together with the original packed core and promotion custody cases (`20270101T083747566Z-48353-llb8p3`). The canonical descriptor driver has emitted 283 compiler artifacts from the frozen source, with serial memory fallbacks. Its emitter cache receipt was stale against ten changed source observations, beginning with Cargo.lock. The active authenticated run continues. See [fresh-emitter-rebuild-reason.md](fresh-emitter-rebuild-reason.md).

At 08:47 UTC the new emitter had produced 393 compiler artifacts. Its manifest argument schema unit was admitted after a supplemental memory grant and emitted a library artifact (`20270101T084752189Z-23609-bjsppm`). Earlier component runs had stalled at admission for that crate. The canonical build is still active with the verified source cut and the Pages checkout has no installed release receipt.

### 09:30 UTC Store verifier lifetime and fresh retry

The 08:08 controller ended with exit 1 during the descriptor emitter, after 598 compiler artifacts. The immutable cut lacked the `'static` verifier bound required by owned record snapshot open and erased retirement. Rust reported E0310 in the Store member-open crate. The live trait already contains the peer's owning bound. Its non-test drawing verifier and the unit-struct default and test verifiers own their inputs. See [MEMBER-VERIFIER-LIFETIME-AUDIT.md](MEMBER-VERIFIER-LIFETIME-AUDIT.md). The structural audit did not compile the crate. Blocker `g1-m10-1149` remains accepted until the exact fresh build passes it.

The sole replacement controller started with the new `release-stage-bound-jan01-0930-offline.log` and matching descriptor log, offline Cargo, one compiler job, and the same exact core, smoke and installation gates. The 08:08 job is terminal. There is still no release installed in the Pages checkout.

At 09:53 UTC the fresh 09:30 controller was still in initial host memory admission after passing the expanded preflight. The older requests in its queue belong to separate active work. A sampled 512 MiB request was recorded as waiting with zero reserved memory. There was no established stale claim or supported reclaim action. The fleet hosts report showed no confirmed eligible executor for this build. See [QUEUE-ADMISSION-AUDIT.md](QUEUE-ADMISSION-AUDIT.md). The full viewport typecheck remains parked, and the checkout has no installed release receipt.

At 10:11 UTC the primary 09:30 release controller and the broader viewport typecheck were still live. The release remained in initial shared host memory admission after approximately 40 minutes in the command queue. It had not captured a source cut or started the emitter. The audit established no safe claim to reclaim and no verified fleet substitute. The dedicated Pages checkout was clean in the latest read-only check (`20270101T100702367Z-85361-bqrn6b`). Candidate smoke, checkout installation, and installed smoke still require successful descriptor production.

At 10:14 UTC both live command handles answered without exiting. The release was still waiting for its initial memory grant and the typecheck still had no result. The fleet listed one free host, g1-m08, but its last setup attestation was 307 minutes old and its readiness loop was stopped. The latest Pages receipt check found no installed release. This was a verified wait.

At 10:15 UTC both command handles were live. The release controller remained in initial host-memory admission and the full viewport typecheck had no terminal result. g1-m08 remained the only listed free fleet host and had no current verified readiness. The viewport event adapter and pick-gate hashes still match the Chromium capture receipt, and the production host retains the pick-gate provider. This repeats the same verified wait for the second consecutive goal turn after the 09:30 corrective work. There is still no installed release receipt.

### 10:16 UTC blocked audit

The same host-capacity dependency has persisted across three consecutive goal turns since the corrective release restart. Both the release controller and viewport typecheck answered their session polls without exiting. The release has not started the emitter. The local admission snapshot reports negative headroom, and the sole free fleet host g1-m08 still lacks current setup readiness. There is no established stale claim to recover. The Pages checkout has no installed release receipt. Both processes remain queued and undisturbed. Completion still requires successful descriptor output, exact candidate and installed browser verification, and staging in the Pages checkout.

### 12:13 UTC resumed release and hub lock check

The admitted 09:30 release controller is still live. It captured snapshot `b331755b1daf7352c4d2755cc72b336798a1fd0cc692c2b65edef1f3aaa2b256` after refreshing the hub Cargo lock inside the snapshot. Its Store verifier contains the owning lifetime bound and matches live bytes (`20270101T121217594Z-2717-pbhkky`). The native descriptor emitter is compiling. The viewport typecheck is still live and has no terminal result. g1-m22, the sole listed free fleet host, has no current setup attestation.

The live hub lock and captured lock differ, and both prior stdio component source receipts name that lock. A managed offline Cargo metadata request was submitted for the live hub workspace to reconcile it under repository ownership. The final release guard still requires current source rows to match the frozen inputs before promotion. See [frozen-hub-lock-reconciliation.md](frozen-hub-lock-reconciliation.md). The Pages checkout has no staged release.

### 12:20 UTC release source drift diagnostics

A read-only comparison across the 16,119 distinct paths listed by the last two ordinary component receipts identified five frozen/live differences. Both historical receipts list the hub lock, two SPR module sources, the plugin host, and the renderer staging source (`20270101T121802556Z-36521-3rcd4y`). The currently compiling component receipts will determine the actual promotion inputs. A bounded independent sample of 150 glTF files matched. The managed live hub lock request is in host admission.

The verifier still refuses any source mismatch and now reports a bounded file sample plus the full mismatch count for the failing receipt. Its simultaneous changed-required/new-optional regression failed before the change (`20270101T121836159Z-39349-yv8kth)) and passed afterward with the existing packed-core and promotion gates (`20270101T121858084Z-41797-4gtfny`).

The current ordinary release produces the broader stdio components. The newer native browser-site route stages an invocation-bound local static candidate and emits exact native core observations, but it does not yet produce the Pages release manifest and offline shell expected by the full browser gate. See [GLTF-RELEASE-ROUTE-RECHECK.md](GLTF-RELEASE-ROUTE-RECHECK.md). The ordinary descriptor producer remains active.


## Release custody and compiler checkpoint at 12:29 UTC

The active b331755b1daf snapshot reached 615 native descriptor-emitter Cargo artifact records. The crate that failed with E0310 in the previous cut, semio_os_store_member_open_store, was freshly built successfully along with semio_os_store_space, semio_os_kernel and semio_framework_mesh_engine. Artifact check 20270101T122928574Z-152-uhpney and blocker g1-m10-1149 resolution record the recovery. The overall emitter, release components, packed run and install remain independently gated.

The ordinary host and mesh components include the same glTF application identity and native editor/viewer creation functions as the narrow development alternates. The ordinary host's generated composition includes the glTF artifact contribution and its plugin consumes the prepared catalog. The supported production command therefore continues using the ordinary components. Final runtime verification uses the catalog and actual packed editing journey. The narrow alternate declaration is not treated as a production requirement.

The additional native Pages candidate mode is reachable through the real dev entry. It retains source, catalog, licence and Vite generation custody, binds all browser core observations to encoded and decoded bytes, and packs with the canonical Pages loader, offline worker and receipt. The source cut has byte-identical glTF release registry, contribution, icon, social card and site declarations (20270101T122857156Z-97780-hih4wr). The command help and selection cover draw and stdio-gltf only. The broader ordinary native site selector continues accepting other registered sites without the Pages option. The neutral selector/entry and registered producer suite passed 4 tests and 95 assertions (20270101T122833642Z-96181-x131jq). The synthetic integration of the real Pages helpers passed 1 test and 7 assertions (20270101T122833643Z-96182-4h9erv). It does not issue the actual native stage capabilities. The observed ordinary browser core fields pass their real held group fixture, 7 tests and 121 assertions (20270101T122459105Z-77635-x8osj9).

Two live app-channel barrels temporarily re-exported missing media-port-scope symbols. The module and callers were absent and the exports postdated the compiler cut. Both dangling exports were removed together. The formerly failing local browser bundle suite then loaded successfully. The Pages checkout still has only its original files.


## Exact release handoff at 12:37 UTC

The b331 native descriptor emitter published its completed prerequisite with result built and released the managed compiler lease. The later artifact test found that the glTF schema reader and Rust decoder defaulted missing opaque GLB omission provenance to false, while the authored JSON contract required a Boolean. Both readers and the schema now align, existing fixtures already supply the field, and the empty model constructor still explicitly sets false. The authoring and provenance checks passed 4 tests and 33 assertions (20270101T123646226Z-58693-g9n3pb). A precise Rust test for the snapshot root crate is scheduled separately.

Because the Rust decoder changed, the completed emitter was preserved but the previous component cut was retired through its tracked process after the checkpoint, with exit 130 and released leases. The new managed native Pages route has its own completion log and will capture a fresh source cut. Its support, Vite, release pack and exact native core receipt are held in one invocation. The independent watcher validates its complete event, both glTF component observations, receipt identity, decoded native payload and full browser journey before invoking receipt-pinned Pages promotion.

The native distribution receiver and release helper tests passed 6 tests and 38 assertions (20270101T123820044Z-69165-9qymfj). The existing receiver test now expects the current generation authority diagnostic and checks that a detached collector fails before opening storage. The superseded ordinary live-lock metadata query was cancelled after the handoff so the captured native release lock is the authoritative input. The local replica is healthy and shared services were left running.


## Managed admission retry at 13:01 UTC

The independent release guard and ordinary continuation regression passed 20270101T124028305Z-76690-br3mdl. The extra fixture rejects an incomplete native invocation, a receipt mismatch, missing glTF component observations, duplicate observations and an escaping module path. The destination remains untouched.

The live source preflight passed all eight closure checks in 20270101T125928437Z-39876-9fk9mc. Scoped source-limit checks report zero violations. The process-level TypeScript/importer check did not run and was cancelled to remove the older queued request. Release-adjacent unit tests and the prior browser renderer harness provide their own separate evidence.

The initial native Pages request waited before any script stages for over 23 minutes and was cancelled after confirming its exact waiting identity. The same canonical command was reissued with a 512 MB explicit initial reservation, one job, the earlier queue timestamp, and managed compiler growth available. Current process session 50404. The independent Rust provenance test remains scheduled as session 22791. The active release log is release-native-pages-jan01-1301-512mb.log.


## Direct native release at 13:27 UTC

The 512 MB request passed the capacity gate, then held its grant while waiting behind eight active compile jobs in a second scheduler. Its exact queued ticket was cancelled without interrupting those jobs. A direct managed release request then reached the live command after receiving exact request priority. It caught the native browser-site runner importing the component source-capture function from its old barrel. The import now points at the component capture owner and the entry test loads that exact module and checks its export (20270101T132615662Z-83902-17h19u, 3 tests and 12 assertions). The updated independent guard also accepts the managed run's successful terminal receipt and rejects a failed wrapper (20270101T131840815Z-35753-yitprd).

The corrected direct job, session 44229 and log release-native-pages-jan01-1325-capture.log, passed memory admission and is preparing the exact component Cargo recipes under the source phase. No new cut or Pages candidate has been issued yet. The local process-collection dry run found zero reclaimable bytes (20270101T130615532Z-69669-4wy8s0) and the currently reporting fleet hosts had no eligible free worker.


## Current captured release at 13:32 UTC

Session 44229 captured the managed source image 85a88ac800a9d5544421688ec252ddf1e5f7e0a535e0c5b0ce8672eddf167c42 at /Users/ueli/.l/3f08/c/85a88ac800a9. It includes 212,981 files and 1,989 MiB. The native Rust snapshot root, authored schema and TypeScript reader are byte-identical to the strict provenance fix (20270101T133044307Z-3039-meriyl). Native describe reused the captured source identity. The emitter prerequisite has started and reserved compiler lane qafdfc6. No candidate or deployment receipt exists yet.


## Shared Rust closure repair at 13:39 UTC

Cut 85a88ac800a9 failed before Cargo compilation because os-spr channel declared and re-exported a nonexistent media-port scope module. Current WGPU save and the reactor already use those exports. The missing Rust implementation was added against the existing authored contract and mounted Rust test. The TypeScript reader and shared boundary corpus passed 2 tests and 24 assertions (20270101T133552942Z-16926-4xmw9e), including the exact Unicode and canonical generation limits. Scoped limits reported no violations on the changed channel source and module. The Rust production module still needs the actual native compiler. Blocker g1-m10-1156 is tracked.

The focused glTF Rust provenance test started but stopped before compilation because its local nested Cargo registry lacked the pinned json 0.12.4 dependency in offline mode (20270101T123601821Z-52187-6v9r6e). A targeted managed fetch for that locked Cargo workspace remains queued as session 60434. The broad dry-run planner was cancelled so it does not draw capacity from the release.

The current native production attempt is session 26841, log release-native-pages-jan01-1335-media.log. It was admitted and is capturing a new frozen cut with the media module. No release candidate or checkout change has occurred.


## Current compiler run at 13:55 UTC

Native Pages session 26841 captured cut 0ca8da3fe4b7d816ad9a5a5bd4d593271e3b8a74503d90f8a70978b267fccd42 at /Users/ueli/.l/3f08/c/0ca8da3fe4b7. Its media-port module and strict glTF snapshot decoder match the intended source byte for byte (20270101T134039898Z-61579-p5ewz8). Browser vendor support was published. The emitter has produced 483 Cargo artifact records with no hard error. semio_os_channel compiled freshly in this cut, so blocker g1-m10-1156 was resolved based on native compiler evidence.

The targeted dependency fetch was converted from the generic 2,112 MB Cargo request to a 512 MB online locked metadata request for the same glTF workspace. The latter is session 95231, gltf-cargo-metadata-jan01-1343.log and its generated JSON result. It remains in the queue. No candidate has reached end-to-end Pages smoke or promotion yet.


## Emitter completed and browser components compiling at 14:48 UTC

The held descriptor emitter published a durable built receipt at 14:14 UTC for attempt 4098ccb9-929b-4dab-bf6d-9181e04e04b1 after recording 628 Cargo artifacts. The same release invocation entered its one-pass, two-component browser build under warm generation wEDH2vf. The latest compiler check counted 547 units processed and 192 reused from the fleet cache, with neither component staged. The browser package, candidate browser smoke, checkout promotion and installed smoke are still pending.


## Browser component compile stopped and fresh retry started at 15:00 UTC

Native Pages session 26841 exited 1 after the browser stage processed 691 units. It staged neither component. The Rust parser identified a malformed doubled lifetime on the shared media recipient inherent impl (blocker g1-m10-1158). The actor input decoder also reached the 120-second managed admission bound, which the broker reported as a capacity refusal. The failed run never produced a Pages candidate.

The current shared source already has a single lifetime on the inherent impl. A read-only scan across 12,625 stdio, plugin and SPR Rust files found no other matching malformed lifetime pattern. The direct managed retry, session 75669, has its own output log release-native-pages-jan01-1500-lifetimes.log and its initial request IQrIHSkSSlTYJx_6JprH6Q received top priority. It will take a new source cut to bind the fixed source. Cache reuse and source correctness still need compiler evidence.


## Fresh capture and startup import check at 15:07 UTC

Session 75669 was admitted after 24 seconds and captured 4a9bdf8b5c48f5f9908fb57a2e427bde23b7f294a1626b6be18ba9973536d1fa. The current media recipient file and its frozen copy both have SHA-256 bfceb81c7e844810e8d41417db85e478d69268c50bd42e6e99d76092fea64cc0 and the corrected inherent impl (20270101T150610085Z-83047-i6owxz). Independent tree-sitter-rust parsed the full live file (20270101T150118389Z-92652-ivqxgb). Native type checking remains pending.

The managed command detected a second shared-source problem before component compilation and automatically requeued. The live local-site startup-witness owner referenced by four imports is absent (g1-m10-1159). A relative-import audit traversed 4,916 files from the native site, materialization and release staging entry points (20270101T150711581Z-99704-uqwlff). It found these four imports and one missing split-cut wire compatibility owner. Delegated both repairs independently. The same-cut release does not invoke the split-cut check. No candidate or deployment receipt has been produced.


## Startup owner restored and second captured attempt at 15:14 UTC

The managed command automatically restarted, admitted and captured 32bee87c1b366d7b9c347ddea9a6d8c4e51008f063f7db81c334851bc45af32b at /Users/ueli/.l/3f08/c/32bee87c1b36. The Rust media cursor, glTF snapshot decoder and restored browser startup owner are byte-identical to their live source (20270101T151241576Z-1598-4gx4jd). The startup test exercises real component wrapper rewrites and the raw-core rename and compares compressed publication to decoded identity, with 3 tests and 6 assertions passing (20270101T151008762Z-50918-t5anto). Scoped type checking passed (20270101T151008766Z-50917-1zd147), as did the release, local-site and entry suites with 14 tests and 155 assertions (20270101T150919789Z-35923-f16vg1).

The native invocation passed the missing startup import boundary and published canonical vendor shims and shard worker support, so blocker g1-m10-1159 was resolved. The final relative-import scan reported only the missing optional split-cut wire check (20270101T150854752Z-28378-k1wj5x). Pages releases reject split-cut selection before dispatch. The separate deployment receipt and actual browser checks are still pending.


## Native site import closure at 15:47 UTC

The shared tree now includes the split-cut wire compatibility owner and its neutral fixture. The wire guard passed 1 test and 8 assertions (20270101T154741065Z-99527-2mhoiy). A repeat native site audit traversed 4,919 files with zero missing relative imports (20270101T154730106Z-98149-2rvkdi). The earlier missing owners are therefore reconciled in the current live source. The active 32bee Pages invocation uses one source cut and does not call the separately frozen wire comparison.

The native core and Pages helper regressions also passed 2 tests and 16 assertions (20270101T151805979Z-3181-ad1tzu). Production emitter compilation reached about 500 Cargo artifacts and remains in progress under session 75669.


## Descriptor emitter completed for cut 32bee at 16:21 UTC

Release session 75669 recorded 628 Rust compiler artifacts, including the freshly built shared kernel. The stable artifact build completed and its durable prerequisite published as release mode, stage complete, result built, attempt 4e21cb6b-7751-47cd-af98-c93b968fbdce. This is the descriptor emitter required by both browser components from cut 32bee87c1b366d7b9c347ddea9a6d8c4e51008f063f7db81c334851bc45af32b. The emitter, its artifact inventory and the source scan are separate from finished wasm components, the Pages output and the checkout smoke.


## Mounted child receipt and fresh source retry at 16:24 UTC

After publishing the descriptor emitter, session 75669 exited 1 before compiling either browser component. The Rust source closure refused mounted_child_receipt in plugin declaration app because cut 32bee carries the declaration and lacks its file. The live shared implementation is already mounted and matches its typed child-turn consumers. The live file has SHA-256 8f7ba78b0186aef5f31cb6c3dadbdaba7a1dc5c5fd803138097f02c24163091b (20270101T162337899Z-74810-syk9gz).

The managed release was reissued as session 15500 with log release-native-pages-jan01-1624-child-receipt.log. Exact initial request MSf2VD1c9nY1haKxE2WqMA moved to top priority. Its source cut must include the child receipt plus the earlier media, startup and snapshot corrections. Scope-directed preview found another missing Rust module, staged_origin in the JSON receiving source. That owner is under repair before the next usable cut. Emitter reuse is left to the canonical verifier.

Separate glTF test dependency metadata session 95231 was admitted after its long queue. It exited 101 because the live nested glTF Cargo.lock is stale relative to current manifests and locked metadata refuses to change it. That is a distinct prerequisite failure for the isolated Rust test. The browser production route uses the managed frozen hub lock. No native Pages receipt or checkout change has occurred.


## Native source preflight expanded and incomplete attempt retired at 16:27 UTC

The managed release cut 32bee failure is recorded as g1-m10-1162. A scoped Rust preflight of 660 historical browser crate roots flagged the additional missing staged_origin path before the next component build (g1-m10-1163). The release lead interrupted only its own session 15500 before any emitter or browser compilation started, avoiding recompilation from a known incomplete source state. The process exited 130 and the active grant process was gone.

The current JSON receiving source also calls three unmounted paid-session methods. The staged source capability and the paid-session owner are being reconciled independently with their original decoding and retirement contracts. The advisory preflight accepts an exact captured root and distinguishes a missing production module from its one unsupported generated-source callback. The real release still applies the current exact Cargo graph.

The isolated glTF lock is staged and additionally modified in the shared tree (20270101T162555446Z-17719-8bneoz), so the release work uses the frozen hub lock and leaves that staged state to its active owner. The installed Pages checkout remains pending.


## Receiving fixes and managed release restart at 16:31 UTC

The staged JSON source now owns a controlled retirement slot, the original paid source identity and a handoff byte quote. The close entry requires the genuine issuing Source and the necessary Send bound. Independent tree-sitter parsed the staged source and its parent (20270101T163010005Z-98405-fv5ekr). SQLite matched the neutral four-case issuer fixture (20270101T163004114Z-96731-2h6d4f). The live paid-session owner now supplies source validation, an exact slot handoff quote and a funded move into an empty slot. A shared concurrent implementation briefly produced duplicate methods. The owner was reconciled and showed one definition of each method (20270101T163126536Z-22018-qbdz5l), with paid-session source and tests passing a syntax parse and unique test names (20270101T163135226Z-25267-xjsrrs). Rust type and behavior tests still require compiler evidence.

Live advisory source inspection covered 662 roots with no missing authored modules and listed two token generators separately (20270101T162944902Z-90655-iq6rme). The next native Pages session is 83909 with log release-native-pages-jan01-1630-receiving.log. Exact initial request Y4UGmXOA2T7Nm-A5lNT8QQ received top priority. Its captured root will receive the same source preflight and precise checks for the three paid-session methods. No candidate or deployment receipt exists yet.


## Shard dependency repaired and captured source preflight passed at 16:38 UTC

Session 83909 exited 1 before capture because the shared shard manifest declared a crate whose directory had never been mounted. The existing shard still owns all current custody code and tests, with zero production uses of the absent crate. The incomplete production, development and testkit edges were removed and its full mounted implementation and shared lock were preserved. Scope-limited Cargo metadata and independent TOML checks passed (20270101T163337372Z-62446-0fbfn2). Recursive manifest checks passed with 2,664 visited and zero missing after the live repair (20270101T163342022Z-63695-00k7n3).

Canonical native Pages session 22529, log release-native-pages-jan01-1633-shard.log, captured cut 567a45f87acbd65c2aa618b00eba29a52c767840cd214e8e244b1d73e3787a33 at /Users/ueli/.l/3f08/c/567a45f87acb. Its child receipt, media cursor, startup witness, staged JSON source and paid session match the live fixes byte for byte. It has exactly one definition of each paid session method (20270101T163748537Z-40258-mhk2ro). The captured manifest audit passed 2,664 paths with zero missing (20270101T163755274Z-42311-1v9v21). The captured advisory WASI source audit passed 662/662 authored roots and reported two generator files without claiming compiler-generated source evidence (20270101T163755281Z-42312-xj57g5). The browser entry's separate Bun import probe processed 241 browser sources with zero missing imports (20270101T163418080Z-74982-xbgs0p).

No actual browser component or Pages candidate has been staged at this checkpoint. The release continues under the managed compiler and will use only a candidate emitted by this exact successful build for browser smoke and receipt-pinned promotion.


## Emitter compiler stopped on original scope retirement at 16:44 UTC

Session 22529 for cut 567a exited 1 after reporting 186 descriptor compiler artifacts. The only rendered compiler failure was semio-framework-job-context-step. Cargo counted 16 errors, with the held log showing seven E0599 diagnostics from define_original_job_native_source! that invoke five missing StepContext methods. The affected operations read the bound retirement recipient and imported scope serial, refund the reserved receiving scope, and bind or clear the retained recipient. No browser components were staged. The precise build log is release-native-pages-jan01-1633-shard.log.

The managed source and manifest audits for this cut passed before Cargo. They are advisory for mounts and deliberately make no type-check claims. The StepContext scope-retirement protocol is under source repair while the release watches for a coherent cut. The glTF snapshot decoder remains byte-identical to the strict provenance change in cut 567a (20270101T164306142Z-39284-agi9ys).


## Recipient-bound retirement restored and native release restarted at 16:47 UTC

Blocker g1-m10-1164 tracks the emitter compiler failure for missing StepContext scope-retirement operations. The live decoder owner now retains the bound recipient across refreshed StepContexts and exposes exact imported-scope serial, bind, clear and targeted refund operations. Unqualified refund refuses reserved scope stock, and owner close cannot discard a live reservation. Independent source parsing passed for the implementation and macro consumer (20270101T164703528Z-11979-mue6ee). The live owner is being checked for other transfers that could bypass the reservation, and an existing test-only close identity fixture is being restored separately. These checks do not replace the real compiler or Rust behavioral test.

Managed session 61448 started with log release-native-pages-jan01-1647-retirement.log. Exact initial request 4XXlXoyqniWJR8YrzhtKxA received top priority (20270101T164730021Z-19268-s5v48a). The target remains the actual stdio-gltf Pages release and receipt-pinned local installation. The known source, manifest and browser test gates remain pending on the output of this invocation.


## Retirement fix captured and source preflight passed at 16:51 UTC

Session 61448 captured cut 4133dad9d26bab4c573a7f881c2bcb9d90a8b676320e29229fa2d00e68f80388. The decoder owner's SHA-256 is 510a4fe02e0096243ce30032d2e09c08fcb560865d720bc4b8c5f630ac326481 in live and the snapshot. All five formerly missing methods have exactly one definition (20270101T165106457Z-87750-jghdw2). Reserved scope stock cannot be transferred via the generic take or adoption paths. The repaired test fixture and method syntax were checked but Rust behavioral coverage remains pending. See STEP-CONTEXT-RECIPIENT-RECONCILIATION.md.

Frozen manifest discovery passed 2664 paths (20270101T165112763Z-89708-1ionq7), and advisory WASI source discovery passed 662 authored entries (20270101T165112775Z-89707-48djo2). This verifies source availability in the exact cut with the current repairs. The descriptor and browser component compiler gates remain in progress.


## Paid JSON output error type fixed in live source at 17:44 UTC

Cut 4133 compiled the repaired semio-framework-job-context-step crate freshly (20270101T165556062Z-77832-n2ju0w), resolving g1-m10-1164. Session 61448 then stopped after 564 descriptor artifacts on three E0282/E0283 diagnostics from the same untyped local Result in paid_session_output_step. The conversion accepted several error sources, so the compiler could not infer which one. The live receipt source now types that closure as Result<RetainedCloneStep, ValueError>; the other relevant closures return a concrete ValueError on their refusal paths. The current source SHA-256 is d8c9d2a0f1d7b670abf9933a480f67805ff3f387a06530c8122803c5056046ff. This is a source-level correction, with full compilation pending.

Session 89196, log release-native-pages-jan01-1744-json-result.log, is the next managed native attempt. Initial request i24WabuTBLBGvUsihnI42Q received top priority. Its frozen snapshot must carry the typed closure and prior repairs. No browser components or Pages candidates were staged by the failed run.


## Frozen preflight caught an absent DSL Pack adapter at 17:50 UTC

Session 89196 captured 943291a3c202bf40cbd885bcf8d1d3a7c64d772088a8268c1ed7dd4ed4cefd32. The paid JSON receiver in that cut matches the current typed closure and all earlier verified receiving modules (20270101T174954807Z-36782-1jrbjy). Captured Cargo manifests passed, but the advisory WASI source scan caught a new missing Rust owner before the emitter was compiled. DSL record model now imports encode/canonical_pack, whose declared Rust source path does not exist in this snapshot or live source. This model is part of the descriptor emitter's actual Cargo artifacts on earlier cuts. The owned release was interrupted before spending another compiler pass on the known incomplete cut and exited 130. No peer was stopped.

The Store operation publication has real callers and native tests for the borrowed Pack adapter. The shared implementation needs to preserve borrowed values and exact numeric/text roles, including explicit refusal for octet-backed noncontiguous keys. Concurrent work is tracing the source contract before the next capture. No browser components or Pages candidates are staged.


## Canonical Pack mapping captured and preflights passed at 18:00 UTC

Managed session 44249 was admitted for release-native-pages-jan01-1755-canonical-pack.log after its exact initial request zohz1xbq9RkOAxUzubarGw received top priority. Its source cut is 590f259dac4c1c0e0e0255ff237dd93d595a2c381955e73125686ac914bb1382. The settled Pack adapter is byte-identical to live with SHA-256 1e4576db0499a787b35699efd6abcbd32a2d36fc64bc098ec79462214a2d680d. All earlier child receipt, media cursor, startup witness, staged JSON source, typed paid receiver and retirement owner bytes match live (20270101T180004820Z-71912-tmav64). Captured manifest discovery passed 2664 paths (20270101T180013638Z-72338-8b7l4y); advisory WASI source discovery passed 662 roots (20270101T180013640Z-72339-8co844). This resolves the three missing-source blockers g1-m10-1162, g1-m10-1163 and g1-m10-1167.

The new adapter keeps intrinsic Pack roles backed by the borrowed nodes and refuses noncontiguous keys using UnsupportedOwner. Its neutral fixture and Rust syntax checks are recorded in CANONICAL-PACK-SOURCE-AUDIT.md. Source inspection found typed glTF snapshots use raw buffers and the normal export goes through the self-contained JSON/GLB exporter, while the separate prefixed URI overlay has no established production caller on the Store operation adapter. See GLTF-URI-PACK-REACHABILITY.md. Full compiler and normal lifecycle browser evidence remain pending.

## Release fixture preflight at 18:37 UTC

All fourteen release smoke fixture entry points exited zero under managed Bun (20270101T183710713Z-83213-ptqgmu). The sweep independently exercised morph weights, GPU instancing, embedded picture, animation rig, variants, textured strokes, scene authoring, Meshopt, source editing, embedded and sidecar BasisU, demo assets, archives and corrupt-input controls. These cases validate the fixtures and their independent oracles. They are distinct from running the browser journeys on packed WASM.

Session 44249 reached 533 error-free descriptor artifact records on cut 590f259dac4c. The exact manifest-argument schema unit asked the host for 287 MB above its 768 MB grant at 18:32 UTC. Its request has top priority. The two hosts advertising free capacity were ineligible for native fleet work: readiness is disabled on g1-m01 and its record is stale on g1-m20. The existing managed local build remains active.

## Paid JSON receiving compiled on the release cut at 19:00 UTC

The exact active descriptor emitter compiled semio_framework_pack_json_output_receiving freshly as artifact 565 on cut 590f259dac4c (20270101T190024210Z-49349-7jh8q8). Its explicit Result type cleared the previous E0282 and E0283 failure, and Cargo continued with no compiler errors. System admission let the kernel compile alone after its growth timeout, verified by real fresh compiler output (20270101T185617599Z-38548-lrjhuj). No candidate had been published at this checkpoint.

## Descriptor complete and browser component build started at 19:15 UTC

The exact release emitter completed after 628 compiler artifact messages. The native receipt for attempt 7151db97-ef85-43f9-9172-dea6c9c23359 records stage complete and result built (20270101T191349121Z-18238-omo28c). The downstream browser component generation is w6vVtCS under the managed component lane and carries two planned component builds. Its feature-aware source admission had reached 240 of 843 packages as observed in 20270101T191500116Z-22136-n7lbaw. That stage and subsequent Wasm links, bundling and browser tests remain active.
