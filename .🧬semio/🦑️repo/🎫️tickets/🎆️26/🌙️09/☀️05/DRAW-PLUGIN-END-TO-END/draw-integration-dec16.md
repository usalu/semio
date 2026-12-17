# Draw integration on December 16

The Draw editor opened the Demo document and displayed the shell, but the Canvas viewport stayed empty. The browser test timed out before its first step. Guest tracing showed successful Draw canvas patches and a viewport response with a `canvas-2d` component. The shell still dispatched an authored `BuiltNode` into a state field whose renderer expected a document-store head, so the viewport always mounted the pending store.

The refresh now publishes local window bodies into their own stores before dispatching store heads. The window state keeps its identity for body-only updates. An omitted body retains an existing head. Primary and extra windows are keyed by instance ID, and the placeholder store has its own cache key. The window fixture covers the published roots, retention, and targeted notifications.

## Browser and descriptor verification

| Check | Result |
|---|---|
| React activation using the existing Draw prototype publication | The local server verified the component against its sources and activation receipt. |
| English browser acceptance | 13 of 13 steps passed. No browser errors. |
| German browser acceptance | 13 of 13 steps passed. No browser errors. |
| Draw registry descriptor gate | 1 of 1 owner descriptor pairs verified, with zero errors. |
| Independent PDF oracle | 5 of 5 cases passed. |
| React window store regression and fault suite | 16 of 16 tests passed across both files using the registered Vitest runner. |

The browser journeys covered the mounted canvas, panel contents, open blank and Demo documents, copy, paste, cut, folder attachment, rectangle creation, undo, redo, persistence, PDF export and reload. Both locales rendered 63,513 matching pixels at boot. After reload, each exported PDF raster had the same SHA-256 digest as the edited PDF raster (`4e60106320a2c5da3377be96d1116715fae93ac8db405489cff5ada1a2550734`).

## Build and package verification

The canonical playground command reached component preparation and captured its source snapshot. It refused the running admission broker because the selected scheduler manifest declared a different protocol. The local browser run used the already-activated prototype component on port 16064 and the current React host source. Fresh native compilation reached the cold dependency graph through the registered local Cargo fallback. The host memory warden terminated the run before tests.

The last reported repo reinstall had stopped at the Go tool-spawn scanner because it constructed a `Spawn` with a borrowed string where the wire structure now requires a `Cow<str>`. The scanner now uses the same conversion as the other language scanners. Reinstall and native reruns are still subject to the live repository tool promotion.

Additional verification is recorded in [the TypeScript audit](./draw-typescript-test-audit-dec16.md), [the native audit](./rust-native-audit-dec16.md) and [the component audit](./component-route-check-dec16.md).

## Host recovery

`repo doctor --fix --only=storage` reattached the leases image at its declared mount point. The next launch reached the development partition and refused its `noowners` mount. The mounted image is the recorded `.cache/b/s/fixed.dmg`, as verified through the registered disk image utility. The registered `diskutil enableOwnership` action requires root and left the volume unchanged. Tool promotion separately reports missing exports in the active shared fleet work.

The registered non-forced detach succeeded after checking the exact image and observing no open users or lease holders. The installed storage doctor did not recognize the detached development partition. The fixed-image repair now takes the exclusive image lease, preserves recognized bare mount markers, and verifies the recorded backing and ownership after attachment. The local `repair s` command exited successfully and the mount table confirmed ownership enabled.

After the fleet repair and restoration of the idle admission contract, the installer promoted fresh tool snapshots and reached Rust compilation. It found that the native schema matcher's metadata field still used the key-frame settlement enum. The field now uses the metadata driver's settlement enum. The idle admission fixture passed all five tests, including 32 cases checked against the Python oracle and Rust vectors.

## Remaining package selections

The publication-authority audit passed, including 69 field-patch cases checked with Ajv and a React Scheduler yield/resume comparison. The five test files after the PDF batch produced 85 successful tests and one failure. The SVG 1.1 fixture now reads the link in the XLink namespace and checks both the decoded PNG and rendered SVG pixels. All 10 SVG writer tests pass in the focused rerun. The prior full package process had exited at the PDF renderer under SIGKILL, although the standalone PDF selection passed.

A targeted TypeScript compilation of the renderer's window publication and its imports passed after correcting the fixture activity, restoring the missing input presentation declaration to the generated UI contract, and repairing related shell typing. The UI projection tests passed all four cases, and the window regression rerun passed all 16 cases.

## Port 6064 verification

The canonical React dev instance served Draw on port 6064 after the development state child remounted. Its device number changed from 16777279 to 16777280 on the same boot, and the data directory retained inode 20. The original backing file and receipt remained intact. The persistent-state opener now verifies the same committed remount evidence for this case. The remount suite passed 5 tests with 45 assertions.

