# Development Speed Improvements From GIS Acceptance

## 1. Compile from one immutable input set

Prepare the selected dependency graph before capture. Keep observed source bytes, recipe inputs, directory membership, lockfiles, generated outputs and runtime materials under the same held proof. Publish receipts for that proof and use component input digests to reuse matching compiler and staging work across captures. Keep normal publication’s live-origin check for workflows that promise current live output.

The fifth scoped attempt spent 4,202 seconds building and staging Space, then refused six overlong generated screenshot paths. Its new overlay preflight checks those paths before the expensive build. The sixth attempt found a live Cargo manifest edit while the batch revalidated. An issued repro now proves that the scope releases the first batch and retries with a fresh cut before publication. Apply both patterns to other long-lived launchers. [Overlay verification](playground-overlay-path.md) · [Manifest retry](preparation-manifest-retry.md)

Make every builder separate the working directory from machine-state ownership. A capture should have read-only inputs, an admitted writable state root and an admitted artifact output root. The live GIS cut grew one phase log and two SQLite files under its excluded root while it was held. An overlay check found the resulting mismatch before a later launch. The phase ledger and Cargo lock adapters now have separate owner roots. Add a read-only probe to each captured build route and fail immediately if it writes a source path. [Overlay trace](playground-overlay-path.md) · [Phase ledger custody](cargo-phase-ledger-source-cut.md) · [Cargo lock custody](cargo-lock-source-cut-custody.md)

## 2. Narrow routine dependency graphs

Keep production generators in dedicated command modules. Let command dispatch load test and maintenance modules only for their own commands. Add an automated import-closure check for each preparation entry. The Hub Stdio generator went from 5,741 resolution edges to 1,170 and removed a test-only Ajv edge from its preparation graph. A scoped GIS shell already selects Space, GIS and Stdio. Measure which codecs and extensions remain reachable from the native GIS tests and move shared contracts into their owning small modules. [Generator measurements](gis-recipe-resolution-audit.md)

Resolve the Rust module graph in the fast limits check so it can count the source bytes a crate will actually consume, including `#[path]` modules owned by sibling folders. The Hub admitted eleven files totaling 266,077 bytes against a 262,144-byte budget and stopped before compiling. Two sibling files accounted for 53,863 live bytes that a directory count would miss. Use the same scanner for early check and build admission, and attach source-byte headroom to changed crates. Keep compact domain crates and compile the nearest affected crate before running a full product build. [Declaration boundary report](📓️surface-boundary.md)

The repository already has a compile-free core for this check in `admitCargoSelectionV1`. It captures the actual locked Cargo unit graph and invokes the same source-budget scanner as a build, with the selected target, flags and features. Expose that path as a scoped preflight and let it report every refusal in one pass. Keep generated build-script outputs reported as deferred until generated, since their final bounds require separate verification.

## 3. Make signed launch a first-class acceptance profile

Provide one repository command that owns a declared GIS development session, starts a trusted Hub, verifies the local credential broker, launches the React shell, runs cold and warm editor/viewer checks, and releases both services. Keep the profile isolated and give every selection its own exact catalog and receipt authority. Retain the same artifact close, reopen, history, undo/redo and Space Index checks for both local and fleet execution. The ticket supervisor establishes process ordering and exposes the remaining build and broker stages. The captured Hub audit identifies the native-host custody and model build interfaces that need the same cut. [Acceptance supervisor](supervisor.md) · [Captured Hub audit](contained-cut-lineage-audit.md)

Make the signed acceptance catalog select the native provider graph before compilation. Today the unconditional dependency path `semio-hub → semio-hub-native-openable → semio-hub-stdio-catalog → semio-s-artifact-stdio-xlsx → semio-s-artifact-stdio-xlsx-base-inferences` makes even a narrower runtime package selection compile XLSX. The Hub spent 4,268.747 seconds in Cargo before reporting a direct-dependency error there. A GIS profile should admit exactly the provider closure required by its real descriptors and broker identity. The full profile can keep its own complete trust catalog. [XLSX failure and fix](xlsx-scratch-growth-dependency.md)

## 4. Separate memory admission from service lifetime

Reserve compiler memory for measured phases and release the extra grant when the service enters readiness. Keep a smaller serving grant and expose separate states for global queue, physical queue, process suspension, compile, publication and HTTP readiness. Admit a truly independent queued operation when it fits without delaying an eligible older request. Keep safety floors and the owner’s cancellation boundary. The GIS2D law held a 4,096 MiB global reservation for 24 minutes while its local memory gate had yet to admit a single compiler unit. Distinguish reservations that are eligible to start from running compiler phases so idle physical waits stay visible.

This run observed a 16 GiB host carrying a 4 GiB Hub grant and a shell grant that grew from 2 GiB to 4.267 GiB during Space compilation. The shell later waited more than 40 minutes for its next grant even as the one local compiler progressed. A 30-second global lock wait outlasted scheduler heartbeats and removed live tickets from its view. The repair adds bounded recovery and handles genuine ticket loss. [Scheduler verification](scheduler-heartbeat-lock.md)

Expose the effective Cargo width and the authority that selected it. The Hub's one-job wrapper logged `CARGO_BUILD_JOBS=1` during source planning. Its actual Cargo process had two local Rust compilers active at the same time and the Warden observed a process-tree footprint above 11 GiB. The native artifact driver may replace the inherited job count with its host planner's width. A checkout-level job cap, native compiler admission and any separately accounted fleet slots need one explicit contract so the next run can predict and reproduce resource use.

## 5. Treat remote test delivery and native output as separate contracts

Make worker eligibility, admitted memory, queue budget, running deadline, CAS reachability and terminal output independently observable. Keep the fail-closed remote-only mode for users who must avoid local compilation. Give the worker a single verified test result that includes compiler exit, per-case counts and the first actionable test failure. A bounded diagnostic tail and streaming progress can share the same control and cancellation lease.

