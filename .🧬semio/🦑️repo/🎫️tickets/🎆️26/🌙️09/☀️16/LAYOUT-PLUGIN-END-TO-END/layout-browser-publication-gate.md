# Layout Browser Publication Gate

The ownership build is sealed to checkout `1b40cab9f745`. Later Clipboard, Camera and Viewer fidelity edits changed live files that its receipt cannot include. The browser proof now takes the exact source root as an argument and validates the selected Rust inputs against the published source table. It also checks the actual Wasm cores against their transpilation receipts before writing the browser proof. The ownership scope covers the first sealed build. The current scope adds the later Clipboard, context menu and retained Viewer render producer sources.

The verification test passed with five assertions. A later live-source tree, missing current-scope source, and changed Wasm each fail independently. The real old publication was also checked against the sealed ownership root and was refused on the editor declaration hash. It cannot count as a browser result for the ownership build.

The listener gate now requires the selected module proof and the worker digest. It verifies the served compact bridge, descriptor and Wasm cores before starting Chromium. It can run the Editor and Viewer Page journeys through a single listener with separate reports. The plan was verified through the managed Python tool, including refusal of a duplicate driver and of a browser run without module proof. Each Chromium journey gets its own broker grant when the verified listener is ready.

An active tool watcher waits on the existing component build handle. A successful build must pass the sealed-source proof before the watcher starts the normal managed React playground and runs both journeys. A failed component or proof returns its diagnostic without launching the browser. The later Clipboard and Viewer fidelity journeys require a fresh current-scope component.

## Direct handoff from an existing publication

`layout-published-browser.mjs` now resumes acceptance from a specific sealed checkout and its existing component receipt. The runner verifies the component before opening log files or starting a server, computes the worker digest, and starts the managed React playground and browser gate with distinct ticket-generated logs. It accepts the installed native repo executable through `SEMIO_LAYOUT_REPO` and puts its directory first for every descendant command. It stops its owned server when journeys exit and returns failure if the server exits first. The original component watcher still owns the in-flight build.

The Wasm file hashes now stream through a single 1 MiB buffer. The ownership baseline still checks its original source selection. The current proof also verifies the Layout model and display-list assembly sources. Six unit assertions passed, including digest equality across chunk boundaries and rejection of changed guest bytes. A real verification-only invocation using the working repo installation refused the stale Layout product against the selected checkout. The updated readiness probe returned the two intended journeys. The fallback's live server and Chromium path still await a successful component publication.

## Descriptor failure and recovery at 07:10 UTC

The first sealed source linked into a 203,865,793-byte WebAssembly component. The real descriptor emitter trapped before publication with `plugin-assembly.cancellation-incomplete`. I checked the compiled application's generated IDs, its migrated declarations and the proof catalog. The exact omissions were `streamTranslateSelection`, `streamRotateSelection`, `streamScaleSelection` and `abortTransform`. All four have actual retained factory routes and publish only to WindowTransient. The Editor now declares the existing typed factory's cancellation proof for each.

The lightweight preflight uses the repository's Rust block and proof readers. It refused the original sealed source with 26 matching proofs for 30 migrated generated commands and identified all four missing tools. It passed the live source with 28 matching proofs for 28 migrated generated commands. The source removal of the earlier window engagement controls explains the difference in generated roster size. The replacement managed build started at 07:05 UTC through the verified system repo. After two source churn retries, its private source capture began reconciling the root and Hub locks against the shared registry. An active watcher will check the build's actual source cut and publication before booting Chromium for Editor operations, Viewer Page, Viewer camera and fidelity. No browser run started against the failed component.

The replacement checkout sealed as `0bc39067da22`. Managed admission successfully refreshed the root and Hub lockfiles in the private copy. The cancellation preflight passed against that exact sealed source with all 28 proofs. Cargo planning continues against the corrected snapshot. The watcher owns the eventual browser handoff.

Cargo stopped the replacement build at the Editor crate's authored source boundary. Admission recorded 264,624 bytes before the crate's full closure was read, against the 262,144-byte ceiling. This is a per-crate limit. The earlier reader diagnostic named the last path and the budget remaining when it was encountered. The component did not reach Rust compilation or browser publication.

The Clipboard row and packet wire owners now compile in their own Layout package. Moving their existing source ownership removes 15,491 bytes from the Editor closure. A separate complete-module estimate still exceeds the ceiling after that move, so additional extraction is underway before another build. The replacement checkout retains the verified cancellation proof and refreshed private lockfiles.

## Source-boundary recovery at 07:19 UTC

The Editor now relies on three independently compiled owners for Clipboard wire, Clipboard selection and dependency scans, and export metadata and Drawing read custody. The export source owner shares the exact source read and receipt helpers used by the retained export job. The app-specific job factory and Layout command routing remain in the Editor crate.