The server verified the identity of the staged component against its activation receipt. A separate strict preparation compared the receipt to the current source tree and reported 22 changed host and guest inputs. The Viewer journey passed in English and German on port 6064, including opening Viewer, zooming and returning to Editor. The component SHA-256 was bee5dc8ffc9ff8998f6655c3a30106e2d670b26c3d3851c75a15fb20b59cf03b. The attestation independently verified the same three served WASM core hashes before and after each Viewer journey.

The first Editor retry used the same port and reached export. The host memory guard terminated that browser at 1,823 MB while the machine reported critical pressure. Its report showed an intact canvas, no browser errors, and 63,513 boot pixels. The sequential rerun completed all 13 Editor steps in both locales with zero browser errors and 63,513 boot pixels per locale. Both journeys covered export and the reopened document. The test dev instance was stopped after both browser flows completed.

Shell verification passed all 18 overlapped-surface tests, 5 Navbar tests and 9 selected-file tests. A targeted renderer typecheck passed with the selected-file changes included.

## Complete package rerun

The Draw TypeScript package command completed with exit 0. Its 15 Bun groups passed 723 tests, the package typechecks passed, and the publication-authority audit passed 69 Ajv cases and the independent React Scheduler check. The warden temporarily suspended and resumed a scene-text test process under host memory pressure.

After the browser run completed, a separate strict preparation reported 22 changed host-guest contract files since the cached component was built. The first reported change was the framework retained-turn context. The full Draw target entered a repository-wide graph scan and was cancelled before it reached component compilation. The direct registered component owner then entered Cargo preparation. The repository CLI reinstall, retried locally with parallelism set to one after the prior memory cancellation, has captured sources and entered Cargo unit planning.

## Admission protocol drift

The direct component owner stopped before compilation. Its broker computed 85301744de4f from the authored schema, and the selected scheduler manifest declared 9dc0003d115f. The existing Rust wrapper already sends a compiler heartbeat. Independently adding the closed heartbeat frame to the schema and to its wire definition set reproduces the selected scheduler fingerprint exactly. The manifest represents the intended protocol. The missing schema and receiver are now implemented. All 30 admission protocol and watchdog tests passed, including an independent Python digest oracle. The post-fix component run passed this gate and reached descriptor-emitter preparation. After that prerequisite had spent several minutes in build admission, the run was cancelled and the registered prototype driver was restarted with the installed descriptor emitter pinned by its binary, compiler receipt and index SHA-256 values. The driver still compiles the Draw guest and regenerates the descriptor pair from that guest.

The separate one-job native Hub Draw retry was denied at memory admission. It requested 2,304 MB, and the allocator reported only 752 MB could become available above its floor at that point. The repository CLI installer continued a single-job compile, briefly restarting its Cargo lane after the memory guard cancelled an inner process.

## Local disk admission

The prototype driver authenticated the pinned emitter and reached the new Draw Cargo lane. The allocator has refused to create the lane under the host free-space reserve. A scoped Vite deduplication cloned 888 files and recovered zero physical bytes because the data blocks were already shared.

The cache preview selected only a nested retired dependency staging tree. It was distinct from the live cache root, had no mounts below it and no open files in the local process inventory. The scoped removal reclaimed 1,783,943,168 available bytes in the immediate before/after measurement. This raised host free space to about 17.2 GiB and the component lane still waited. The shared fleet endpoint still returned Unauthorized and the worker readiness report listed no ready workers.

A renewed single-job native test reached Cargo through the registered local tool. The live compiler ingress refused it because the original compiler requires the repository launcher and enforcing store. The registered Draw test entrypoint then validated the published model and synchronized Cargo inputs, but its launcher rejected the checkout with stale-binary-contract. The replacement CLI build continues and is required for the native test execution.

## Repository CLI recapture

The replacement CLI reached Rust compilation after compiling the dependency chain. Its captured CLI crate failed on the tool-declaration import, seven script-runtime API mismatches and private serve-journal fields. The live tree already has the tool declaration export and the script-runtime corrections. The current serve command and logs had moved to record getters without the corresponding core methods. The core now exposes the required read-only methods with serve-module visibility.

A repository install is running with a new capture. The component owner is still waiting for a protected new Cargo lane. A targeted cache pressure preview found no additional eligible entries in the Rust and source-snapshot areas.

## Dependency cache custody

The nested orphan came from a cache-GC branch that prefixed the checkout path to an already-absolute dependency directory. That branch also replaced the checkout dependency link outside the dependency owner’s admitted publication route. Cache GC now retains linked dependency images through its existing typed result. Removing the direct relink caller eliminates the path error. The relink custody suite passed 9 tests and the image-footprint selection passed 2.