Remote GIS attempts encountered store disconnects, queue loss and worker memory guard cancellation. The old local test path aborted at a cumulative 65,536-line limit. The repaired Map run crossed 100,000 log lines and reached the actual 82 tests. A stack failure aborted that suite after 81 individual successes. Persist exception summaries independently of later cache-cleanup output, so a failed run identifies the failing test immediately. [Fleet diagnosis](gis-native-remote-only-check.md) · [Streaming verification](native-test-streaming-diagnostics.md) · [Map crash trace](gis-map-window-stack.md)

## Measurements to keep

- Record time from an edit to the first signed GIS edit, first warm reload, and confirmed Space Index entry.
- Track cold and warm time separately for source preparation, cut verification, boot, plugin demand, browser assertions and native tests.
- Track source files and packages consumed, unit and stage cache hits, reused bytes, peak RSS, queue seconds, and compile work discarded due to source change.
- Run an isolated fixture for each handoff and a genuine combined acceptance path. Use the same language-neutral cases and independent oracles on macOS, Linux, Windows and the devcontainer.

### Make cut-bound preflight and unit reuse explicit

The last failed Hub run published 1,463 managed units and restored 12. The retry can reuse a unit only where the full build fingerprint still agrees. The foundation check is a different owner, output lane, mode and source snapshot. It can prove the corrected import compiles but cannot certify the eventual Hub closure. Give a cheap preflight the exact same issued cut, target, flags and provider selection as the eventual build. Surface changed fingerprint categories and reuse eligibility before scheduling. [Hub resume and cache audit](hub-resume-cache-preflight.md)

### Separate product preparation from broker-dependent service startup

Space preparation can precede broker readiness in principle once the build can return a retained receipt that the signed shell can reopen under the same issued cut. Keep that receipt tied to its exact digest and keep session activation behind real Hub readiness. The current qualified namespaces establish product ownership, and managed Cargo units already support fingerprint-based sharing. The current route has no verified retained Space receipt handoff, so its successful cold receipt cannot advance a shell on a different cut. [Contained cut and broker audit](contained-cut-lineage-audit.md)

Recent Hub admission emitted three wait lines describing 4,096 MB moving to 4,096 MB. The shared upgrade reporter handles rebuild booking as well as reservation changes. The line alone could not establish which admission dimension changed. Include the operation and phase, previous and requested memory, CPU and jobs, and the reason a live holder needs a new queue position. That makes a deliberate rebuild wait distinguishable from a redundant reservation request.

### Separate codec contracts from plugin registration

The worksheet foundation check admitted 670 package source closures and compiled 741 Cargo units in 13 minutes and 16 seconds with no cache hits. Seven of the eight worksheet root modules use XML types through the full XML artifact. XLSX vocabulary also reaches that artifact through its own normal dependency. The XML schema package itself reaches plugin and OS code. Extract the concrete snapshot, diff, retained clone and source contracts into a codec package that has no plugin registration or application dependency. Move the relevant XML and XLSX callers to that contract together, then enforce the smaller graph in the real selected Cargo plan. [Verified XML dependency paths](xlsx-foundation-xml-dependency-audit.md)

### Capture the first stalled owner in long-running native laws

Give funded close laws an opt-in bounded witness for the selected owner, its cursor or phase, quoted child stock and Work, and the settled child receipt. Attach the earliest contiguous repeated sample to the failing result. Map V17 rebuilt 1,019 local units before showing that the same receiver branch copied roughly 510 MB with unchanged retained and released totals. Capturing the child quote and receipt in that first failed run would have eliminated several diagnostic rebuilds. Keep leaf-level allocator and finite-stock tests beside the ownership dispatcher so the identified child can be verified without a product build. [Map close investigation](gis-map-close-event-stock.md)

The native signed Hub also reaches `semio-s-artifact-stdio-txt-tests` through normal provider dependencies. That package supplies the real TXT artifact definition, codecs and apps. A prior release compiled it as a library with `test=false` and spent 275.470 seconds on it. Put the runtime exports in a runtime-owned package so ownership and compile metrics reflect what runs. A narrower codec or descriptor build can then publish its own smaller closure. [TXT production dependency audit](hub-production-txt-unit-audit.md)

### Use an admission forecast for safe queue backfill

The added Hub retry had aged past the reservation barrier while it needed 6,144 MiB. Map needed 1,606 MiB and the scheduler showed 2,726 MiB spare, yet the earlier request blocked its start. Yielding the Hub's position admitted Map within seconds, after which the Hub was requeued. Keep starvation protection and let a smaller request backfill when its conservative finish estimate precedes the earliest feasible admission of the head. Expose both estimates and let a waiting owner explicitly yield its place without starting or cancelling the build process.

### Keep cancelled-unit memory evidence across a cold retry

The Warden observed 5,522 MiB at TXT cancellation and the broker's 25% margin produced a 6,903 MiB next request. The current cancellation floor expires after one hour. A cold Hub retry can take longer than that just to return to the same unit. Persist the observed lower bound under the actual compiler input shape and retain it across a failed prediction lookup. Keep lower bounds separate from completed-run peaks and update the forecast when that same shape obtains a newer, representative completed measurement. [Cancellation forecast audit](hub-txt-cancellation-growth-audit.md)

### Keep prepared native tests available until they execute

The Map runner completed `cargo test --no-run` and then created a separate Cargo invocation for assertions. An exclusive native-image collector ran in that gap. The prepared executable and its fingerprint were absent when inspected, and the next invocation compiled again. Preserve the active image and selected compiled inputs through the handoff, or run one Cargo process and transfer the timeout from preparation to execution when Cargo emits its build-complete event. Keep cancellation, the native test authority, and the separate timeout budgets.

### Bind the compiler memory bound before consulting the forecast