A lightweight check using the repository source-closure reader and the actual WebAssembly compiler cfg measured 230,426 bytes across 14 active Editor files. That leaves 31,718 bytes below the 262,144-byte ceiling. Clipboard wire measured 15,695 bytes, Clipboard core 29,720 bytes, and export sources 18,108 bytes. The workspace manifests resolve all three member paths and their dependencies. The changed Rust files passed pinned syntax checking, `git diff --check` passed, and the cancellation preflight still matches all 28 proofs. The new managed build started at 07:18 UTC. Its watcher will run the Editor and three Viewer journeys only after the actual publication passes the proof. Native compilation and browser behavior of the new package split are still pending.

## Rendering engine source admission at 07:26 UTC

The cut that passed all 28 Editor proofs stopped while admitting the shared Layout rendering engine. The builder reported 271,415 bytes at the first over-limit read. The full Engine closure on the rejected immutable source was 303,486 bytes across 23 files. The browser never started on that build.

The preflight now discovers the Layout workspace members through Cargo manifests and evaluates the production library closures with the repository source reader and the workspace-pinned WebAssembly compiler cfg. It reproduces the Engine failure on the old cut. The current workspace passes all 30 production library checks after moving retained text flow, paragraph layout, fonts, and metadata into a dedicated local package. Engine is 188,868 bytes across 17 files. The retained text package is 115,109 bytes across 7 files. The closest remaining package is Layout mutations with 4,799 bytes of headroom. The preflight checks the standard source limit and common target cfg. The managed builder still validates the complete resolved graph and feature configuration. The package move still needs Rust compilation and runtime verification.

A replacement browser build began at 07:26 UTC. After compilation and publication, its watcher repeats both preflights on the actual sealed source. The browser runner then verifies the served component and runs Editor, Viewer Page, Viewer Camera, and Viewer Fidelity.

## Render surface compilation at 08:06 UTC

The `d4864652baa7` build compiled through the source and retained text package changes, then Rust rejected the shared render tree at `render-work` line 155. `scene_surface` accepts the app presentation kind. Layout supplied the distinct UI graph kind with the same variant name. The call now uses `semio_plugin::app::SurfaceKind::Canvas2d`, which is also the kind used by the direct Viewer surface. Pinned rustfmt parsed the change and its scoped diff check passed. The replacement managed build passed both live preflights and entered compilation. The corrected sealed component still needs to type-check, publish, and pass the same four Chromium journeys.

## 08:38 UTC repair and retry

The `0b711299094b` cut compiled the repaired shared Engine and then failed Viewer Preview with a scene surface type mismatch and Inspection Panels with two unresolved Engine imports. Viewer Preview now passes the scene API's `SurfaceKind`. Inspection Panels declares the existing Layout Engine under its own Cargo dependencies. The live production closure preflight passed all 31 packages, and the cancellation inventory matched all 28 entries. The replacement managed build started after the prior handle returned exit 1.

The named `editor-windows` journey is now selectable through the managed Chromium driver. It enables the cross-window fixture explicitly for that invocation and uses a separate output directory. Runner plan and syntax passed. Real browser coverage remains pending a verified publication.

## Integration preflight

The managed Bun `layout-integration-edges-preflight.ts` check validates the four Layout scene-surface calls and the actual Cargo package behind the Inspection Panels dependency. It caught the two source regressions on `0b711299094b` and passed on the repaired live tree. The corrected Viewer file also passed the pinned Rust syntax parser. Use the preflight against the sealed replacement cut before browser acceptance. The replacement passed admission across 1,022 selected compiler units at 08:42 UTC. No new browser result was produced at this checkpoint.

## Replacement cut and managed Chromium handoff

At 08:44 UTC the retry sealed `612a3f0646d4e5b54e8b61656011f299c0df6c8d884c4dcb70dd72703017f183`. The checked cut passed all 31 source closures, all 28 proofs, and all four scene calls plus the Panels dependency edge. The browser verifier now includes Panels Cargo and inspection source bytes in its current-source proof, and verifies the published semantic descriptor against its receipt. A watcher is attached to the authoritative managed run receipt, checks the source root logged by that exact run, and launches the five Chromium journeys only after exit 0. Its failed-predecessor path refused the prior exit 1. The replacement is compiling.

## Multiple sealed cuts in the managed retry

The managed command automatically retried after two compiler failures. The `612a3f0646d4` pass could not load the generated Store schema index during MutationLeaf expansion. The four live Store types already derive MutationLeaf and the live shard exists. The `5042f5ac7d30` pass failed because the shared history notice declaration carried a fixed length of 111 for 112 entries. The live Rust declaration now uses a slice, and the Rust test iterates its referenced rows. An independent managed check matched all 112 Rust notices to the neutral bilingual fixture. No complete browser or native compilation of this fix has finished.