The latest CLI capture was checked directly and contains all eight serve-journal getters. It admitted its 555 source units and continues to compile. As of the latest disk sample the host has about 18 GiB free, and the protected Draw Cargo lane remains queued.

## Native launcher cache selector

The recaptured CLI reached its final crate. Its sole compile error was the pure argument planner calling the cache selector with one argument after the selector added an inherited-tool parameter. The planner now passes None because it classifies explicit arguments. The real runtime admission supplies the inherited tool. The current call sites match the owner signatures. A replacement CLI install is running.

The Draw WASI driver was cancelled after 3,390 seconds of reported waiting for a protected new Cargo lane. It held an earlier source capture and had produced no compiler artifact. Measured host free space was about 17.5 GiB at cancellation, with the cache reserve at 22.75 GiB. Subsequent idle collection ran after the driver released its claims.

## Replacement launcher and current build state

The replacement repository launcher installed successfully. The canonical Hub Draw native test selected and retained a new shared Cargo lane after refreshing the generated inputs. It waits for the one-job compiler grant of roughly 2.1 to 2.6 GiB. The owned launcher exposes one-job parallelism and enforces a lower memory bound for the compile profile. Cargo’s light lane is for metadata and tree operations.

Repository cache maintenance raised host free space to about 26 GiB. The replacement-launcher WASI run again used the authenticated published descriptor emitter and reached dependency storage admission. It is waiting for a shared lease while the independent worker tooling setup holds the dependency image and bindings exclusively. The lease status reported that worker progressing through its native artifact inputs.

## Compiler admission

The repository compiler broker granted 2,581 MiB with one job token. The native test reached real crate compilation in managed lane p565fb. The component driver obtained the shared dependency-image lease and reached its own managed Cargo lane pf3a2f5, where it awaits host free space.

The obsolete ticket-local fallback targets were checked for mounts and open files before removal. That removed three old generated target directories and returned 711,991,296 bytes of available host space. Browser evidence and the two active managed lanes were outside those directories.

The repository storage policy preserves about 22.83 GiB on this volume before allocating a new Cargo image. The component owner selects the singleton semio-hub-draw-component crate and sizes its lane using the persisted 28,739,182,303-byte peak for that affinity. That produces an 18 GiB aligned minimum and a total host requirement of about 40.83 GiB. Without Cargo incremental output the recorded footprint is still about 17.50 GiB. The home image has about 12.3 GiB free before its reserve. The capacity visible at /Volumes/semio-store is on an NFS fleet share. No repository storage declaration establishes that share as a backing volume for compiler images. The machine-state override also redirects the resource-lease database, and component preparation can write shared dependency bindings and Cargo locks. A second state root would not retain those live-checkout leases. The owner collector found no eligible Cargo lane while tests held p565fb, and the unreferenced CAS preview found zero eligible objects. The component owner uses a source origin digest, so a lane from the origin-free test command is ineligible for component reuse. See [component-lane-host-floor.md](component-lane-host-floor.md).

## Native compile throughput

The active lane recorded roughly 5.04 seconds for cache publication and 5.3 to 5.8 seconds for compilation of many small units. Remote-cache misses returned in 0 to 1 milliseconds. Native Cargo issues an in-process admission broker that accepts only an initial admit frame. The unit-cache wrapper also tries a headroom probe before compiling and a provenance recall before publishing. For unsupported requests the broker discarded its writer while a separate socket reader kept the peer open, matching the client’s five-second deadline for each request. An authenticated read-only recall on the active broker timed out with the client open, and reached EOF within 4 to 56 milliseconds when the client closed its writing side. See [native-broker-five-second-waits.md](native-broker-five-second-waits.md).

The native broker now validates its first frame before it starts a socket reader. Unsupported requests close immediately, and admittable requests transfer the same buffered reader into the reader loop. An independent Python socket oracle passed four unsupported requests and one coalesced admission session. The focused Rust regression entered its Cargo lane and is still waiting for a memory grant.

The first replacement launcher reached final CLI compilation. The captured source called the root-hygiene message getter from its parent and the promotion predicate from an ingress sibling without the needed visibility. The pure cache planner also called a selector with the old one-argument form after the earlier fix was overwritten in the shared worktree. The two functions now have parent visibility, and the pure planner supplies None for the inherited-tool argument. A new launcher source capture is running.

The next launcher capture contained the broker repair and all three CLI binding corrections. Cargo emitted the patched native broker and finished the CLI library. The binary then found that its bootstrap still called the renamed run_native_verify entry. The bootstrap now calls the existing run_native_root_hygiene handler from the same consent-gated position. A replacement launcher build is running from a fresh capture.