The current compiler admission request carries the unit's package, crate, target, profile and crate types. It does not carry the actual rustc argument shape. That prevents the broker from distinguishing the old one-codegen-unit TXT run from the new eight-unit run, or applying a durable lower bound safely. Extend the admission schema with a canonical invocation identity computed after policy-controlled flags are resolved. Record Warden cancellations and completed peaks under that identity. Apply a matching cancellation bound after either exact or conservative prediction, and bypass both the cold serial fallback and the parent-allowance cap when they would understate it. The old crate-only observation cannot safely seed the new TXT shape. Exercise old/new flags for the same crate and simulate both prediction failure and process restart. [Cancellation forecast audit](hub-txt-cancellation-growth-audit.md)

### Stage the signed supervisor with an owning grant

The supervisor's explicit 4,096 MiB reservation is a retained, non-quiet command grant. The nested Hub reuses that ID and its compiler scope leases parallelism. It does not acquire separate host memory before Cargo. The generic upgrade request promotes quiet grants to their originally declared full request. The graph rebuild resize is a different mechanism, and inherited child handles do not expose the owning grant's resize callback. A smaller outer request would run before there is an admission guarantee for release compilation and for the later Hub, shell and browser subtree.

A staged version should keep ownership of one live grant, measure the preparation phase, and charge its actual preparation bound. Release compilation should acquire the declared larger bound before the first Cargo child starts. After Hub readiness, measure and hold the serving footprint and admit shell preparation and browser execution against their combined bound with the live Hub. Test queued growth, cancellation and ownership retention using the same launch path that publishes the signed session. [Acceptance supervisor](supervisor.md)

### Keep a measured native shard warm across a diagnosis and retry

Map V21's managed shard `p17cb5b` ran the actual test executable before the suite returned at 13:05 Berlin. The shard ledger records retirement at 13:17:01.273. V22 then rebuilt registry and framework dependencies from its own source cut. At 13:20 the old executable was absent and the machine showed 44.6 GiB free. The shard ledger proves lifetime and retirement, while the reason and authorized collecting owner remain unknown. The previous single-process repair keeps the image through one Cargo test invocation. A separate bounded continuation reservation should retain the selected warm shard across a short edit and retry when forecast storage allows, publish when it expires, and attribute any earlier retirement to the actual pressure or quota decision.

The warm lane matcher hashes the resolved workspace path and requires the same workspace and crate focus. V22's stored key `5fe449dc6836` matches its physical `repo-2` frozen slot. The V21 `repo-3` path hashes to `9c174abb99df` if passed through the same invocation, and its original lane metadata is unavailable after retirement. The current launcher passes its workspace unchanged into the lane pool. The durable owner key should use the original checkout only when the held root cut can authenticate that relationship. Keep the Cargo working directory and source admission on the physical capture, keep quota discovery and pool claims under their existing owners, and let Cargo validate any retained artifacts against the captured inputs. The change would improve warm selection across later runs. It would leave existing lane keys untouched. [Warm lane retirement audit](native-warm-lane-retirement-audit.md)

The V22 cancellation trace exposed a second runner defect. Cargo emitted a valid unsuccessful build-finished event, and the output observer cancelled the managed wrapper before its unit-history write could finish. The runner now keeps the preparation deadline active for valid false events. It lets the wrapper report its actual result or retry, and accepts a successful event as the runtime boundary. Invalid events, expired deadlines and an unexpected zero status after only false events still fail. The focused suite passed 6 tests and 37 assertions with an independent SQLite event oracle. [Failure unwind](cargo-build-failure-unwind.md)

## Exercise each provider through its persisted representation

Require every registered member producer to run the same lifecycle law over its actual authored Pack record. Include an empty default, nested data, denied stock, a failed read and terminal retirement. Match the retained receipt to the independent allocation observation. Run this law in the producer's small integration target before the product-wide window or signed browser suite. The Drawing named-value laws passed their own boundary while the archive fed ordinal fields into a name-only receiver. The focused Drawing target now exercises the provider selected by its registration with real paged Pack input. [Drawing evidence](gis-map-v21-example-trace.md)

Compose the owned record gate with the original member source at the existing Store facade. Both packages are already admitted there. Keeping the dependency graph unchanged retains cache eligibility for compiler units with unchanged inputs and avoids adding the entire codec catalog to a low-level member-opener selection.

## Make light commands predictable under load

Give registered syntax and manifest checks an install-free health path and return a clear tool-readiness result before requesting capacity. Two syntax-only attempts through the light Rust formatter route triggered tool bootstrap and queued capacity. Both were canceled before build work began. Native format, parse and locked-graph checks must remain available while expensive tests are queued, so an agent can resolve compile-time defects without taking a slot from an admitted build.

## Put production exports in production packages

The narrower GIS2D law still compiled the Stdio Deflate package named `semio-s-artifact-stdio-deflate-tests`. The locked path goes through the GIS Map model, PNG and Deflate. The package acts as the production mirror for the public Deflate contribution, assembly, registration, import, export and viewer. Its test modules are conditional. Move those production exports to an explicitly owned runtime package, then make the standalone law target consume it. This makes the production graph auditable and gives acceptance a way to narrow test linkage without removing required codecs.

## Reuse the selected native receive plan within a funded turn

The isolated Map law passed in 229.02 seconds with the generic Value receiver. A live sample found overlapping recursive demand, selection and execution plans inside the actual Value Map and List fields. Give a funded original receive turn one selected plan, keyed to its source identity, current field and body limit. Reuse that plan through admission and execution, then invalidate it when the frontier advances or its authority changes. Benchmark visits, receipts and elapsed time on the same shallow and nested neutral records. Keep cancellations, terminal retirement and separately reported Work under the original Source. [Native evidence](active-verification.md)

## Measure archive owner moves along the normal open path

