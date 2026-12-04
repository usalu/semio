# Repository-Wide End-to-End Verification

The scope includes all supported product workflows, plugins, platforms and shared repository operations. The workspace-scoped MCP read of `repo://goals` returned 202 entries. The ticket is associated with Running Framework as the closest umbrella goal. The product and plugin inventories cover additional goals and do not limit the active objective.

| Area | Evidence | Verification still required |
| --- | --- | --- |
| Repo build and test orchestration | [Infrastructure preflight](infra-verification.md), [Windows retirement identity](retirement-identity-verification.md), [Semio conformance](semio-conformance-verification.md), [external backend conformance](external-backend-conformance.md), [slice worker verification](slice-worker-verification.md). The sealed Semio CLI passed all 20 cases. The sealed external matrix reported 35 of 40 satisfied. Nx passed Windows adapter single-flight and cache settlement, and both Bazel cases that failed in the sealed run passed a focused native replay. | Verify adapter task progress, reproduce or resolve the two intermittent Bazel failures in the sealed command, diagnose the canonical slice worker exit, and exercise cross-platform orchestration. |
| Print | [Print verification](print-verification.md), [native Print attempt](native-print.md). Exhaustive chart, focused PDF and SQLite suites passed, and the pinned Tectonic compiler emitted the two-page Flyer. The native Print library compiled. The scientific gallery regression and two-content-page render passed after the viewport fix. [Print gallery render](print-gallery-first-pass.md) | Native companion tests and services, managed panel raster pass, full document and gallery compilation, and output publication. |
| Studio, Sketchpad, Assistant, Cloud and host integrations | [Product inventory](product-coverage.md), [headless watch implementation follow-up](os-run-watch-audit.md), [native watch and supervisor execution](studio-native-watch-exclusions.md). | Execute Studio watch with the actual runner and verify persisted outputs. Exercise the other user workflows in their real hosts, collect platform coverage, and verify recovery and persistence. [Windows runner inventory](studio-reader-windows-artifacts.md) |
| Hub I/O | [Hub I/O checks](hub-io-verification.md) | Actual server/browser sessions, real reverse proxy, each supported storage backend, and restore. |
| S and OS | [App and plugin inventory](app-coverage.md), [OS replication checks](os-replication-verification.md), [stdio composition](stdio-composition-execution.md), [drawing composition](drawing-composition-execution.md), [WFC editing and persistence](wfc-2d-execution.md), [WFC engine execution](wfc-engine-direct-execution.md), [FEM browser workflows](fem-expanded-workflows.md), [host attempts](non-fem-host-attempt.md). The FEM 2D and 3D local React editors solved and reopened edited Pack archives. Both exchanged stream-mux frames over actual WebSockets. The production WFC engine and native WFC 3D artifact adapter both matched three authored assignments and satisfied the graph rules and pins. Native tracker, UI contract and runtime suites passed 44, 45 and 17 tests respectively. Generation3D import format composition exercised glTF placement and OBJ and PLY topology. | Verify the WGPU renderer and remaining interactive host workflows. Current WFC 2D and 3D browser solve, role switching, and archive recovery passed with the exact staged component. Managed and native WFC publication and remaining editor operations are still in scope. [Follow-up execution](repository-resume-verification.md) |

Review current artifacts or rerun the owning checks before carrying earlier ticket results into this matrix. Compilation, fixture laws, and read-only inventory establish only the behaviors they exercise.

The December 2 continuation recorded [FEM end-to-end verification](fem-end-to-end.md) and [repository verification follow-up](repository-resume-verification.md). The latter tracks restored Windows disk headroom, Hub admission, WFC artifact attempts, and the Studio watch contract rerun separately from actual hosted outcomes.

The initial filesystem census found 34 authored feature files under OS, 574 under S, 124 under Print, and 190 under Repo. No feature files were found under Hub, which declares 119 project manifests and contains test entry points covered by the product audit. These counts locate evidence for later triage. Multiple scenarios can live in one file, and workflows can be authored outside Gherkin.

## December 3 acceptance evidence

The Windows FEM renderer acquired the real dependency-image lease and advanced into dependency validation. The FEM model owner entered Windows tool inventory. End-to-end Windows acceptance still needs the two fresh publications and the ordinary editor launches. Linux has sealed the full source snapshot and installed the pinned nightly. It is sealing the toolchain before its locked native FEM test. macOS and devcontainer execution are still open. [Windows renderer](fem-native-wgpu-route.md) [Linux route](cross-platform-verification.md)

The WFC work-grant build reached the final WebAssembly component crate. Its two browser checks now require the exact freshly linked component, served-core hashes, a physical solve and Finalize, and each variant's distinct editor and viewer evidence. The 2D engine replay independently derived four corridor expectations through the real TypeScript example and SQLite. A Rust compiler retry is using the retained procedural macro directories after the metadata trace identified the missing native `serde_derive` entry. Both hosted WFC solves and the native 2D engine result remain open. [WFC 2D](wfc-2d-execution.md) [WFC paid work](wfc-commit-fill-grant.md)

The native WFC 2D engine replay now passes all four repeated corridor cases. The original engine matched the solvable cases and panicked when asked to commit a contradictory board. The rebuilt engine returns a contradiction with no commit. The hosted editor runs remain open. [WFC runtime regression](wfc-headless-commit.md)