The third cut, `19ede23794d1`, was captured just before the notice fix, and the original managed command remains live. Chromium acceptance now waits for exit 0 on that exact run receipt and verifies the last source root logged by the successful build, then re-runs all three preflights on that final cut. It keeps payload/descriptor hashes and the exact source proof checks, including Add Frame, Add Page and Blueprint ownership. The updated watcher refused an earlier failed receipt, and all four independent publication-proof fixtures passed. It is armed for six journeys, including STEP/IDML.

## Store index and notice admission

The same 14,280-byte generated Store index is present on the live tree and in the two newer sealed cuts. The first failed cut lacks it. The integration preflight now opens that exact shard inside the supplied source root, checks all four schema IDs, and opens and checks the corresponding schema documents. It also checks notice declaration length when present and matches every Rust row to the neutral bilingual fixture. The repaired live tree passed. The first failed cut reproduces the missing index and the third running cut reproduces the old 111-versus-112 notice count. The current managed command is still live. The compatible final cut needs to be verified separately.

The live source preflight passed all 31 production closures and all 28 cancellation proofs at the same checkpoint.

## Final captured retry

The managed command sealed `0ef1f27f6f8c3c78cb731387ea29082c09a7374a1adf287f94755edcc87a5be0`. The exact cut passed 31 package source closures, 28 cancellation proofs, 4 scene API callers, the direct Inspection Panels dependency, 4 Store schema documents and 112 bilingual notice rows. It includes the notice correction. Cargo is waiting on managed compiler storage with a forecast of 18.7 GiB against 21.5 GiB free and 5.4 GiB reserved as a floor. A ticket-local Chromium download of about 572 MiB was removed after verifying the same Chromium revision was installed in the managed browser cache and keeping the Node dependencies used by the active watcher. The build remains live and the managed collector is reclaiming eligible space.

## Rust edition at the Editor compile boundary

The 10:03 UTC compiler result for `0ef1f27f6f8c` reached the Layout Editor and stopped on one Add Page syntax error after 1,016 compiled units were reported. The Editor inherits Rust 2021 from the workspace. An earlier manually selected Rust 2024 syntax check accepted the let-chain that Cargo rejected. The Add Page and Canvas Drop publication path now uses a Rust 2021 conditional while preserving its addressed configuration mutation.

`layout-rust-edition-preflight.ts` resolves the Editor Cargo manifest and workspace edition, reads the pinned Rust channel from the input root, and invokes the managed formatter in parse-only mode on the plugin's main registration and routing sources. It rejects the sealed failing cut with the same diagnostic. The live single-file Rust 2021 parse passed. A managed retry of the original browser run is already taking a new immutable source cut. The latest cut still has to clear codegen, link, descriptor publication and Chromium acceptance.

The retry reported the relative Layout source as missing under the nested Hub path. The file exists in the source root, and the diagnostic path behavior is under separate regression work. The managed retry remains authoritative and should not be duplicated.

## Fifth immutable source cut

The existing managed run captured `56be01b39975` at 10:06 UTC. The complete SHA-256 source digest is `56be01b39975b1e46505645b00f80dfd1abcc645531d53ee878cdea282d0ba5b`. The new cut includes the Rust 2021 fix, the current context-menu and selection owners, the segmented Package asset scan and the manifest receipt code. Hash comparisons matched the live sources for these owners. The exact-cut edition preflight passed four Editor sources. The other preflights passed all 31 production source closures, all 28 cancellation signatures, the four scene call sites, the Panels Engine edge, four Store schema entries, and all 112 notice rows. The new Package dependency guard confirmed the JSON and export-source owners can see ZIP primitives with no reverse JSON dependency from primitives.

The scoped Cargo diagnostic resolver now handles the repository-relative Editor path in the genuinely failed cut without adding `🌎️hub/`. Its focused regression and seven surrounding tests passed. This fix corrects the driver on a subsequent invocation. The original managed process is already working on the fifth cut, so its live status and final publication receipt still control the Chromium queue.

[Cargo diagnostic regression](cargo-diagnostic-source-ownership.md)

## Supplemental interaction queue

The interaction gate now checks the three required source paths on the sealed artifact cut. The ordinary publication proof still compares each captured source digest with the build receipt and hashes the actual served inputs. This lets a later edit to an unrelated Editor function coexist with testing the verified interaction fix in the published snapshot. The source gate accepted `56be01b39975` and refused the earlier sealed cut that lacked the frame membership declaration.

The supplemental managed queue is active. It waits for the authoritative Layout build receipt and for the earlier browser queue to finish before serving the same exact artifact. Its plan has Editor selection and page-row routing, linked asset rendering, and placement of a linked asset through the Blueprint. The queues share no simultaneous browser listener. All three named driver plans passed validation. Chromium execution remains pending on publication.