The Map archive passed in 149.81 seconds with both typed ordinal providers, down from 229.02 seconds on the earlier cut. Native samples continued to show memory copies in archive retirement. The late sample identifies fixed registry remove and insert beneath real copy leaves. The archive currently moves its inline owner out of the registry around each advance, then puts it back. Measure the actual owner size and move counts before benchmarking a disjoint mutable entry drive. Hold the entry and source across denied or failed turns and retire only under paid terminal removal. Use the same neutral archive replay and assert total receipts, terminal stock, cancellation and error precedence. [Archive copy audit](native-archive-copy-audit.md)

## Give preparation recipes exclusive ownership of each generated output

The Hub preparation refused a CAD Cargo manifest whose bytes changed after the recipe recorded it. The live manifest added two registration dependencies and moved to owner-specific preparation. The Cargo preparation lock serializes participating runners. It cannot cover a direct replica update, and the unscoped composition recipe can overlap the owner-specific writer in its claimed outputs. Deduplicate identical recipes by their canonical owner and output set, and make every generated manifest have one selected writer per preparation transaction. Report the producer, expected digest and observed digest on custody failure. Preserve the refusal when an output has changed. [Hub recovery audit](hub-launch-recovery-audit.md)

## Isolate development bootstrap leases by artifact owner

An admitted Hub command waited more than three minutes before source capture on a shared native image lease. The setup worker holding it reported JavaScript payload and provider preparation. Separate published native image readers from staged JavaScript assembly where their inputs and output identities are disjoint. Use short exclusive publication leases and retain immutable read capabilities for the previously published image. Keep recovery and replacement verification under the existing owner. [Verification timeline](active-verification.md)

## Measure release peaks at the actual compiler unit

The active release compiled the Binary I/O registry with opt-level 3 and one codegen unit. Its compile took more than four minutes. A coincident reading put the whole supervised tree at about 7.7 GiB footprint under a 4 GiB reservation, while the rustc resident measurement was lower. Record per-unit peak and phase, host pressure, total subtree footprint and effective LLVM flags together. Build-host admission can then reserve the measured peak for the exact expensive unit and lend the otherwise idle capacity by phase. Validate a targeted codegen-unit change with native product laws and release readiness before expanding that setting. [Verification timeline](active-verification.md)

## Keep graphics backend selection at its consuming host

The Mac trusted Hub release emitted `wgpu_core_deps_apple` before serving the signed `s` shell. Trace the selected unit edge before changing it. Separate serializable and native scene descriptors from the platform renderer where the Hub only forwards the scene. Put actual GPU backend ownership in the renderer that opens it. Retain the renderer on any server-owned producer that really needs offscreen rendering. Measure the trusted GIS catalog closure before and after the split and assert that the same map and terrain descriptors reach the browser.

## Publish coherent changes atomically to the source cuts developers consume

The normal Hub compiler builds from a sealed checkout and checks the corresponding live-origin file digests until publication. During GIS acceptance, one replication source moved across at least three content digests. Two successful captures also contained consumers and producers from different points in an API change. Give multi-file edits a repository-owned publication generation. Stage files in an owner-controlled inbox outside observed source selection, materialize all files under one writer transaction, and advance a generation after its manifest and focused laws validate. Retain the current shared checkout identity. Bind source admission, Cargo dependency observations and native artifact receipt to the same committed generation. Permit a developer to explicitly open a signed, isolated old generation with its identity visible once that workflow has its own broker authority. Preserve the normal live publication verification. Log the original mismatched digest and attempt's cut when retrying, including failures before Cargo starts. [Source revalidation audit](hub-source-revalidation-audit.md), [pinned Hub audit](pinned-hub-signed-shell-audit.md)

## Scope preflight waits to the native test's selected inputs

The focused Pack receiver law repeatedly waited up to 120 seconds on edit-health reports about remote scheduling TypeScript before capturing its Rust source. It then took a fixed snapshot and ran the owned Rust target. Publish diagnostics with a source generation and exact file set, resolve the test's compiler and tool dependencies against that generation, and wait only where the reported failure overlaps either dependency set. Unknown tool or workspace input coverage still calls for the existing validation. Emit the matched diagnostic and selected input so a developer can tell what must move before the test starts. [Verification timeline](active-verification.md)

## Publish startup progress after native linking

December 4, 06:06 Berlin. A successful Cargo build and native executable artifact are followed by source-proof and receipt sealing, live-source checks, package and emitter materialization, package validation, catalog publication, Hub readiness and session registration. Publish truthful completed and total counts for catalog materialization using the same owner-visible progress path that already carries `server.catalog.publication`. Keep executable, catalog, and broker readiness separately observable, and measure elapsed time for each phase. See [Hub startup visibility audit](hub-post-cargo-visibility-audit.md).

## Identify lock graph drift separately from file mutations

The December 4 06:13 Berlin Hub recovery observed a stale mesh dependency inside the sealed cut. The preparation runner automatically refreshed the live lock and requested recapture. Its diagnostic named the selected Hub manifest as edited although its digest matched. Preserve the recapture behavior and report a typed stale selection outcome with the requested root, caught Cargo evidence, frozen/live lock identities, and changed manifest package paths where available. Record the diff with the retry and make custody errors distinguish a deliberate reconciliation from a changed file. [Snapshot Cargo lock drift audit](snapshot-cargo-lock-drift-audit.md)

## Check crate ownership refactors at package boundaries before a full Hub run

December 4, 06:34 Berlin. Three captured intermediate mesh states produced orphan traits, a direct import after dependency removal, and repeated module/trait implementations. These errors appeared after roughly 500 release artifacts per Cargo attempt, and lock reconciliation required one additional recapture. For multi-crate ownership edits, select the moving definition, all known implementors and direct consumers as one input boundary. Run their native check and the relevant neutral contracts against the proposed manifest/lock generation. Publish source and manifest inputs together after those results are available. Keep the complete trusted Hub and signed browser build as the product integration gate. [Mesh duplicate audit](mesh-model-duplicate-audit.md), [Snapshot Cargo lock drift audit](snapshot-cargo-lock-drift-audit.md)