The Go repository executable now has one published owner in the full live graph. Its public build target orders entity generation and compiler execution through that owner. The production law and SQLite reference agree. The full graph also identifies 17 remaining errors and three warnings. The prototype build is running through the normal client target. [Go executable ownership](repo-go-executable-ownership.md)

The subsequent Energy, Remodel, and Stdio fixes reduced the full graph to 12 errors and three warnings. The remaining graph errors are 12 Cargo recipes pointing at the shared Hub Stdio preparation command. The two newly registered preparation owners still have normal execution pending. The diagnostic WGPU build stopped after a caller reached a missing frame-copy failure export. No new diagnostic renderer artifact was produced. [Stdio graph work](stdio-preparation-graph.md) [Renderer diagnosis](fem-wgpu-low-copy-audit.md)

The latest full live graph audit has zero errors and zero blockers across 4,147 targets. The shared Hub Stdio preparation now has an exact owner for its 161 outputs. Native codec refresh updates artifact definitions and delegates the shared catalogs to that owner. The normal preparation runs are active, along with the FEM and WFC acceptance paths. [Shared Stdio ownership](stdio-preparation-graph.md)

The producer input fixes removed all three graph warnings, and the production plugin pin checker passes against fresh recorded sources. The React FEM 2D host also passed the real Settings flow for dark appearance and German language, including both values after browser reload. The freshly issued WFC Wasm component was materialized for both browser variants, whose servers are running and checking core bytes. Linux FEM reached the real Cargo test compile. [Output ownership](generated-output-ownership.md) [Browser preferences](host-preferences-verification.md) [WFC publication](wfc-2d-execution.md)
## 3 December execution results at 09:04 CET

| Area | Executed evidence | Remaining coverage |
|---|---|---|
| WFC browser editors | 2D and 3D solve and Viewer in English and German passed with the exact emitted descriptor and served Wasm cores. Both also passed a physical Pin Slot, archive download, fresh browser file-picker import, and visible restoration. Independent validation passed for both rendered states and archives. [Solve and Viewer](wfc-2d-execution.md) [Archive replay](wfc-browser-archive.md) | The normal managed and native publication routes and the shared tool-run panel progress repair still need verification. |
| Linux FEM | Ordinary native planar and volumetric scheduler tests passed the receiving-projection and every-cancelled-frontier cases. [Cross-platform verification](cross-platform-verification.md) | Linux desktop graphics and the broader platform matrix. |
| Windows FEM | Managed descriptor compilation progressed to retained custody. The completed-file batch regression and typecheck passed and the ordinary managed retry is active. The native renderer is waiting for prior graph-generation reads. [Managed publication](fem-component-publication.md) [Native renderer](fem-native-wgpu-route.md) | Both issued artifacts, ordinary desktop launches and the two fresh receipt-bound browser runs. |
| Stdio | Registered packed-catalog preparation completed. The independent Python and SQLite validation matched all 35 native factory receipts to emitted definitions. A physical NTFS replay reproduced an exact timestamp-only relative-directory refusal, and the optional graph ledger passed its scoped retry test. [Preparation owners](stdio-preparation-graph.md) [Ledger evidence](graph-ledger-observation.md) | Ordinary semantic conversion and broad composition publication are both waiting behind the previous graph generation. |

## 3 December execution results at 10:43 CET

| Area | Executed evidence | Remaining coverage |
| --- | --- | --- |
| FEM browser fallback | Local HTTP isolation passed three tests and 24 assertions after two regressions reproduced use of upstream shim bytes. The local stage now installs the same patched Preview 2 browser shim used by normal package materialization and serves that stage's imports only when the component stage is complete. [Staging verification](wfc-staging-verification.md) | Verify all relative shim imports from a real materialized component, then run current 2D and 3D solve and edit through WGPU. Issued managed acceptance is separate. |
| FEM Windows ordinary renderer and guest | The verified native graph plan returned, scheduled its one stale target and entered source admission. The model publication remains live behind the shared dependency-image lease. [Native renderer](fem-native-wgpu-route.md) [Managed publication](fem-component-publication.md) | Observe native compiler dispatch and desktop frames, and verify a newly issued browser guest by exact executable hashes. |
| Tool-run panel | Real ordinary Cargo halted on a 268,394-byte source closure. The selected closure now passes at 257,435 bytes after separating private test source. The root-workspace Rust test is compiling its dependencies. The English and German final-panel assertions detect the old WFC guest's stale progress text. [Source admission](plugin-source-boundary.md) [WFC staging verification](wfc-staging-verification.md) | Execute the native child-row and tool-run regressions. Link the current WFC guest and use it in both browser variants. |
| Actor work receipts | The native wire regression reproduced the real copy refusal. The schema-validated neutral escrow journal now passes eight tests and 22 assertions, including the observed 5,772 physical bytes and 736 previously funded bytes. [Actor receipt evidence](📓️paid-child-projection-diagnostic.md) | Prove authentic guarded issuer and return handling, succession accounting and a physical browser replay. |

The current React 3D host recovered from the retired dependency-image failure and passed the real geometry and settle check against the exact historical FEM core. The 11 focused Vite freshness tests passed. Current issued WGPU coverage remains open. [Vite and geometry evidence](vite-dependency-image-freshness.md)

The fresh React 2D and 3D paths passed recovery and geometry respectively against the exact historical FEM component. Four native child-row laws passed after correcting the source closure. The ordinary WFC panel companion is running. [Staging evidence](wfc-staging-verification.md) [Native source boundaries](plugin-source-boundary.md)

