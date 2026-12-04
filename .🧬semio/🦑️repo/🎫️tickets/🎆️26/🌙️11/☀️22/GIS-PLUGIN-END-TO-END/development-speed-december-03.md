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