## Measure portable native cache reuse separately from worker readiness

December 4, 07:24 Berlin. The active GIS release uses its native fallback and local cache. Worker readiness, local CAS size and a generic remote probe measure different things from a verified native cache hit. Surface unit keys, compatible host triple and effective flags, portable local and fleet hit outcomes, restored bytes and compiler time saved per command. Use the existing explicitly read-only tier before comparing representative equivalent sealed cuts, and keep lookup/transfer failures on bounded local fallback. The host's rotating lookup window had 2,153 local hits and no fleet hits, so remote speedup remains to be demonstrated. [Portable unit-cache audit](portable-unit-remote-read-audit.md)

## Scope the trusted native provider and its authored catalogue together

December 4, 07:53 Berlin. Signed GIS selects a narrow shell, and Hub's compiled native path still goes from `os-hub` through `semio-hub-native-openable` to the eager `semio-hub-stdio-catalog` full codec roster. A runtime package flag runs after those direct Cargo dependencies have been compiled. Generate the scoped native dependency graph and catalogue from one proven transitive receipt closure. Bind that deterministic identity to provider materialization, source provenance and the ordinary signed broker. Require both full and GIS profiles to reject the other profile's receipt, and use an independent closure oracle to verify precisely what each profile admits. Compare actual Cargo timing and run the same signed browser behavior before expanding the scope. [Scoped Hub profile audit](hub-scoped-profile-speed-audit.md)

## Reserve the release critical path before backfilling tests

December 4, 10:21 Berlin. Managed native tests can make progress alongside the release when the host is calm. Under later swap pressure, multiple required grants reached hold-and-wait and the capacity coordinator preempted the long Hub command at 1,684 release artifacts after its compiler was readmitted. Give acceptance commands a declared critical-path reservation and let smaller backfill actions release or yield their growth claims before forcing the critical-path command to restart. Keep the memory floor and Warden. Report separately the wait-for cycle owners, retained compiler units and the time it took to resume with matching source. [Verification timeline](active-verification.md)

## Batch parallel fleet verification on one local source proof

December 4, 12:30 Berlin. Once 13 workers became ready, three independent native tests dispatched to the fleet. Four initial local requests shared the snapshot base, and one timed out waiting for its exclusive capture lease. Give a batch one immutable input proof, then route its verified selections independently to compatible workers. Reuse snapshot reads for the batch, keep per-test source dependency and artifact receipts, and expose local snapshot wait separately from remote scheduling and execution. Preserve the same local fallback. [Fleet verification](fleet-native-acceptance.md)

## Verify language capability at worker selection and require a real test result

December 4, 14:01 Berlin. Fleet readiness eventually allowed remote dispatch, but two Rust targets arrived at a fallback worker with unverified managed Rust and took about an hour each to report skipped. The aggregate incorrectly labelled them passed. Admit native Cargo tests only when the worker proves the selected managed Rust capability and the relevant workspace prerequisites. Expose one complete action status with source proof, worker, toolchain verification, test count, capacity delay, and last progress. Classify strict remote-only results from verified executed files, and expose any unavailable or refused attempt explicitly. [Fleet verification](fleet-native-acceptance.md)


## Recover owned Cargo planning before entering the compiler

December 4, 14:19 Berlin. The host Warden stopped the exact Cargo unit-graph subprocess after the Hub sealed its source cut, before the compiler produced an artifact. Its grant did not protect it from a real compression emergency. The ordinary compiler retry cannot be assumed to cover planning. Preserve the Warden event and owned process identity through the planner, resume only after the previous reservation settles and the next host admission succeeds, and keep the original snapshot and resolver lock proof valid for that retry. Give the planning stage its own phase and terminal reason in the standard supervisor. Retain the current protection for real host emergencies and distinguish external cancellation from a Warden-attributed stop. [Planning capture audit](warden-planning-capture-audit.md)


## Reuse Cargo plans with equivalent resolver custody

December 4, 14:25 Berlin. The trusted Hub opens a private resolver lock and currently runs configuration, metadata and unit-graph capture on every fresh owned-lock attempt. Make the plan memo key stable across equivalent private lock paths by binding the selected lock bytes, relevant manifests and effective configuration to the exact managed toolchain, input cut, invocation, and target. Validate the new private lock and workspace closure under fresh custody before reuse, and reject tampered, stale or concurrent edits. Retain the current producer and live-origin proofs. [Owned-lock plan memo audit](cargo-owned-lock-plan-memo-audit.md)


## Add a first-class signed development profile

December 4, 14:47 Berlin. The ordinary local Hub currently requires release at invocation, native producer selection, executable custody, and trusted catalog component materialization. A real development profile could support the same local-account, broker and browser behavior with a lower-cost native and component build. Give it its own declared receipt identity and catalog namespace, validate exact developer source and profile through normal admission, and retain the independent release checks for publication. Test the same GIS storage and interaction laws in both profiles. [Hub release-mode audit](hub-launch-recovery-audit.md)


## Reclaim compiler cache in bounded lease windows

December 4, 15:40 Berlin. A fresh Hub had enough memory to start, then waited behind the cache collector's exclusive Cargo-store image lease. Keep eviction's authority over active build inputs and make reclaim batches yield safe lease boundaries to waiting interactive development work. Reserve enough disk before the build and make cache progress and the exact blocking lease visible in the standard launch status.


## Reconcile a dependency change across its actual Cargo lock owners

December 4, 16:14 Berlin. Adding the Binary editor compilation owner reached 114 existing lock roots. Per-owner resolver commands repeat edit-health, source preparation and capacity startup. Provide one repository-owned lock reconciliation operation that takes the affected manifest closure, runs Cargo offline with workspace-only changes under one admitted source operation, issues per-owner lock custody, and checks external package identity and exact changed files before publishing. Report missing registry content and failed owners without losing verified results from other owners.