## 3 December execution results at 14:31 CET

The WFC 3D solve and renderer handoff repair passed four fresh Chromium contexts in each locale. Two contexts per locale exercised the exact channel route that previously awaited unrelated input. The WFC 2D visible solve and Viewer role sequence also passed against the final renderer and the same exact staged Wasm. Ordinary WFC 3D solve and Viewer also passed. Both post-repair archive replays restored the edited pin in a fresh browser, with independent verification of the bytes and result. [WFC verification](wfc-staging-verification.md)

The managed FEM producer entered Cargo workspace selection after the exact XML source-limit repair. The current local FEM build is still compiling. The ordinary WGPU renderer retry is capturing its source, and the Linux graph-publication suite is retrying dependency preparation under the correct root source scope. Current managed components, ordinary renderer frames and Linux graph-rollback assertions are pending. [FEM publication](fem-component-publication.md) [Linux verification](cross-platform-verification.md)

The managed FEM rerun rejected an isolated per-unit exception because its real component path uses the original policy. The XML owner reorganized the snapshot facets under the existing snapshot crate. Both closures now pass the actual selector at the original bounds. A fresh ordinary producer is active in source admission. The native Windows renderer completed its 177,278-file source capture and entered graph inventory. The Linux dependency owner reached replay of staged inputs. WFC cancellation via the physical toolbar or keyboard remains unverified because both short 3D examples finalized before the probes observed an abort. [Managed build](fem-component-publication.md) [WFC cancellation](wfc-staging-verification.md)

## 3 December execution results at 16:15 CET

- The Windows native renderer verified its graph again after a shared-tree invalidation. The native compiler step still waits for additional capacity. Managed FEM passed all 877 source units, reused three fleet units and reports additional admitted work. No current FEM receipt or browser replay is complete.
- The Linux Source rollback law passed 39 assertions. The physical transaction exposed a live checkout lease selection, which the fence refused. The test now runs with private machine state and the retained Nx fixture owns its captured runtime. The focused real selected-source rollback reached physical storage boot recovery on this attempt.
- The isolated Tool Runs Cargo request is compiling on the warm Windows lane. Ordinary Grid 3D, Bitmap and Grid 2D test-file requests all stopped before compilation on source identity changes. Four exact follow-up assertions are queued behind the existing owner and reject empty success.
- The ordinary S and standalone XLSX hosts remain live in graph preparation. The controlled file-scope suite passed 41 tests. Authentic repeat XLSX reopen acceptance still waits for the S host.

[Linux evidence](cross-platform-verification.md) [WFC evidence](wfc-staging-verification.md) [XLSX reopen evidence](kept-file-reopen.md)

The current Linux physical graph rollback assertions passed again. Clean fixture retirement hit the fixed cleanup deadline and is rerunning with the test receiver's load-aware cleanup budget. The Windows managed FEM run rebuilt and installed the source-proved scheduler containing the named-pipe repair, reached an eight-core plan, and still needs verified compiler dispatch and a fresh issued browser package. The stock-browser watcher rearmed after its earlier publication window expired. A new release Hub workbook matrix is queued in the ordinary graph service. [Linux evidence](cross-platform-verification.md) [FEM publication](fem-component-publication.md) [Hub I/O](hub-io-verification.md)

The managed Windows scheduler passed its queued-grant regression with the repaired binary and the real FEM publisher reached 28 compiled units. Eight exact wrapper processes reached the live broker and are waiting on host memory admission. The Windows test-file declaration for the protocol is now active. The coordinator Next dependency pin and patch are aligned at 15.5.28, and the managed dependency refresh is preparing its installed-config evidence. A dynamic graph-slice queue repair passed its two focused Windows laws. Its Linux resident suite is running through the declared test-file path. [FEM](fem-component-publication.md) [Coordinator](actor-generated-source-and-coordinator-types.md) [Graph workers](slice-worker-verification.md)

The final graph-queue suite passed on the declared Linux path with 110 assertions, and the final TypeScript source passed Windows typecheck. The coordinator application project also passed typecheck after pinning Next. Fleet readiness reported zero ready workers, thirteen working through bootstrap and two with stale readiness. Linux coverage continues on the local WSL lane and macOS execution remains unverified. [Graph workers](slice-worker-verification.md) [Coordinator](actor-generated-source-and-coordinator-types.md)

The focused graph transaction law passed its selected-source rollback and physical teardown on Linux and Windows. The Windows run exposed an attempt to delete the process current directory, which the retirement path now leaves before deletion. The full graph file is active under its declared runner on both hosts. The latest managed FEM count is 59 compiled and 11 reused, with receipt issuance still pending. Native Tool Runs reached the test crate, where a stale test-only media re-export failed compilation. The repair preserves the feature-owned media API and the exact native test is being rerun with the warm target. [Graph and platform verification](cross-platform-verification.md) [FEM](fem-component-publication.md)

The full declared Windows graph-publication suite passed seven tests with 130 assertions and a clean exit. The declared Linux suite is running on its native ext4 fixture volume. Managed FEM remains queued at host memory admission, and the coordinator dependency refresh and native Tool Runs checks remain open. [Graph and platform verification](cross-platform-verification.md) [FEM](fem-component-publication.md)