The fixed native launcher compiled and installed as Darwin generation e3d0c7b9d2880c8f791499bb6b15c3495c2894766a3e31f22c13e81b8aa65214, with binary SHA-256 27a8b7c4d70b91f15408700f5e1e5939b2383aa7617d13a30c763bc965607a2f. The original Draw test command produced 408 compilation starts with no compiler errors before it was interrupted for the launcher upgrade. Cargo retired its active lane on cancellation. The resumed command uses p76c08, so it can still reuse content-addressed compiler units, but it no longer has the old target directory. The old-launcher focused broker regression was cancelled while waiting for memory and had produced no test result.

The installer completed successfully, and the resumed Draw command was admitted. On its live broker, an unsupported recall produced EOF in 7 milliseconds and an unsupported probe produced EOF in 59 milliseconds with the caller’s write side still open. In its first 16 compile samples, median unit-cache publication fell to 134 milliseconds and median compile-miss time was 505 milliseconds. The renewed fleet check still showed zero ready workers, and the configured remote-execution endpoint returned Unauthorized.

The patched launcher’s focused native broker regression passed both the unsupported-socket and scheduling-state tests in one admitted Cargo run, with zero failures. The same socket fixture passed its independent Python oracle.

The resumed native build advanced past the earlier run before rustc reached semio-plugin-decl-projection. Its standalone library imported ArtifactReservedJob from its own crate root, where the trait is unavailable. The library now imports the trait from its existing semio-plugin-original-job-ownership dependency. The native tests were requeued through the patched launcher.

The ownership crate still included the split projection source as a local module. The declaration app already declared the projection crate but imported that local copy. The ownership crate no longer compiles the projection source. The app now re-exports the existing projection types from the projection crate, which reuses the ownership trait through its declared dependency. Introduces no new Cargo dependencies.

The later compile passed the split projection crate and reached instance cleanup. The close callback still wrote an obsolete worker-reason field through a removed decoder. It now records the existing typed WorkerFault outcome directly, while the test-only retained fault sample still uses the original detail bytes. The next run uses the repository Cargo hold option to retain the live lane while an ordinary failure is investigated. The first held invocation proved the lane stayed claimed until standard input closed. Cargo rejected keep-going for the test subcommand, so the active retry omits that option.

## Continuation after interruption

The previous held native run stopped before compilation because its offline registry lacked axum. Both prior process handles were gone. The resumed native command retains the lockfile and permits registry downloads. It was admitted and started compiling in pa2ad5.

The resumed component owner stopped during Cargo preparation with a missing nativeDirectoryFoldRefusalV1 export. Direct imports of the live owner and its TypeScript facade both returned the function and passed a diagnostic fixture. The repository launcher separately reported an undeclared native.publication stamp and fell back to its stored implementation. An independent storage calculation still found a 40.83 GiB fresh-lane threshold versus about 27.5 GiB locally. See [wasi-birth-live-audit.md](wasi-birth-live-audit.md).

## Shared build-loader and storage changes

The next component invocation stopped on an old reportLaneFullV1 import. The live framework has no production reference to that name. Its remaining test reference is a mock. The loader had selected stored sources after finding mismatched members in the live cache budget. The fixed-only budget schema and types currently disagree with the elastic, reclaim and image-shard fields in the authored policy and maintenance callers. See [storage-budget-refactor-audit.md](storage-budget-refactor-audit.md).

The closed Semio build cache archive header arrived from the shared tree while the insertion was being prepared. The language-neutral [archive header fixture](cache-archive-header-cases.json) passed all nine cases against the repository validator and the independent Ajv implementation. The actual pack and unpack owners round-tripped a production-shaped empty archive. No duplicate schema edit was applied.

The post-schema component invocation again stopped before a Cargo lane or artifact, at budget opening’s native.publication declaration. The declaration reappeared from the shared tree after the earlier removal, and the stamp table still has no entry. The sealed launcher fallback can continue the already-admitted native test. The browser evidence above remains tied to the previously published component.

The repository dedupe preview found 756 identical-file replacements in the dependency generations and Bazel areas. The managed apply completed successfully and measured a 3.44 GiB gain. The subsequent host sample showed 28.12 GiB free, about 12.71 GiB below the earlier component lane threshold. The active native Cargo lane was outside these areas.

The native cache log explains why the active pass recompiles earlier crates. Most lookups are absent, while some earlier entries use a different local real-path scope. The previous lane no longer exists, and the admission collector recorded a 455-key eviction between runs. Its digest-only path-scope record does not identify which real path differed. See [native-lane-cache-audit.md](native-lane-cache-audit.md).