## Keep descriptor tooling stable across edits

The standalone GIS2D launch compiled a real descriptor emitter through a 611-unit graph, linked it, and retried after live source observation. The accepted emitter enabled an independent 1,018-unit GIS component build with zero stage failures. After that component staged, the ordinary launch compared the emitter’s recorded source closure with live bytes and selected another rebuild because two sources changed. A signed or standalone profile for a retained source needs to hold the emitter/cut and validate the renderer’s WebAssembly engine publications under that same issued authority. The architecture should also keep the emitter's schema/execution closure independent of live runtime modules it never invokes. Measure the actual source and compiler closures before splitting, then compare the same cut for source changes, receipt validity, release peak and browser acceptance. [Release timeline](hub-december-04-restart.md) · [GIS2D frozen-engine audit](gis2d-prepared-cut-engine-gap.md)


### Cargo freshness and managed unit reuse

The signed Hub log supervisor-1796458863063-89856-hub.log on frozen cut 103b019fdc1a recorded 833 Cargo compiler-artifact events, all fresh:false at inspection. Its lane q369692 has lane.json created at 1796459029625 and lane.builds records one start at 1796459029626. The same lane name and pathname in an older attempt are not evidence that the earlier physical Cargo target survived: this ledger shows a newly created lane in the current attempt. The log shows a target-directory and build-directory route within that lane. This explains why a cold Cargo fingerprint state is plausible; it does not prove which files were present or every fingerprint miss.

Cargo fresh:false means Cargo invoked its compiler path; the managed unit-cache wrapper can restore that compiler unit and still produce fresh:false, so the 833 events do not prove 833 compilations or zero reuse. Managed native compiler restores and compilations have first-party events in the unit-cache root x/g.jsonl; native-build progress and final reports additionally distinguish reused units, local/fleet stage hits and misses. The shared g ledger has 250 misses, 250 publishes and 5 hits after this lane creation time through its then-last record, but the lane identifier is shared across native builds and none of its five DWG hit crate names appear in this Hub log. These counters cannot be attributed to this Hub without invocation/PID correlation. No explicit unit-cache disable line or per-invocation reuse tally was found in the Hub log; cache enablement and the actual Hub hit count remain unproven.

Earlier supervisor-1796332563039-26285-hub.log replayed 1910 Cargo-fresh artifacts on a managed retry under the same held cut, establishing a real warm retry opportunity while that Cargo lane and cut remain owned. An unchanged physical lane, source cut, toolchain and effective flags should be verified before forecasting a future warm retry. Cross-cut unit-cache reuse requires its own receipts and compatible content keys; directory name alone is insufficient.

## Tool and catalog receipts

The retained GIS2D cold start showed that the public route can restore verified prerequisites without graph traversal or manual setup. The owner restored 6.0 MB of wasm-pack 0.15.0 and 21.7 MB of wasm-bindgen-cli 0.2.129 from the fleet, then executed both to verify exact versions. Model these prerequisite restores as small independent operations so they can be booked and cached separately from renderer compilation. The signed Hub package phases now bind the actual Host binary digest because they ask that binary for open targets. A neutral replay check observed reuse for the same Host and rebuilding when the Host changed.

The installed repository launcher rejected the native fleet-reader flag. An already published launcher supported the protocol and the same public Bun runtime. Its scoped use reopened actual fleet dispatch, but all four eligible-candidate attempts were refused. Advertise the protocol epoch in the launcher and worker receipt, distinguish incompatible launcher, incomplete observation, refused placement and executed work in the owned record, and retain each safe per-attempt reason. The recorded candidate cannot stand in for source freshness or a worker result.

## Runtime headroom and phase disposal

The active Rust image reported a 9.7 GiB/hour fill rate over one 29-minute window during concurrent native Hub and prototype component builds. Its collector reported that remaining build units were held. The host soft-reclaim cycle returned zero bytes. Retiring one abandoned owned checkout regained 1.31 GiB. Clearing two old owned Chromium fixture profiles regained another 0.46 GiB by the before/after sample. Keep host and mounted-image accounting separate from compiler artifact totals.

Reserve and forecast expected disk growth for long compiler lanes, charge physical unique blocks when observations can identify them, and preserve explicit held artifacts. Report when active outputs make reclaim futile so a later action can be scheduled with enough headroom before the linker. The private development owner now completes production and releases temporary compiler packets and work before starting the serving runtime. That is a lifecycle change covered by a focused test, with runtime savings still unmeasured.

## Session contract and file-test coverage

The complete local development session suite now declares its existing test Original and checks the OS distribution call for absence of the private development session channel. It still verifies that generic Vite builds scrub ambient runtime channels. The shared Vite builder also has explicit scoped build channels for the course PDF publisher, so asserting the whole generic builder never uses explicit channels was stale. The plain file run passed all 16 tests with 128 assertions, including the actual child I/O deadlines and retirement laws.

The canonical `repo test-file` route captured a consistent 181,717-file source snapshot in 49.92 seconds while copying only 3,404 file changes. The test itself took about 1.37 seconds when run directly with its declared birth. The canonical route then reported a full fleet store and joined the local capacity queue. Capture, fleet routing and actual execution are separate costs. A closed file-level input and tool scope for fast contract tests could preserve reproducibility while avoiding a checkout-wide capture for each short test.

The lease-aware `source-snapshots,retired` cleanup preview needed 512 MB and spent over 380 seconds waiting for admission before it could plan. It found only 16 KiB eligible in those areas. The 23.19 GiB source-snapshot group was held as one unit. Track leases and physical blocks per retained generation so old siblings can retire while an active generation remains in use. Give disk-pressure diagnostics an explicitly bounded read-only path to the ledger so a saturated host can still explain where space is held.