The full graph-publication suite now has clean Windows and Linux declared-suite passes, seven tests and 130 assertions on each host. Linux passed after moving only the disposable physical fixtures onto the native ext4 volume. Managed FEM receipt issuance and stock-browser acceptance remain open. [Graph and platform verification](cross-platform-verification.md)

## Current application acceptance evidence

| Area | Verified | Remaining |
| --- | --- | --- |
| FEM | The full current Windows FEM JavaScript selection passed 116 tests across Vitest and Bun, including both SQLite snapshot owners. The managed Rust compiler reached the final component and the direct build reached the Hub 2D Viewer. [Publication](fem-component-publication.md) | Fresh managed receipt, direct artifact identity, 2D and 3D browser replay, native renderer receipt and interactive frame verification. |
| S plugin composition | 75 Bun and 43 mounted Node tests passed after correcting stale Raster IDs and React identity in the GIS mount. The selected Rust content hash matched the independent corpus. [Application evidence](app-coverage.md) | Real browser workflows for the represented plugin families. The native-artifact-only glTF test skipped, and its producer has a separate live run. [glTF verification](generation3d-native-export-artifacts.md) |
| Studio | Six Windows Studio contract tests passed with 45 assertions. [Windows runner evidence](studio-reader-windows-artifacts.md) | Build and run the actual OS executable, then verify a change and its persisted workflow output through the real watcher. |
| Coordinator | The current installed dependency marker and patched private Next configuration writer were checked. Five declared builder admission tests and the application typecheck passed. [Coordinator evidence](actor-generated-source-and-coordinator-types.md) | Full production compilation and runtime on the ordinary project target. |

The native WFC tests passed their earlier lockfile gate and reached real Grid3D dependency compilation. Offline full resolution reconciled the three artifact workspace lockfiles without changing package versions. The target assertions and fresh browser acceptance remain open.

The managed FEM model now has a new issued receipt. The local React bundle of the same linked component passed both Chromium scopes, including 2D failure and Undo, 3D deformation geometry, and five 3D authoring scenarios. Registered browser delivery and receipt-bound WGPU acceptance are active. [FEM evidence](fem-component-publication.md)

## Ordinal history verification