## Prepared source reuse

The initial preview finished the 1,423-unit component build, then activation stopped. Replaying only that activation was still expensive: the exact-cut request first regenerated a live Cargo preparation batch and rejected after unrelated workspace membership changed. Compiler provenance alone does not carry the generated recipe's own admitted execution and input roster. Treat a completed cut-owned preparation, locked fetch, recipe effects, compiler packets, and browser assets as independently verifiable products of the same cut. Persist closed recipe observations with their issuer and input/output digest. A later exact replay can verify and reuse that preparation instead of walking live manifests or repeating unrelated recipes. Cold exact work still needs a bounded overlay child protocol; the existing Original cannot be substituted with an environment path.

## Share physical Cargo discovery across a preparation batch

The new GIS2D run emitted 120 sampled preparation progress events. One pass reached 1,122,952 cumulative file operations. Those counters include repeated operations and give no distinct-file count or duplicate-time estimate. The prepared playground enters one exclusive batch lease, but each selection separately runs roster, configuration, recipe, and lock discovery, then rechecks its held token.

Measure wall time, operation count, and distinct path-plus-operation count for each pass and selection. Reuse common discovery through a batch-scoped physical witness with separate selection projections. Give the witness a single revalidation epoch, invalidate it across any source mutation, recipe, or fetch, and keep the pre-capture and final held-token checks. Compare shared operations only within an unchanged epoch.

## Check production wiring before a full build

Run a cacheable metadata-only Rust check for the exact release package, target, features, and cfg values used by the native Hub and the WebAssembly components. The two instance-application import failures surfaced after hundreds of Cargo events. One appeared only in the production configuration because the import was inside a test-only cfg. Emit the checked configuration and use an affected-package graph to keep this preflight small.

For TypeScript preparation bridges, keep one small real module-wiring test alongside the focused logic oracles. The retained route passed source verification and then failed because the physical overlay recheck was called without an import. Invoking a helper extracted from its source can validate its logic while missing module-level bindings. Exercise the real importing module and a tiny held overlay before starting the full checkout and Cargo route.

## Bind compiler memory evidence to the admitted recipe

Record the broker's effective optimization, LTO, codegen unit, target, and crate identity with the compiler process identity and start time. Carry that identity into the Warden's cancellation record through the same admission lease. Use exact recipe evidence for per-unit forecasts and keep unidentified pressure observations available to host admission and diagnostics.

The eight-codegen-unit ThinLTO Hub failed at a 9,431 MB cancellation sample. Its next estimate was 11,789 MiB, higher than the largest configured 10,240 MiB worker. The historical cancellation row retained only a bounded command prefix, so its crate-name floor also applies to an explicitly different LTO recipe for the existing one-hour window. The sibling-history correction now keeps different LTO choices separate. A typed process-to-recipe record would let a genuinely different compiler recipe qualify immediately under the ordinary physical memory guard.

## Retain reusable build results while a retry waits

Give the waiting retry a bounded lease over the verified dependency results it will reuse. Export the exact compiler-plan and toolchain identities and keep enough content-addressed outputs to resume. Let disk admission count the retained bytes and retire the lease when the retry finishes or is cancelled.

The held Hub source cut survived the one-hour forecast window. Its previous Cargo scratch lane did not, so the exact retry had to materialize dependencies again. The standalone preview likewise had to re-enter native and browser preparation after Chrome stopped on a renderer error. Keep a single owner alive for bounded browser retries and persist phase outputs independently of service lifetime. Report whether Cargo used a fresh lane, restored unit outputs, or compiled them again.

## Verify resolved workspace membership before retaining a cut

Run the same read-only membership check against live inputs before capture and against the immutable result before announcing the cut. Derive the check from discovery, including foreign nested members owned by a parent workspace. Return the smallest observed member or exclusion delta so the retry has a concrete correction. Keep final retained preparation's full selected-owner check.

The scheduler-compatible preview cut had all 546 framework workspace members. It was missing one exclusion for the new tool registry crate owned by the root workspace and stopped about eight minutes after launch. The live manifest later had the exact exclusion. A ticket-local holder now screens the reproduced mismatch before moving into the heavier managed build.

## Preserve the first browser failure across service teardown

Keep bounded first-attempt diagnostics with stage ownership, browser resource responses, and actual render state before an automatic Retry. Separate renderer package boot, shell integration, and real tile paint in acceptance. These stages can share the same exact content identity and can run independently when their proof exists.

The previous standalone launch completed both components, started Vite, and reached an unavailable map canvas. The exact published Surface WASM already initialized and rendered independently in Chrome. A terminal renderer startup phase on the alert makes the next full browser check identify which integration stage failed while keeping the accessible Retry flow.

## Check browser asset URLs and test setup costs before native work

A JavaScript entry can resolve while a relative WASM sidecar cannot be served. Run a small real Vite request for each selected prepared delivery, including a separate rejection for a neighboring directory. Bind the allowlist to the same resolved package rows the server actually uses. The failed GIS preview logged two filesystem allowlist refusals for its Surface sidecar even though isolated Chrome initialized the same package.

Expose source-capture and worker-setup times next to test execution. The renderer fixture took 3.65 seconds once running on the first worker. Its submission captured 182,094 source paths and took 46.33 seconds before dispatch. A local fallback with a missing lane pin cloned 182,095 paths and took 75.18 seconds before entering Vitest. Use an admitted narrow source proof for a single-file test when the import closure and suite configuration can be captured safely. Preserve the full snapshot as the fallback when the closure is incomplete.

## Measure fleet test results through terminal delivery

A worker streamed the expected four renderer assertions and a source-cut binding. The originating command requeued and still lacked a terminal result several minutes later. A second worker reseeded a snapshot on another attempt. The standard local route passed all seven tests with 3.5 seconds of execution and 41.5 seconds of admission wait, after its source snapshot. The remote logs on their own do not identify which handoff took the time.