Note and Presentation passed the neutral registration fixture with four assertions through its standalone Bun entry point. The fixture is registered in the normal S plugin-composition target. The two native round trips and browser replay remain pending. [Codec evidence](fem-progress-and-development-speed.md#note-and-presentation-ordinal-history)

## Current composition suite on the native Bun launcher

The exact 11-file Bun portion of the declared plugin-composition target completed with 90 passes, one skip, zero failures, and 166,230 assertions. It includes every earlier composition file and all 15 new tagged and ordinal fixture cases. The native glTF export oracle remains skipped until its separate producer writes the two export artifacts. The registered project itself moved through capacity admission into the graph service and is still active. Its browser-mounted Vitest portion has yet to run on this invocation. Evidence is `🗑️generated/plugin-composition-history-native-bun.log`.

## Composition suite with raw Pack history fixtures

The declared 12-file Bun portion completed with 93 passes, one skip, zero failures, and 166,236 assertions. That adds three raw Pack registrations to the preceding exact 11-file result. The glTF oracle still awaits the native export producer. The ordinary project target remains in the graph service. Evidence is `🗑️generated/plugin-composition-all-history-wires-native-bun.log`.

## Grid 3D native renderer caller repair

The prior native Grid 3D editor test run reached rustc and failed on eight compile diagnostics. The fill completion catalog referenced LocalizedLabel outside its import scope. Seven renderer test calls also omitted the required explicit locale after the render signatures changed. The catalog now uses the same qualified locale label constructor as its surrounding definitions, and the affected grid, editor preview and viewer preview calls explicitly request English for their test cases. The scoped diff check passed. The full Grid 3D editor library rerun is tracked in the generated transcript native-wfc-grid3d-explicit-locale.log.

## WFC renderer test closure

Grid 3D initially stopped at a stale workspace lock. Cargo resolved the existing workspace offline and added two newly referenced local framework packages. Inspection of the lock delta found local package edges and Cargo ordering changes, with no new external package. The full Grid 3D editor test then entered native compilation using the existing warm target lane. Its current transcript is native-wfc-grid3d-live-resolved.log.

Source audit found the same explicit locale mismatch in three Grid 2D and seven Bitmap test calls. Their tests now supply the English test locale explicitly. The WFC source and lock whitespace check passed. The two native workspace runs use the same warm lane and their own transcripts, native-wfc-grid2d-explicit-locale.log and native-wfc-bitmap-explicit-locale.log. Runtime verdicts remain pending.

## WFC public package behavior

The five source suites for Grid 2D, Grid 3D and Bitmap ran 62 tests. Sixty-one passed. The independent Bitmap package self-reference probe failed because the package had no dist binding. The assertion now drains and reports subprocess stderr, making the module resolver failure visible. The direct script expects the repository-owned provider designation, so the build was submitted through the registered @semio-tech/wfc-bitmap:build target. The runner binds the generated files only after validated package publication. The waiting probe requires both JavaScript and declaration entries before invoking the same independent runtime check.

FEM 2D source snapshot admission reached 178,579 inputs and completed in 692 seconds. The native Cargo owner has entered loading. The managed browser build reached the Descriptor Emitter artifact after completing the shared runtime readiness phase. The Grid 3D Rust process advanced through additional framework crates, and the Grid 2D invocation is waiting on the same warm Cargo target directory. These were live job observations and do not establish execution verdicts.

## Locked native FEM workspace preflight

The FEM 2D workspace failed the Windows-target locked offline Cargo metadata preflight. Cargo resolved the existing lock offline, adding semio-framework-replication-retained-span and semio-plugin-decl-child-row as local framework packages. The before/after comparison found all 129 external package names, versions, sources and checksums identical. Locked offline metadata then succeeded in both FEM workspaces and contained each exact mutation library in the resolved graph. The 2D graph contained 31 workspace members and 833 resolved nodes. The 3D graph contained 30 workspace members and 786 resolved nodes.

The older managed 2D test ended at the scheduler, which lost its runner after source capture. Its frozen lock lacked the same local dependencies. The post-reconciliation 2D mutation library run uses the repository's native Cargo tool and the warm shared target lane. It has reached the artifact lock queue and is logged as native-fem2d-resolved-warm-lane.log. Managed 3D remains live. The managed browser iteration is in the Descriptor Emitter's native build. No new mutation or History runtime verdict is asserted.

## Current FEM preview verification

Both React previews serve the measured core SHA-256 e203de3cbb9ae6f7fef6d15a0870fc759e21091540d8709d76fa94bc2fcb1ccc. This is the existing preview component. The replacement component containing the FEM 3D axis projection repair has yet to complete the build and browser History checks.

| Workflow | Current evidence |
| --- | --- |
| FEM 2D History | All 13 browser verdicts passed, including repeated named alternative switching. [History evidence](fem-component-publication.md) |
| FEM 2D camera | Wheel zoom and Focus changed the Model camera and its pixels. The separate Results pose was preserved. [Camera evidence](fem-camera-verification.md) |
| FEM 2D and 3D edited archive replacement | Exact coordinates and entity rosters restored in a successor instance in both dimensions, with settled analysis and no fatal browser errors. [Archive evidence](fem-edited-archive-cleanup.md) |
| FEM 3D model editing | Five browser checks for support, solid, pressure, combination and member section assignment passed. [Edit evidence](fem-expanded-workflows.md) |
| FEM 3D display refresh | Actual displacement scaled as expected. The guest trace observed no new solve for the scale edit and one new solve for the modal-count change. [Geometry and job evidence](fem-3d-deformation-geometry.md) |
| Cargo resolver | Locked offline metadata passed for Hub Wasm, native FEM 3D and WFC Grid3D after the shared decoder edge repair. [Resolver evidence](mesh-decoder-resolver-locks.md) |
| FEM 2D and 3D solve failure and Undo | Removing all supports published a terminal analysis failure in both previews. One Undo restored all four 2D and all eight 3D supports and settled analysis. The 2D support identities and fields matched the original roster. [Recovery evidence](fem-expanded-workflows.md) |
| FEM 2D and 3D Selection, History and Clipboard | 47 passed verdicts including startup, one 3D lasso skip, zero failures. Both served cores were verified before and after. [Editor evidence](fem-clipboard-verification.md) |
| FEM 2D and 3D Viewer | Both full Viewer browser suites passed after preventing the read-only 3D pane from inheriting editor selection. 3D Editor click and marquee checks passed after the repair. [Viewer camera evidence](fem-camera-verification.md) |
| FEM 2D and 3D file I/O, language and Settings | All 14 browser verdicts passed. Both editors refused malformed imports without changing model counts, reopened a valid archive, switched language and restored the theme. [Workflow evidence](fem-expanded-workflows.md) |

## Current verification

The first replacement FEM component restored 3D History acceptance. All eight real browser verdicts passed with zero uncaught page errors and zero hard faults, with matching served core hashes before and after the replay. The current FEM 2D and 3D previews continue to expose their earlier browser core. [Component and Results evidence](fem-results-source-return.md)

The Results return check reproduced a 2D view that remained Pending and a 3D view that relabeled the prior case's geometry. The source now requests a redraw for a reused analysis and verifies the mounted result source in 3D. A new component build has passed the corrected Hub lock and is compiling. The WFC browser rebuild follows it on the same cache, and each watcher requires a fresh artifact.

Further sequential inspection checks are running concurrently in both dimensions. The broad Hub backup/restore restart passed graph service admission and is capturing sources. The prior graph failure reported a removed source import; that import no longer exists in the live consumer. The new attempt has yet to reach the Hub drill itself.

### Managed Note and Print follow-up

The previous canonical Note launch stopped at descriptor-emitter preparation after a concurrent source edit. A fresh canonical launch and its own browser watcher are running. The current child transport passed the real status-75 and independent-integrity cases under Windows compiler custody. Note's browser replay now also gates on matching managed receipt and all served component cores before and after the edit/undo/redo/archive round trip. The older issued FEM publication passed that byte-binding check independently; the new Note publication is still pending. [Note evidence](note-browser-and-contracts.md)

The fresh graph-owned Flyer-only target has started with cache restoration disabled. It schedules only its font, Tectonic, TeX and generation prerequisites before the selected document. The previously rendered Flyer provides PDF evidence but not a managed publication receipt, so the new target must still reach publication. The declared Hub backup/restore run is past owner census and is executing its graph closure proof; no restore round has finished.

### Watch supervision and cross-platform lease status

Studio watch now reports an OS runner that exits before cancellation, including exit status zero, and drains its watcher peer. The process-level regression sends the actual framed ready event and waits for both owned children to exit. The focused supervisor suite passed six tests. The native Studio workflow runner remains outside that fixture. [Studio evidence](studio-watch-clean-runner-exit.md)

The same four process lifecycle and queue-report tests passed through registered Repo and Bun on Windows and Ubuntu WSL. The Linux proof used a private read-only mount of the current checkout. The managed FEM receipt and all three existing cores matched the served bytes at both managed browser origins, with no change to the publication. Those origins still expose the previous guest. [Platform evidence](cross-platform-verification.md)

### Current retained browser and restored-source evidence

The same verified retained FEM guest now has both 2D and 3D sequential support deletion and recovery through Chromium. In 2D, independently validated exact support and Results controls returned after four Undo actions. In 3D, eight deletes produced a terminal analysis failure and eight Undo actions restored the model and a settled current case. That guest also passed settled Results source changes, 3D deformation geometry, property editing and section reselection. The new isolated FEM build has reached its Hub app crates and has a fresh-byte browser gate in place. The managed WebGPU proof remains open. [2D recovery](fem-2d-io-recovery.md) [3D recovery](fem-3d-queued-analysis-trace.md) [Browser evidence](fem-browser-window-example-and-runtime.md)

The managed Flyer command planned and verified five tasks. After source-snapshot reclamation it refused a missing jobserver module. The exact tracked module was restored, its production import resolved, and the Linux FIFO and Windows fallback checks passed. The managed retry has verified its file-membership inventory and is reading owners. The dark gallery passed production PDF compaction with independent four-page geometry and text verification. Fresh managed PDF publication remains open. [Flyer](print-verification.md) [Gallery](print-gallery-first-pass.md)

The retained native Repo executable completed clean MCP reads of both goals and tickets. The second probe completed in about 18 seconds after an earlier 30-second observation timeout. This verifies the retained binary and distinct resource query behavior. The current installed image still needs its own proof. [Repo resource workflow](repo-native-resource-workflow.md)

The current installed Repo CLI discovered 36 registered tools and executed its pinned Bun 1.4.2 runtime. This records the actual discovery-to-launch route on this machine. [Installed tool discovery](repo-tool-discovery-2026-12-04.md)

The React FEM 2D and 3D editors passed keyboard-only language switching after the shared Select began assigning focus when its listbox becomes visible. The registered Select harness passed all 16 cases. This uses the fixed React host with the retained FEM component. [Keyboard language verification](fem-keyboard-language.md)

FEM 2D and 3D passed touch-driven phone Settings and language switching, panel close, a tablet viewport, and desktop Demo result restoration in Chromium. A shared shell chrome band fix resolved the original touch hit conflict. The Layout suite passed 16 tests. [Responsive browser verification](fem-responsive-devices.md)

The current Puzzle 3D renderer mesh-upload suite passed all 11 tests for paging, reconstruction, residency and queue behavior. A guest-backed mounted browser workflow remains separate. [Puzzle renderer verification](puzzle-mesh-upload-verification.md)

The direct dark Flyer passed both compiler passes, its real panel worker, and independent PDF and pixel verification. The managed Flyer pair remains open after the replica-source recurrence. [Dark Flyer](print-dark-flyer-native.md) [Replica evidence](print-offload-replica-tombstones.md)

Current FEM browser checks verified the 2D mesh-capacity refusal and pointer-cancel selection, the 3D unknown material refusal, and both editors retaining an edit when reload is cancelled. Confirmed discard restored Demo and accepted a subsequent edit in each dimension. [Refusals and cancellation](fem-browser-refusals-and-cancellation.md) [Reload guard](fem-reload-persistence-boundary.md)

A stricter physical FEM 2D transform replay reached actual SVG mouse capture and preview. Cancelling preserved the exact selected node coordinates and removed the temporary overlay. A subsequent ordinary release moved the node and settled analysis. [Cancellation evidence](fem-browser-refusals-and-cancellation.md)

Fresh FEM Wasm linked successfully and passed its exact-byte local browser gates for the 2D palette and support failure/Undo recovery. The 3D browser measured the correct deformation vector while Model geometry stayed fixed. Managed publication and native graphics acceptance are open. [Fresh direct component](fem-fresh-direct-component.md)

The shared 3D gumball now separates cancellation from release and restores the original target. World3D consumes the native stream abort or restores a local preview. The current FEM 3D Chromium replay observed transient streamed coordinates return to the exact original node pose after cancellation. [3D cancellation](fem3d-gumball-cancellation.md)

The fresh direct FEM watcher exited zero, completing its exact-byte React gates in both dimensions. The new persistent dev routes passed editor boot in Chromium. The same fresh Wasm core passed the physical 3D gumball abort and ordinary release. World3D hover-only drag and CAD cancellation regressions passed their focused suites. [Fresh local FEM](fem-fresh-direct-component.md) [3D cancellation](fem3d-gumball-cancellation.md)

Both fresh FEM dev editors passed an edited-archive download and file-picker round trip. A separate fresh 3D browser replay removed all eight supports, observed terminal analysis failure, then restored support and a solved Dead Load case through eight Undo operations. [Fresh archive and recovery evidence](fem-fresh-archive-and-recovery.md)

The scheduler invocation callback and stale-implementation declaration now match their runtime contracts. A scoped typecheck removed the two scheduler diagnostics, and three runtime tests passed with an independent SQLite reference for the invocation cases. Separate agents verified the SDK caller authority, CLI revision and sidecar declarations. [Scheduler verification](nested-scheduler-type-contracts.md) [SDK verification](sdk-acquisition-authority.md) [CLI and sidecar verification](actor-cli-sidecar-type-repair.md)

The preflight and nested checkout type repairs removed their three strict diagnostics. Nine focused runtime tests passed. Two resident planning interface errors remain in that specific full import closure. [Preflight and checkout verification](preflight-and-checkout-types.md)

The integrated preflight typecheck now passes. The resident handover suite passed all seven tests with 44 assertions, including a real socket reconnect. Cargo provenance progress has its own aggregate phase and the physical deadline fixture still passed all 81 assertions. [Resident plan verification](resident-plan-contract-report.md) [Provenance progress verification](fem-provenance-progress.md)

Both fresh local FEM editor-to-viewer round trips preserved the edited coordinates and restored the Editor. The fresh FEM 2D authoring runner passed omitted and explicit mesh sizes, capacity refusal, and bar creation. The Windows native managed owner sealed its 178,942-file source snapshot and entered graph planning. [Fresh local FEM](fem-fresh-direct-component.md) [2D authoring](fem2d-region-default.md) [Native renderer](fem-native-wgpu-route.md)

The declared product-independent Actor strict TypeScript inputs passed after the fixture moves. Its installed Vitest runner, pointed at the authored configuration, also passed all 120 tests in 13 files. The separate Bun stage passed 16 tests with one platform-specific skip. This verifies the TypeScript stages; the native guest-contract retry is separate. [Actor fixture ownership and verification](actor-fixture-ownership.md)

Fresh FEM 2D and 3D both passed the keyboard-only language flow. The renderer refresh fixture and admission fix passed all nine focused tests, and the normal Windows native WGPU owner restarted. [Keyboard evidence](fem-keyboard-language.md) [Native renderer](fem-native-wgpu-route.md)

The warm native guest-contract rerun improved from 16 to 20 passes out of 22. All resident-output checks and ordinary bootstrap passed. The two remaining admission failures are under active repair. [Native acceptance evidence](guarded-source-acceptance-boundary.md)

The separate fresh Rooms 16 browser run passed with its raw component, descriptor and all three served core hashes checked. Aborting a running solve reported Aborted, nothing was changed, and the 640 × 662 output changed by zero pixels. Starting again reached Finalized · Complete (10/10), changed 26,228 output pixels and reported no console or page errors. The byte-verified runner exited zero on port 6292. [WFC replay](wfc-staging-verification.md)

The latest one-job native guest-contract rebuild ran 22 tests and reported 21 passes. Guarded acknowledgement now preserves its selected delivery mode and passes actual admission and cleanup. The single remaining publisher fault case reaches a different refusal: its birth chain requires its origin committed in the same chain, and the call recorded zero physical spend and work. The original effect and cause assertions remain intact while the producer sequence is diagnosed. [Native acceptance evidence](guarded-source-acceptance-boundary.md)

The current WFC Grid 3D Blocks browser replay finalized at 47 of 47 cells, matched all unique cell IDs to the independent SQLite oracle, and completed the Viewer–Editor round trip without Escape. The exact compiled raw component and served core hashes were verified. The renderer host now delivers the asynchronous commit through its existing unsolicited effect lane, and its scoped TypeScript check passed. [Grid 3D command and evidence](wfc-grid3d-empty-preview-investigation.md)

A stronger check of the same Grid 3D Blocks replay also confirmed the nonuniform geometry and pinned tile, then found ten vertical pairs inconsistent with the authored rule list. Both Rust solve paths shared an axis mapping that sent Top and Bottom to Z. The corrected mapping is under native and fresh WebAssembly verification. The browser watcher now requires the SQLite adjacency result in addition to the prior rendering checks and refuses the previous raw component digest. [Grid 3D rule evidence](wfc-grid3d-empty-preview-investigation.md)

The scheduler now avoids re-reading its checkpoint during an already-exclusive transaction. The full current Windows 16-client soak passed its fairness threshold, deduplication, ticket conservation, bounded journal and drained lock queue after 43 scoped scheduler cases passed. Earlier mixed runs were intermittent. The registered Ubuntu 24.04 WSL core and lock queue rerun passed all 42 tests and 389 assertions. [Scheduler verification](scheduler-saturation-current.md)

FEM 3D currently has a verified host refresh regression. A byte-verified Support Tx replay produced the validated generation 2 Results patch while the visible window remained queued. The active renderer fix now records the job-completion crossing so a refresh that cached older window bodies cannot cover the completion. The new focused assertion reproduced the missing generation bump. Fresh browser acceptance remains open. The ordinary FEM 2D History seed completed both real Add Region operations and entered the History steps in a browser context started before the job-completion change. [FEM browser evidence](fem-fresh-direct-component.md)

The current focused FEM 3D Support Tx browser replay passed after the terminal-ingress fix. The terminal notification owed a new full refresh even while an earlier full pass remained in its section stage. The following dispatch reached visible Case: dead, and the 26 focused tests and strict renderer typecheck passed. The uninstrumented four-case run remains active. Before this renderer change, the byte-verified 2D context completed both seed mutations and passed its History name draft, replay to ready and overwrite steps. The remaining History steps are still running. [Fresh FEM evidence](fem-fresh-direct-component.md)

All four uninstrumented FEM 3D edit cases now pass on the same hash-verified development guest with the terminal-ingress renderer fix. A broader renderer verification passed 101 tests across five Vitest suites. The initial combined command also attempted to load the Bun-only settlement suite under Vitest and rejected that suite before executing it. The correct Bun command then passed all 23 of its tests and 56 assertions, including the independent JSON Schema validator. The repeat Vitest configuration now lists only its five supported suites. [Fresh FEM evidence](fem-fresh-direct-component.md)

The current receipt-bound FEM 2D History replay passed all 13 English verdicts. It created two actual Regions, proved both draft name edits and replay, overwrote the original, created the named alternative, then switched to Main line and back while checking the projected names. There were no uncaught page errors or hard guest faults. A fresh 3D History replay is running against the same independently identified guest family and current renderer. [FEM 2D evidence](fem2d-fresh-history-seed-diagnosis.md)

Current FEM React History is verified in both dimensions on the exact byte-matched development core. The 2D scenario passed 13 English verdicts and the 3D scenario passed eight, with named alternative activation and a full round trip in both. The managed descriptor iteration independently expired before fresh publication. Native WGPU and the remaining cross-product acceptance obligations stay open. [FEM acceptance](fem-fresh-direct-component.md)

The managed Flyer worker exited cleanly before replying after the fleet exchange fell back to a local graph read. Bounded recovery now covers a missing terminal reply. All 11 restart tests passed. Managed TeX preparation and canonical Flyer publication remain open. [Slice reply recovery](managed-flyer-slice-reply.md)

Windows graph-worker process discovery now uses the repository's native kernel snapshot, with a CIM fallback. The orphan suite passed all five tests, and a physical Bun child probe verified bounded retry, graph-file delivery and clean child exit. [Windows process inventory](slice-windows-process-inventory.md) [Physical graph reply recovery](slice-process-retry-verification.md)

The strengthened WFC Grid 3D acceptance oracle rejects duplicated, missing and unknown cells before checking geometry. The red control still exposes the 10 illegal vertical adjacencies in the earlier staged component. The current replacement build and browser evidence remain pending. [Grid 3D roster verification](wfc-grid3d-roster-verification.md)

The native Ubuntu 24.04 WSL graph recovery replay used a real child and file-based IPC. It verified a clean exit with no reply, a successful replacement reply, bounded exhaustion, all five child exits and reservation releases, and spool removal. [Linux slice recovery](linux-slice-recovery-2026-12-04.md)

The current local FEM 3D editor passed all six Results controls on its hash-verified core. It switched between Modal and Buckling, returned to Modal, selected mode index 2, and read back both requested mode counts with settled captions. Full numerical enumeration and native WGPU remain outside this check. [Current FEM 3D Results](fem3d-current-results-modes.md)

The same native Ubuntu setup passed the 11 restart tests with 53 assertions and the four applicable orphan tests with 12 assertions. Only the Windows CIM comparison was skipped on Ubuntu. [Linux suite evidence](linux-slice-recovery-2026-12-04.md)

The current FEM 3D browser replay enumerated all four modal indices and reached distinct settled frequencies. A fresh run independently enumerated both buckling indices with distinct factors. Reducing the modal count from four to two while mode four was selected retained the stale display and produced fatal refresh errors tagged fem3d.results-mode-missing. The earlier six-control pass did not exercise this transition. [Mode enumeration and reduction regression](fem3d-current-results-modes.md)

The mode-count reduction regression now has a shared 2D and 3D window-index projection and an independent SQLite fixture check. A fresh browser component build and exact-core modal and buckling regression replay are queued. [Count reduction](fem-result-index-bounds-2026-12-04.md)

The native WGPU owner has moved into owner inventory scanning with its actual graph slice. The fresh FEM browser build and independent native WFC, actor and SQLite owners are still compiling. [Native graph milestones](native-graph-generation-54500.md) [FEM replay gate](fem-result-index-bounds-2026-12-04.md)

The Pinned Windows Rust source witnesses independently passed all five FEM mode projection cases and all six WFC world-axis directions. The normal native SQLite isolate-and-reopen test passed. The isolated final-link suite found a child-dispatch fixture bug, which is repaired and being replayed against the corrected final unit. The managed descriptor request and prerequisite suites now pass 27 tests and 247 assertions together. Fresh browser, native renderer, and managed Hub restore acceptance are separate current gates. [FEM](fem-result-index-bounds-2026-12-04.md) [WFC](wfc-grid3d-empty-preview-investigation.md) [SQLite](sqlite-staging-integrity-2026-12-04.md) [Descriptor](descriptor-completion-evidence.md)

The current native SQLite final unit passed nine tests, including the uncaught child crash and connection-local stage isolation across reopen. The result uses the current Cargo capture linked with pinned LLVM and a source hash matching the live worktree. The ordinary full MSVC run and Hub-managed backup/restore remain open. [SQLite native evidence](sqlite-repaired-native-capture.md)

The ordinary Windows MSVC SQLite adapter suite also finished with all nine tests passing, corroborating the isolated LLVM result. The ordinary managed Hub restore still has to exercise the complete host, storage, archive, reboot, and next-edit path. [SQLite native verification](sqlite-staging-integrity-2026-12-04.md)

The Hub backup/restore listing check now requires an exact authoritative directory row and HTTP 200. Its red and green fixture and the Local Hub Host suite establish 32 passing focused tests. The managed round must still pass using real original and restored Hub processes. [Hub backup/restore listing](hub-backup-restore-listing-verification.md)