Emit bounded transitions for test exit, result sealing, action completion, output download, receipt validation, and retry reason with the same attempt and cut identity. Treat a validated exit-one result as final and test that it arrives exactly once. Add lost-terminal and cancellation fixtures. Use these measurements to decide where transport, setup, or scheduling changes have the most impact.

## Prove reuse at the producer input boundary

The Surface browser package was built for two different retained roots and its WASM bytes were identical in both. The newly built package also rendered in a separate Chrome session through strict Vite delivery. Add a producer-specific input closure and receipt comparison so a change elsewhere in the whole source capture can reuse this output whenever the actual compiler inputs match. The identical result motivates measuring the producer's closure. Verify input equality independently before allowing reuse.

Use the same compiler policy compatibility check before native Hub compilation and component production. Both entry points now require the schema available to the actual launcher. A read-only check accepted the newer held preview and refused the older Hub cut immediately. Preserve this early check when changing broker or scheduler contracts.

## Give long native builds a durable resume point

The prior signed attempt emitted 2,068 Cargo artifacts before its owner cancelled. Four of six sampled artifact paths were already missing when recovery began. The native orchestration policy gives the issued child a finite four-hour maximum. The outer supervisor lived longer, and the known cancellation record does not establish whether that maximum triggered the stop. Record the deadline and its typed reason next to the exact child start and artifact-plan identity. Hold verified unit results independently of the process under a storage-accounted lease so a legitimate fresh execution can resume from them.

The XLSX source gate correctly stopped the next run before rustc. An advisory closure sweep reproduced the measured failure and surfaced nearby limits. Expose a compile-free check for the exact release graph and report every source-budget failure discovered from the same observation. This keeps the production gate authoritative and avoids one fresh capture per offender.

## Establish coherent inputs for multi-file edits

The journal-backed worksheet-pin check captured a parent module declaration before it had captured the new child directory. Its receipt reported consistency relative to the journal cursor. The explicit fresh physical capture contained all six repair files and admitted the same source graph. Give callers a way to acquire an issued replica barrier for jointly authored files, and surface the observation mode and input completeness in test results. A missing source dependency should identify the exact captured module path and distinguish a graph error from a source generation that observed only part of the edit. [Journal snapshot audit](journal-snapshot-partial-input-audit.md)

The worksheet-pin check then waited 120 seconds for an existing shared compiler unit before starting its own compile. It was cancelled when it began duplicating the active dependency build. Expose a bounded join mode for an eligible, progressing compiler owner so an independent test can share the result and release its unused reservation. Return the terminal outcome and exact unit key to each caller.

## Validate macro dependency contracts before native release compilation

The signed Hub release spent about 2½ hours reaching worksheet-pin. Rust then reported that the aggregate derive depended directly on two crates absent from the package manifest. The same producer had already spent a comparable interval reaching the same crate to expose its noncanonical mutation locations.

Put the derive's canonical-file and direct dependency requirements in a machine-readable contract shared by the proc macro and the source graph validator. At source admission, resolve the exact target and scan only matching derive sites. Validate canonical module paths, the derived variant’s semantic kind against its descriptor, and normal Cargo dependencies, including renamed crate keys and target predicates. Give each failure an owner path and the exact missing declaration. Follow changed crates with a bounded release-config compiler check. Measure time to first actionable diagnostic on the equivalent retained source cut and confirm that the gate rejects the observed failures before the expensive native producer.


## Run focused verification on the signed producer’s source cut

The Cargo wrapper verified a fresh listing with zero pending events and byte-equal worksheet-pin inputs. Its managed snapshot and the signed Hub checkout generation use different receipt and hold protocols. The signed launcher verifies the physical checkout, receipt, row digest, and an active hold. The CLI snapshot selector applies to supported build targets, and the managed signed artifact API currently supports build and rustc. An audit found no supported narrow check on the retained signed generation.

Add a bounded managed check entry point that takes the same held checkout capability as the Hub producer. Run the changed package’s type check under the same compiler and relevant feature configuration before native code generation begins. Record the successful check against the cut and invocation identities. Keep release code generation, linking, and browser acceptance as separate proofs. This would eliminate a second source capture and make the result apply to precisely the inputs the signed producer receives.

## Trim broad codec dependencies from narrow type checks

The managed release check of worksheet-pin required both binary-editor and binary-io-registry. The retained manifests show the mandatory chain through xlsx-base-model, zip, and binary, with each link declared as an ordinary dependency. The binary-editor check waited for the fleet, then passed locally after the managed fallback deadline. The next binary unit entered the same queue. This is a package-boundary issue as well as a scheduler issue.

Keep the data model’s ZIP requirements in a small archive contract and place binary editor and IO provider registration in their respective startup owners. Measure the selected Cargo unit graph before and after the split. Report cumulative fleet waits and local memory forecast per unit. For focused checks, compare the supported local-only offload policy under a measured grant with fleet-first routing. Keep separately verified cache access and machine memory admission.

The next focused run used a 4,096 MiB reservation with rustc offload disabled. On a fresh retained listing it finished Cargo in six minutes with 581 local hits, 212 compiled units, and zero fleet offloads. The rerun changed the grant, routing policy, and cache state together. A benchmark should vary those three conditions independently and include setup as well as Cargo time.

## Bind the executable to the captured inputs

A dependency generation changed the live workspace binding while the installed November launcher was still in use, interrupting new repository commands. The previous occurrence also showed that replacing the global launcher could interrupt an older frozen release. Make the capture and job receipt identify a full launcher build and keep that executable available for the hold lifetime. Resolve every nested repo invocation through the same captured executable. Before publishing dependency bindings, exercise real read-only commands through the selected launcher. Help output alone succeeded on a newer launcher that lacked the full command handoff. [Earlier launch failure and recovery](../../☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/launcher-source-binding-2026-12-06.md)
