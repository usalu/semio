# Development Speed Roadmap

The first investment should be a narrow, reproducible edit-to-test path through `repo`. Apply it to a Process editor edit and the Demonstrator descriptor check. These pilots cover the common local loop and the expensive generated-output loop. Both should use the existing build entry point, resolve only the inputs the action needs, and emit the same receipt that CI and fleet workers consume.

## Investment order

| Priority | Deliverable | Measure before scaling |
| --- | --- | --- |
| 1 | Give each `repo` action a stable identity, an immutable input receipt and timings from request through verdict. Expose one inspectable job record across local and fleet execution. | Another agent can find the exact failed stage or attach to the same live job from its action ID. Concurrent identical requests start one executor. |
| 2 | Ship a narrow Process edit-to-verdict action. It resolves the affected owners, validates generated inputs and locked dependency graphs, and runs an exact metadata or test gate. | Score cold, warm, unrelated-edit and shared-input-edit runs. Require zero rebuilds after an unrelated edit, correct invalidation after a shared edit and no empty test selections. |
| 3 | Make release acceptance a resumable dependency graph. Publish components once and reuse exact passing scenario results. | Interrupt a browser case and resume it without recompiling. A changed artifact reruns the scenarios that consume it. |
| 4 | Improve fleet availability and compiler structure using measurements from those actions. | Track ready capacity by platform, queue wait by phase, peak compile and link memory, and completed actions per host-hour. Prioritize the largest measured contribution to p95 elapsed time. |

Use the action record as the agent handoff. Agents can claim independent stages, subscribe to an existing job and see which source and outputs a verdict covers. Keep the Process release gate as the reference for correctness while measuring the faster edit loop separately.

The first Windows fleet performance sample separates binding publication from source observation and fence time. The measured batches spent 68.8 of 71.3 minutes in publication. The readiness mirror now preserves the full timing records for future comparisons. [Windows dependency publication profile](process-windows-binding-profile-2026-12-04.md)

The scoped Hub startup retried its full checkout copy after a Norm lock changed. The development launcher also repeated descriptor builds after workspace lock churn. The recorded timings and lock closure give two concrete cases for testing selected input capture and verified build reuse. [Process startup source churn](process-source-churn-cost-2026-12-04.md)

## First implementation

Extend the existing `repo` action planner and runner with a schema-defined action receipt. Pilot it with one Viewer owner test and the Demonstrator descriptor freshness check. Each request resolves the selected test names and generated inputs, acquires a verified source lease, and returns a stable action ID. The ID lets an agent attach to an in-flight action or find the first diagnostic of a completed run. Reject an empty test selection before reporting a pass.

| Field group | What to record |
| --- | --- |
| Identity | Declared input digests, selected unit graph, target, toolchain, profile, effective flags, generated input receipts and exact test selection |
| Execution | Current phase, wait reason, owner, executor, cancellation state and timestamped transitions |
| Verdict | Verified outputs, expected and executed test names, first actionable diagnostic and the source generation tested |

Use the same action across local execution and the fleet. Acquire ownership by action ID before starting work. A worker can hand back an unstarted claim for local execution. A lost owner's claim can transfer after its process identity or lease is resolved. Persist the verdict before releasing input and output leases.

Run cold, unchanged, Viewer-only edit, unrelated replica edit, and shared framework trait edit cases. Require zero rebuilds after the unrelated edit and invalidate all declared consumers after the shared trait edit. Compare exact outcomes with the full gate. Record median and p95 edit-to-verdict time, queue time, rebuilt units, compiler and link time, and time for a second agent to resume from the receipt. Set speed targets after measuring this baseline.

## Why these pilots

- A Process component build took 74 minutes and 56 seconds and emitted a 296 MB raw WASM. The measured 4,974 MB memory peak exceeded the original 2,560 MB grant. This identifies build graph, link memory and admission prediction as separate costs to measure.
- Demonstrator descriptor freshness passed after building 883 crates from a held snapshot in 27 minutes and 23 seconds. Earlier attempts hit related producer and consumer API revisions while the live worktree was changing.
- Direct TypeScript acceptance ran 11 authored tests in about 1.1 seconds and an independent oracle covered 34 routes. The standard owner-only action failed on a stale graph publication and the five-file typecheck still waited on six generated owners. Small actions need a cheap path through ownership and input verification.
- All 496 native runtime cases passed on Cut9. A documentation stage initially lost a shared dependency path to another compile. The serial documentation replay rebuilt 529 crates and passed all 22 targets.
- The current Viewer smoke proved a 9,784-byte export. A missing script expression stopped the archive-save step, and a dependent file lookup obscured a different earlier failure. The first current native mesh attempt exited 101 with its earliest diagnostic buried in truncated output. Both cases consumed time before anyone could decide what to fix.
- The current native run delegated 67 individual compiler units. The platform-specific Linux and Windows test requests each found no eligible worker. Local resource admission remained necessary. These are two distinct fleet capabilities worth measuring independently. The Linux worker hit its 20,000-inode workspace limit and found no reclaimable eligible data in three dry runs. The Windows worker reported 2,087 MB available against a 4,096 MB tool setup request. Compiler delegation, whole-action eligibility and workstation readiness each need their own measurements.
- The sealed Process WASI compile completed in 65m 09s. Its companion Robotic build had waited at least 21 minutes for a 4,096 MB reservation while local native work continued. Reporting compilation and admission time separately directs effort to the right part of the critical path. The Process fixture preflight already checked 1,136 steps, 50 upload files and 34 machine placements without starting a browser. The companion eventually reached Cargo and failed at stale lock resolution before compiling. Check the exact selected locked unit graph for every component before the first compile. This reproduces the failure without compiling. Allow that graph planning stage to reserve its own measured memory.

[December 2 measurements](progress-and-development-speed-2026-12-02.md) · [Current acceptance evidence](full-feature-acceptance-2026-12-03.md) · [Native mesh execution](mesh-stock-execution.md)

## 1. Make small changes cheap through the standard entry point

- Maintain an incremental owner index for sources, generated outputs and their consumers. For a named file or test, resolve its declared input closure and verify generated receipts for that closure. Schedule stale producers as explicit dependencies of the action. Record why each scheduled producer is needed.
- Cache the narrow plan by its declared inputs. A change outside the dependency cut should leave the plan and artifacts reusable. A change inside the cut should invalidate the consuming action and its downstream dependencies. Detect and report undeclared inputs so a narrow plan stays correct as the repository evolves.
- Seal the resolved inputs at admission. Use immutable, version-keyed compiler outputs or retain consumer read leases through the last test and documentation stage. Put unhashed mutable caches behind the action boundary. Bind a schema-defined receipt to the source cut, toolchain, target, flags, features and input artifact digests.
- Prove the pilot with a warm editor-only edit, an unrelated replica edit, a schema edit that must invalidate consumers, and a dependency rewrite during documentation testing. Compare exact named tests and generated outputs with the existing full path. Keep a single `repo` entry point on macOS, Linux, Windows and devcontainers.

## 2. Shorten the critical build and link paths

- Use Cargo timings, feature graphs and artifact sizes to rank the crates and exports that dominate edit-to-preview time. Keep stable schemas and protocol types in small crates. Move editor behavior and optional format handlers behind independently usable interfaces with explicit feature edges. Verify each split with clean-build and warm-edit measurements.
- Move descriptor construction and its freshness check onto the smallest manifest and schema inputs that actually determine the output. Keep an integration test that checks the descriptor against the real component. Place geometry, memory ceilings and recovery laws in the crates that own their invariants. Retain the mounted tests for integration behavior.
- Compare the current Process3D test binaries with one selectively runnable integration binary for tests that share a large graph. Keep named case inventory stable, measure link peak RSS, and choose the arrangement with the lowest repeat verification cost.

The running Editor History gate provides a concrete split to evaluate. Its production app and test harness both instantiate the full stdio Semio registry through SemioMembers. The Kit and Concrete gates bring in substantial B-rep code through different declared paths. Preserve the production member registry for mounted tests and separate the stable interface that smaller tests can compile against. Measure the actual target unit graph for each gate before the split. Locked package reachability includes dev edges and cannot establish the selected test graph on its own. [Native Process dependency audit](native-process-dependency-cost.md)

## 3. Make acceptance resumable and failures immediately actionable

- Define a scenario schema for script, keyboard, viewport, download and file-upload steps. Validate the scenario and its fixtures before requesting a browser slot. Require each step to declare its predicate, dependencies and timeout. Capture the first failed prerequisite, retain the original exception, and mark dependent assertions as skipped with the reason.
- Keep one machine-readable plan per accepted source and published package pair. Store every case's exact inputs, stage durations, exit status, expected and actual case names, console findings, and diagnostic path. Persist an incremental status receipt and a compact terminal summary before streaming verbose logs. Reject an empty test selection explicitly.
- Make resume an ordinary `repo` operation. Reuse passing cases only when their declared artifact, scenario, environment and runner identities match. Retry a proven transport interruption while preserving the original receipt. When a product change publishes a new affected artifact, run its invalidated cases. Keep an independently checked complete release gate, including the repeated World chains.
- Prove the runner with a missing script, a failed picker prerequisite, a zero-test filter, a stopped preview and an oversized compiler log. An agent should be able to identify the first actionable failure and launch the next useful action from the receipt alone.

## 4. Schedule by useful throughput across the fleet

- Publish ready worker capabilities, target triples, compiler versions, and bounded admission estimates. Dispatch whole native platform tests, WASI builds and independent browser groups to compatible hosts from the same declared snapshot. Give each action one identity and one owner at a time, with an explicit bounded transition to local execution if a suitable worker cannot admit it. Deduplicate identical requests across agents.
- Learn memory reservations from measured peak resident use by phase. Track host pressure and swap-in rate, especially before graph planning and linking. Release resources when a stage commits its artifacts or result. Admit small independent work alongside a reservation when it fits. Schedule additional concurrency only when it increases completed work per hour.
- Make worker readiness explain which repair would unblock it. Track free inodes and cache lease age alongside disk bytes, and tool-setup memory alongside test execution memory. A failed stage should publish its earliest failing check, the next retry time, and whether a worker is already repairing the underlying cause. Measure machine availability after workspace sync and tool preparation.
- Expose availability, queue age and reasons, effective memory headroom, current phase, source and artifact identities, and diagnostic summaries in a single `repo` status result. Give agents a cheap way to claim unowned cases and resume a prior action from its receipt. Keep the shared source worktree as the authoring surface and the immutable snapshots as the execution inputs.

## 5. Move framework failure checks to the owning unit

- Run the production source-closure walker against the exact admitted cfg before booking compiler or linker capacity. Show the largest contributors, active file ownership, remaining allowance, and the snapshot digest. Include requested test configurations explicitly. Two Process runs stopped at 262,502 bytes under a 262,144-byte limit. Moving span into its own declared crate brought the live non-test closure to 253,884 bytes. Reuse the production walk for preflight so an unrelated inventory cannot report a misleading pass. Gate the pilot on reproducing those two totals against their respective source cuts. [Retained source boundary](retained-source-boundary.md)
- Give framework authors a small contract runner driven by the same schema and vectors for Rust and TypeScript. Prioritize ownership and cancellation, byte versus item accounting, command routing, and transport encoding. The two browser host paths both checked byte returns against the item allowance. One asymmetric fixture exercises both directions and checks that collection counts still use the item limit. Run such laws before compiling the mounted product, then keep one installed-route integration case for each transport. [Browser return axes](browser-return-allowance-axis.md) · [Retained Copy seam](viewer-retained-copy-seam.md)
- Give agents a small work packet for each independent action with the owned files, expected case names, source and artifact identities, lease owner, and reproduction command. Make responsibility visible in `repo` so one agent can work on browser scenarios while another handles native admission, and two agents requesting the same gate can observe the same result. Preserve the earliest failed receipt alongside any later successful retry. Measure duplicate execution and handoff-to-first-result time.

## Rollout and measurements

1. Instrument existing stages with admission, input planning, source sealing, cache lookup, compile, link, publish, browser startup and scenario time. Record median and slowest runs for a warm Process editor edit, an unrelated replica edit, a shared schema edit, and a clean run. Record link RSS and memory cancellations separately from compile wall time.
2. Ship the narrow standard action and immutable artifact leases for the two pilots. Acceptance criteria are no unrelated generator runs, correct invalidation on a shared schema edit, and successful documentation testing during a concurrent dependency build. Measure wall time and number of rebuilt crates before splitting any large dependency.
3. Ship receipts and replay for the Process Firefox suite, then reuse the format for native and remote actions. Verify expected case names and collect time from failure to a runnable recovery command. Use the same receipt format across agent and host boundaries.
4. Use the measured critical path to choose the first crate split and the most valuable fleet action. Track warm and cold wall time, cache reuse, repeat work avoided, dispatch-to-start latency, memory cancellations, time to first actionable diagnostic and completed cases per host-hour. Establish numerical improvement targets after collecting a reproducible baseline.

## 6. Keep verification moving while the replica changes

Share the repository generation as an immutable input to action planning. Capture ownership and membership in the same generation as the file identities. Canonicalize an action by its relevant dependency closure so independent source changes retain warm results across generations. Publish graph updates from the replica change stream and queue a new generation when changes arrive during planning. Retry acquisition when a snapshot is incomplete or inconsistent. Once a plan has a verified generation, let it finish against that generation and label current-head coverage explicitly. Use bounded publication age and bounded artifact retention so active edits can continue indefinitely without starving verification or growing storage indefinitely.

Prove this by continuously editing files outside a held Process dependency closure. The selected Process test should finish with the same action key while a maintenance graph and a newly requested action advance to a newer generation. Then change a declared shared input during a build. The running build should keep its old receipt, and the next request must get a new key and rerun the dependent stages. Audit with clean full runs, and track graph rounds per action, age of the latest usable generation and plan RSS. The observed planner had already inferred 537 owners when live membership changed underneath it. Its reservation reached about 6.6 GB while upstream planning repeated. [Graph planning trace](graph-plan-throughput.md)

Use the exact target unit graph in the plan's dependency evidence. Current Process and Robotic graph probes each selected a newly reachable framework package in both host and WASI modes. The old Process candidate matched 606 of the checked product source entries apart from lockfiles and had matching Hub composition files. The dependency change still altered both component graphs. Run a regression where a transitive framework edge changes without touching the application sources. Require a new action key for both affected builds. If an obsolete request has never started, reclaim that queued intent and preserve its receipt. Let a running action finish against its held generation when the result remains useful. [Live WASI graph and custody evidence](full-feature-acceptance-2026-12-03.md#live-wasi-graphs-and-replacement-source-custody)

## 7. Make cross-layer acceptance a reusable product harness

Extend the existing local Hub fixture and the framework two-browser runner to share one owned provisioning contract. It should launch an isolated Hub, materialize a requested trusted component and catalog, create a real scoped artifact, seed two distinct test identities with the requested roles, discover endpoints, and return a teardown lease. Keep this in the normal repo entry point so agents can request the actual product across supported hosts with no manual credentials or dashboard setup. Give early provisioning failures an explicit phase and diagnostic. Share semantic scenario inputs across native and browser drivers while each driver uses its actual production entry point.

Pilot it with Process. Given one published package generation, let both editors open one Hub artifact. A invokes the installed Add Step command. Record A's committed frontier, B's rendered edit, A's undo and redo with convergence on both clients, and an independent fresh open of the committed state. Verify scope, distinct identities, artifact and package receipts, and actual command and replay evidence. Run smaller binding, command, and codec laws before reserving browser capacity. The existing scoped-opening preflight and Note relay make separate assertions. The Process bridge currently exposes only mutation inventory, so the first complete Process implementation should drive installed actors through the browser. Add a headless driver only once it can reuse the same production Process command and replay entry points. Measure time from requesting the scenario to an authenticated first edit, plus provisioning and assertion failure rates. [Two-client Process investigation](process-two-client.md)

## 8. Give fast checks an explicit evidence contract

The full WASI build exposed a Viewer Copy ownership error. A focused metadata check subsequently assembled 15 direct Rust dependencies and verified 994 transitive Cargo fingerprints. A source comparison found ten changed checked-in files across its 5,770-path Rust closure, including framework traits and emission code. That check can establish compatibility with the earlier dependency image. A verdict for the current closure requires current metadata. This distinction should be automatic.

Make a metadata-only compile a first-class step in the same production Cargo unit graph. For every external metadata input, key it by the resolved source closure, generated outputs, feature set, target, toolchain and flags. Classify the receipt as current closure, historical closure, or missing prerequisites. Current-closure metadata can catch `Send`, `Sync` and type errors before linking. A release receipt still requires component link, publication and mounted execution. Add a regression that changes a transitive trait while leaving every direct source file untouched and requires the old evidence to be rejected for the new closure. [Viewer ownership repair](process-copy-send-retirement.md)

## 9. Unify admission decisions and isolate cache write failures

Expose global scheduling, host allocation and the running process as phases of one job with one receipt. Global policy should own fairness and deduplication. The host should own physical memory safety. Publish which phase is waiting, the binding constraint, the memory estimate and the reservation ahead of it. Account for lightweight source sealing and metadata passes by their measured footprint. Prove that a small action starts when it fits alongside an older heavy reservation and that the heavy job retains a bounded opportunity to run. The current source capture was queued as compile work until it was explicitly submitted as planning. The 768 MB metadata check then still waited at host admission behind larger requests. Changing the class corrects accounting at one phase and leaves host availability visible as a separate cause.

For shared fleet storage, reserve capacity for a write before a worker begins an action that requires publication. Keep live output leases and explicit retention ownership. Report bytes, inodes and write-reserve runway separately, including the responsible store. Allow cached readers to continue under a write refusal. Route work to a viable execution location using the same action identity, and release a publication reservation if execution is cancelled. Local disk cleanup cannot recover HTTP 507 from a separately owned fleet content store. Prove this with a full-store fixture and verify that no action runs twice during fallback.

## 10. Make failed worker setup diagnosable without logging into the host

Keep readiness attempts in a bounded record keyed by worker, stage, attempt and toolchain input. Publish a stable failure code, the failing tool or prerequisite, a sanitized diagnostic excerpt, the next retry time and the first attempt at which that failure occurred. Allow the fleet client to retrieve the latest attempt by worker ID. Keep secrets out of the report and preserve the last failure while retrying. Reuse completed setup stages when their input keys match.

The Windows worker reported `stage-failed` for tool setup while its heartbeat and retry count continued to advance. The fleet view could establish that the worker was ineligible for native tests. It did not identify a failing tool or an actionable repair. Add a fixture in which one setup tool fails repeatedly and prove that the controller reports the same cause across retries, serves a useful readiness response to a Windows action, and admits that action after the prerequisite is repaired. Track time from the first failure to the first actionable diagnostic and time from repair to Ready.

Expose an explicit graph-warden wait event in the stage heartbeat. Include stage and attempt identity, hold start, current warden observation time and the applicable deadline. The readiness supervisor should consume the typed event through its normal channel, so a change to an English or German log line cannot change stall handling. An observed Linux workspace attempt reached supervisor stall termination during an intentional memory hold, then waited on the previous graph generation after retry. The current bounded recognition keeps the working watchdog while the stage and warden provide fresh evidence. Prove the eventual typed handoff on a real supervisor fixture that clears the simulated hold, resumes the same stage, and still times out an unrelated wedge. [Fleet readiness warden hold](fleet-ready-warden-stall.md)

## Reuse the diagnostic work already in the ticket

The ticket-local build wrapper now retains a bounded first compiler diagnostic with the source identity and exit code. It found `E0277` at line 110,595 of the prior Process WASI log. Its focused tests cover a compiler error with context, multiple errors, and a bounded tail when no compiler diagnostic is present. Bring this behavior into the managed runner alongside its existing structured progress, then keep the raw log as an attached artifact. Capture the precise stage separately so compilation, publication and scenario failures remain distinguishable. [Process acceptance record](full-feature-acceptance-2026-12-03.md)

## Acceptance milestones for the investment

| Milestone | Demonstrate before expanding scope |
| --- | --- |
| Narrow planning and immutable inputs | A Process editor edit hits the warm path during unrelated replica activity. A schema edit invalidates every declared consumer, and a missing generated predecessor is reported before compilation. |
| Receipts and resumable acceptance | Re-run the same release plan after one interrupted browser case. Completed predecessors with matching inputs are reused. The terminal receipt identifies the failed prerequisite and all required outcomes. |
| Reusable product provisioning | Exercise one shared Process edit from two authenticated clients on a freshly provisioned local Hub. A failed component publication or denied author access is visible as a provisioning failure before any edit assertion. |
| Capacity and dispatch | Run the same action twice concurrently and observe one executor. Demonstrate bounded local fallback after a fleet admission failure and a clean run on each supported native platform. |

The milestones describe the broader proposed rollout. The Process pilot has delivered the changes below. End-to-end timing improvements across the project have yet to be benchmarked.

## Changes delivered during the Process pilot

| Observed source of wasted time | Change in place | Verified result |
| --- | --- | --- |
| A sealed source holder kept both a global plan slot and its full memory grant while parked. | Future Process captures end the global plan ticket after sealing and shrink the host grant while retaining the same owner and lane. | An isolated real scheduler and capacity gate kept the same 512 MB grant through admission of a second same-owner job and released it at source teardown. Five focused tests and 40 assertions passed. |
| Two cancelled native Cargo jobs stayed active until their owned process groups were stopped manually. | The managed build adapter now forwards scheduler cancellation into the issued invocation and owned Cargo child. | The fake Cargo child ran as a real isolated process, received termination and drained. The adapter refused to report success for its cancelled run. |
| A lockfile-only Cargo command entered the global build queue. | The adapter now classifies the parsed command before scheduling it. | Lockfile-only regression vectors, including a preceding global tool flag, reached the expected light path without contacting the injected scheduler. |
| A 110,000-line component log delayed diagnosis of the first compiler error. | The Process build wrapper now emits a bounded first-diagnostic receipt tied to source and exit code. | A replay of the failed WASI log identified the first `E0277` at line 110,595. Three focused parser tests passed. |

[Source capacity evidence](acceptance-source-capacity.md) · [Cargo cancellation and admission evidence](cargo-scheduler-cancellation.md) · [Process acceptance record](full-feature-acceptance-2026-12-03.md)

The Process pilot also isolated a scheduler identity failure. The warden suspended a compiler’s host-capacity wrapper for 117.7 seconds, and the scheduler marked its ticket lost 18 ms after resumption. The job had no recognized process identity. Scheduler admission now retains only verified process start identities, and the acceptance launcher retries one matching infrastructure loss against the same source. The next live preflight journal records the wrapper identity. The pause suite passed 17 tests with 37 assertions. A useful cross-layer metric is the number of warden suspensions followed by ticket loss or duplicate compilation, with an explicit target of zero for verifiably live paused runners. [Scheduler runner identity](🗓️scheduler-runner-identity.md)

Incremental benchmark acceptance, planning and fleet live-build launchers now pass the workspace through the environment and select the build CLI. Their focused checks passed with 10, 2 and 4 assertions. The shared incremental runner now binds the disposable workspace for `run` and `graph` while preserving the native command route. The two focused launch tests and the existing Python-oracle fixture test passed. Benchmark timing improvements still require an actual benchmark. [Owner dispatch regression](TYPECHECK-OWNER-DISPATCH.md)

Make the existing WASI acceptance profile available through the managed Cargo build and export its component through an explicit owned artifact handoff. Preserve the locked `wasm32-wasip2` graph, `wasm-prototype` flags, exact held-source cfg, component identity and publisher freshness receipt. The current publication invokes bare Cargo with a whole-command 4,096 MB grant. An equivalence test should compare the selected locked unit graphs, artifact imports and exports, source receipt, and mounted acceptance across both routes before retiring the whole-command path. Record per-stage peak memory, restored units, offloaded units and admission delays.

## Budget dependency stores by inode count as well as bytes

The only candidate Linux worker had more than 100 GB free before a dependency restore dropped its free inode count to zero. The automatic recovery recorded 790,666 entries in the dependency partition but its status replaced each collector outcome with the next phase. A dry run returned no eligible overlay, image or ticket output to retire.

Record both expanded bytes and expected inode use in dependency restore manifests. Before materialization, account for the new generation, the active generation and the space needed by recovery itself on the actual volume. Track bytes and inodes reclaimed by each owned collector using constant-time filesystem readings. Keep recent outcomes available during worker preparation so operators can see when leases or retention prevent reclamation.

A later worker-owned sweep ended with 65,565 free inodes against its 142,215-inode admission floor. The cache census counted 690,399 dependency entries and 428,369 Rust build entries. Those pathname counts identify where to investigate. The filesystem readings establish actual inode availability. The signed preview found zero eligible items across five classes, and the worker's dependency generation collector moved the reading by only two inodes during its pass.

Apply the manifest forecast to the dependency generation specifically. Reuse an existing verified generation when its exact inputs match. Reserve enough inodes for concurrent active generations and transactional staging before extraction, and report the active, recoverable and unverified portions independently. When retention leaves both the active generation and replacement required, route the derivative store to a provisioned volume with enough inodes. Keep the worktree and active source leases in place. Measure peak and steady-state inode use from the actual filesystem and report entries separately, including on filesystems where links can share inodes.

Measure the worker-ready rate after a cold restore and the time to recover at both resource thresholds. Test the case where disk bytes remain plentiful while the inode budget is exhausted. A restore should either fit under the measured budget or return a typed refusal before it starts expanding the archive.

## Use the managed Cargo component profile for publication

The Cargo profile policy already supports a lean WASI component configuration with size optimization, 16 codegen units, no incremental compilation and LTO off. It selects that configuration from an authored list of component packages. Neither Process nor Robotic is listed for the prototype mode today. The ordinary prototype component policy selects thin LTO. The current Process acceptance publisher uses a custom `wasm-prototype` profile with LTO off and expects the output at a fixed target path.

Qualify both packages for the existing lean prototype policy using a side-by-side fixture for the effective target and host settings, authored crate overrides, linker flags and component-size limit. Carry the exact compiler artifact path and invocation receipt through the managed build to the publisher. Use the existing locked graph, descriptor comparison and mounted runtime tests on that artifact before switching the publication route. This lets the component build share managed admission and unit-cache behavior with native builds while retaining the proof required for the mounted application.

## Compile cache measurement on current native runs

The live History, Viewer and Robotic descriptor logs report which inputs differ from the nearest cache candidate. A Python set count and a SQLite distinct count agreed for each observed log prefix.

| Native run | Distinct crates with an extern difference | Distinct crates with a difference in semio_framework_value |
| --- | ---: | ---: |
| History | 317 | 221 |
| Viewer | 288 | 200 |
| Robotic descriptor | 321 | 249 |

These are partial-run observations, and a single crate can report more than one difference. The published rows do not establish which producer change initiated the cascade or how many units a refactor would save. Use an owned Value leaf and a facade-neutral edit as the next two benchmark inputs. Compare exact feature sets, direct API imports, compiled-unit counts and link time before changing public package boundaries. A leaf-only edit should invalidate its actual consumers while unrelated Process owner tests retain their existing unit keys.

### Benchmark native prototype codegen granularity

The live Viewer compiler used `codegen-units=256` for several stdio crates. The selected Rust compiler child used one compiler thread. Its lane contained transient object names reaching codegen unit 255 for one BREP member, and a later sample found 37 object files for a different crate after the earlier files had rotated. These observations identify a candidate for measuring transient inode demand and compiler costs. They do not measure retained cache inode use or explain the Linux dependency-volume decline.

Benchmark the same native Viewer test target and an Editor owner target in isolated managed profile trials at 16, 64 and 256 codegen units. Compare cold compile time, warm hit rate, peak resident memory, peak transient inodes and link time. Prove matching runtime law results and measure the release variant independently before changing the shared prototype policy.

### Coalesce identical dependency generations before holding compiler memory

A Windows readiness dependency sync reported a 3,378 MB reservation before it began waiting for another live dependency-store owner. The storage wait path holds its resource-control context and has no explicit memory-grant downgrade. Give dependency synchronization an action identity that includes its exact generation inputs, platform and store scope. An equivalent waiter should follow the owner's verified generation receipt as a low-memory observer. Different generations should begin only after admission to both the dependency lease and the resource budget through a common acquisition protocol, so neither expensive resource remains locked while waiting indefinitely for the other. Measure held memory during the wait and failed owner adoption before rollout.


### Validate Cargo ownership before compiler admission

The native inventory job waited about 73 minutes before the launcher refused its package under the wrong workspace. Metal is explicitly excluded from the repository root and declares a separate workspace. Put the owning manifest, selected package, test target and lock in the lightweight action plan before entering the compiler queue. Reject a mismatched selection immediately and show the owning manifest. Tie that route to the same source generation consumed by the runner, so the execution still validates the plan after admission. Pilot this on the inventory crate and the nested Metal workspace.

### Make source capture completion observable

Bridge sealed its source before entering Cargo admission. A second controller was initially waiting for the whole Bridge owner to exit and would have delayed the Metal build until Bridge finished. Publish a distinct snapshot completion event with the cut and lease identity so dependent controllers can acquire their own capture as soon as the shared capture slot releases. If a capture times out, preserve the exact reason and make a no-Cargo retry safe. Build and test claims still require their own successful terminal evidence.

### Bind edit-health reports to the files checked

The Windows and macOS fleet setup work exposed repeated TypeScript reports whose check time moved while their actual input bytes could not be established. Record the checker start cut and per-file digests for reported diagnostics, then validate those digests against the requested action before applying a remote edit-health wait. Keep stale findings visible with their source identity so another agent can tell delivery lag from a current compiler error.

### Measure the scheduler from request to verdict

Split elapsed time into source capture, admission wait, useful execution, artifact transfer and prerequisite wait. Emit those intervals from the real stage transitions and identify any overlapping work. Include ready and eligible worker counts, requested versus peak memory by phase, compiler jobs and reason codes for gaps. The current Mac showed 41–56% CPU idle during two short samples while memory held at 15 GiB used and the issuer waited for a 1 GiB grant. A utilization target alone would select the wrong intervention. Compare policies on completed verified actions per host-hour, deadline latency and retry cost under the same benchmark mix. Keep machine-level figures alongside platform-specific stage clocks so memory pressure, platform availability and graph serialization can be evaluated independently.

### Distinguish readiness deadlines from verified build activity

The private authenticated Hub hit its six-hour readiness deadline while the inner Cargo action was still publishing build units. Track outer admission, snapshot and build phases independently. Give each phase a configurable hard deadline and an idle watchdog that extends only on authoritative, monotonic work counters such as completed compilation or cache materialization units. Preserve the exact finished action receipts on deadline or cancellation. A resumed run should skip verified completed actions and should show whether the prior timeout came from admission, compile, or runtime readiness.

### Measure full dependency overlap before planning cache reuse

Process and Robotic share a target directory. On the same held source, their locked plans agree on 822 of 826 Robotic unit field sets but only 95 complete dependency subgraphs. The independent locks choose different host versions of `syn` and `bitflags`, which spread differences into macro and parser consumers. Add a lightweight cross-lock graph comparison to the action planner and separately record real Cargo reuse by unit. Use that comparison to evaluate a coordinated resolution policy for shared host inputs. Preserve intentional per-component feature isolation and measure publication wall time before adopting an alignment. [Graph comparison](wasi-component-cache-overlap.md)

### Surface a nested action’s exact scheduler position

The Process TypeScript parent reported `door.script` while its Actor typegen child had an outer grant, owned a snapshot lane and waited over five hours for its inner scheduler slot. Carry the child scheduler ticket and wait reason into the parent's progress receipt. Separate process existence, lease ownership, host admission, and actual executor start in the status record. Test one pinned parent with a queued generated dependency and verify that the operator sees the exact child queue without inspecting process stacks or SQLite files.

### Measure executable WASI size before tuning browser packaging

The current 299 MB Process component contains about 278 MB of core code sections and 19 MB of data sections. The exact stripping rules used by publication would remove zero bytes from this build. Reducing the amount of linked code is the relevant intervention to evaluate. Use a function and crate size attribution on a separate measured build, identify which generic code and dependencies survive for each deployed feature, then test a smaller component or a tighter guest dependency graph against the same editor, Viewer, extension, publication and browser laws. Track raw and published byte size, link peak memory, transpilation cost and cold browser startup together.

### Bind compiler storage forecasts to usable backing

Metal obtained a forecast reservation for 15.7 GiB of writes and then saw a separate per-lane image birth refusal. Expose both states and the selected backing in one action receipt. At the point of admission, verify that a specific reusable lane or a new image can satisfy the action's minimum and that it shares the accounting volume with the reservation. When physical backing cannot be acquired, make the associated write reservation available to other actions on that volume until the job can retry. Validate the invariant under overlapping warm and cold builds, a home-backed fallback, and a competing producer that consumes host space.

### Separate compile artifact cost from final linked size

Between the current Process WASI build marker and its raw artifact timestamp, Cargo wrote or updated 755 target archives totaling 2.95 GB and 755 metadata files totaling 561 MB. The largest two archives were the Actor input decoder and wire, at about 112 MB and 111 MB. This is measured intermediate file size, not bytes retained by the final linker. Compare build time and final retained functions with a link map before changing those modules. The locked graph also reaches the 67.8 MB TXT tests-named crate through Process I/O, OBJ and TXT. Inspection shows that this crate exports the actual TXT artifact, codec, schema and app contributions, so its name alone gives no basis to remove it. Attribute production symbols and separate test-only helpers only where the actual symbol and runtime evidence support it.

### Scope dev generation to the declared playground build closure

The Process3D development receipt selects Process and four machine extensions, yet startup waits for a Draw graph generator from a workspace-wide missing-mount scan. Start from the exact boot components plus their emitter, renderer and runtime support actions. Resolve generated producers for that action closure and use the same plan to authorize and execute child commands. Recheck the plan on the held source and report any unresolved mount that belongs to the selected closure. Compare both warm startup and a clean checkout where a required generator output is missing, while preserving all five plugin and browser acceptance laws.

## Shorten the path from a plugin edit to dev startup

The Process dev launcher staged five plugins and then blocked behind the Draw graph generator. The child graph request had a 2,622 MB minimum while the request had 0 MB available above the host floor. Give each selected plugin and generator an explicit content-addressed input closure. Generate and cache the graph slice before starting plugin builds, and make the scheduler report the owning generator, its actual prerequisites and the current blocking reservation together. Measure time to first served URL on a warm single-plugin edit and on a cold machine.

Give Warden and scheduler a shared cross-language pause contract with a deterministic stale-read interleaving test. Carry the attempt ID and exact PID start identity through the scheduler expiry and Warden resume records so operators can correlate the event after log compaction. Run a fresh end-to-end startup import test for live CLI entry points independently of the native Hub build.

At the later local sample the governor saw 10 cores, a load of 6.24, 2,811 MB available under warning pressure and 6,357 MB of swap in use. Nine grants were active and four requests waiting. Additional ungoverned local work would compete for memory while the CPU still had headroom. Schedule graph generation separately from the native test owners and place eligible independent jobs on verified fleet workers.

Keep queue identity separate from an execution attempt. The Actor prerequisite spent over six hours queued, then an automatic resubmission by the same PID returned its work to tenth place and discarded the operator priority. Let a retry carry its original scheduling credit and explicit priority only when the supervisor proves continuity of the request, exact source and owned process. Give new submissions their own position and let priority expire with the original request. Measure elapsed queue age and reservations held by parents that are waiting for children, and release those reservations when the parent has no runnable work.

Measure how much of each source capture its build actually reads. The authenticated Hub captured 172,722 files and 1,712 MiB in 280 seconds before compiler planning. Use the already-owned source journal to build immutable snapshots incrementally, then verify the exact declared and compiler-discovered closure before accepting a receipt. Keep the whole-root capture available for new or opaque inputs. Report warm capture time and verified reuse across identical runs.

### Measure reuse from exact Rust cache keys

The active History, Centered Mesh and Metal traces show both true reuse and divergence. Cargo progress labels count wrapper hits as compilation starts. Compare exact lookup keys and attribute the first divergent dependency edge before combining native tests into a single build. The current root diagnostic includes the raw arguments that portability has already transformed, so it cannot establish a relocation miss. [Native acceptance cache overlap](native-acceptance-cache-overlap-2026-12-04.md)

### Use the same boot graph for both dev entry points

The configured Process3D boot component closure has no Cargo lockfile path to the Draw artifact. The direct route still asks for its generator from the global mount scan. The repository graph already models the variant’s selected component, renderer, support and font actions. Reuse that plan for capability declaration and execution, with exact source-mount validation where the compiler closure reaches generated files. [Process3D boot scope audit](process3d-dev-boot-closure-audit-2026-12-04.md)

## Preserve descriptor comparison evidence

The full Process WASI compile produced a 299 MB component. Its publication was denied by a descriptor mismatch after transpilation and probing, and the gate retained only the hashes. Preserve the already-probed descriptor pack, canonical JSON and input identity under the build attempt before enforcing equality. Compare the structured descriptor and report the changed contribution paths. Keep mismatched receipts unpublished. Measure how often this turns a second prototype bundle execution into a small file comparison.

## Keep cache diagnosis on its native read path

The full local cache report passed through source and implementation admission before reading the ledger. A Rust-only report took 3.386 seconds on a repeat, and profiling confirmed the Bun build-kernel route. The operation catalogue marks the command graph-free and declares the native cache status handler. Instrument native-handler fallback with the reason and the launcher implementation identity, then verify the deployed launcher serves shallow status through the native ledger. Use CLI wall time including startup as the benchmark, and test the under-pressure case with a populated mounted partition.

The installed macOS launcher is an 18.7 MB Mach-O. It lacks the literal cache-status progress marker from the current source handler and the native profiling marker. The observed fallback is consistent with an older installed launcher. Verify a fresh launcher build against the current route table before changing the handler or introducing another cache status path.


## Long-running builds during scheduler updates

A live capacity report during Process acceptance showed three active jobs on older-format grants. The new reader safely isolated and charged their full declarations, 1,536 MB for Demonstrator, 1,579 MB for Editor and 2,560 MB for the private Hub. The active Process dev command requested 768 MB through the new reader, while its emitter’s small compiler unit had reported zero memory granted during a host compression hold. The capacity report distinguishes these levels. No owner in that sample was safe to reap.

Pin the capacity writer, Warden and worker protocol for the lifetime of each host run generation. Publish new readers during the development loop and activate a new run generation after the existing allocations drain. Track time spent charging older live grants at their declared maxima alongside ordinary memory-pressure and fairness waits. Measure rollout impact on a real long-running Rust build and a new sub-1 GiB interactive dev request. Keep the current fail-closed rules for release artifacts and a single authority over admission.

## Count queued compiler wrappers separately

During a Process acceptance snapshot, both running Cargo jobs had `CARGO_BUILD_JOBS=1`, `SEMIO_COMPILER_PARALLELISM=1` and a visible `-j1` jobserver count. Their live Cargo processes still had 18 Demonstrator and 11 Editor Bun unit-wrapper children in a later process-tree sample. A nearby sample summed 820,640 and 524,368 KiB of wrapper RSS respectively; RSS can count shared pages more than once. The sample does not establish how many Rust compiler processes were executing.

Report queued wrapper, cache-restore and active compiler counts together with measured process-tree physical footprint. Reproduce the wrapper fan-out with a one-slot jobserver under a host guard before changing token accounting. If queued wrappers dominate pressure, move authorization and wait into the existing native broker ahead of full per-unit wrapper startup, retaining the current cache key, provenance and completion guards.

A follow-up read-only FIFO measurement found surplus bytes inside both active one-slot jobservers. The Editor endpoint increased from 11 to 16 unread bytes and the Demonstrator endpoint from 22 to 26 during the observation. They were distinct owned FIFOs, and both Cargo child environments still declared `-j1`, `CARGO_BUILD_JOBS=1` and `SEMIO_COMPILER_PARALLELISM=1`. The same Darwin query was calibrated on a private scratch FIFO using a separate O_RDONLY descriptor and returned 0, 11 and 0 after writing and draining 11 known tokens. The O_RDWR descriptor returned zero during that calibration, so measurements use a read-only descriptor. Live endpoints were opened nonblocking for inspection, and no bytes were read or written.

Internal jobserver acquisition is bounded by the configured slot count. Current surplus tests validate internal acquisition and channel replacement after the last client exits. The live surplus is visible to an active Cargo client before that replacement. The evidence does not identify the writer or establish that a replacement is safe while either build is running.

Neither Cargo process had the optional cache light-slot variables configured. The launcher creates each direct Cargo jobserver from the admitted local count and also exports that count to Cargo. The two retained unit-cache wrapper variants both use the same private compiler-pool implementation for a one-slot grant, and the retained native scheduler source says it keeps Cargo’s own slot while it waits. A controlled 25-package Cargo check now has a managed request. It starts with an empty one-slot FIFO and verifies that the observed compiler inherits the exact FIFO. Its unadmitted diagnostic script was syntax-checked only. The comparison will separate ordinary Cargo/filesystem behaviour from code reached only through the production wrapper.

The active Bun unit wrappers inherited the correct parent FIFO and the one-slot `SEMIO_COMPILER_PARALLELISM` value. Cargo passed its standard bare `-j` form to those children. The observed wrappers had not started native rustc at the inspection instant, so that sample gives no native child endpoint evidence. The controlled one-slot test is still queued and the live FIFO writers remain unattributed.

Three production jobserver tests passed with 33 assertions. They cover the internal nonblocking slot limit, the external-surplus fixture checked with the independent SQLite oracle, and restoration when channel replacement fails. These exercise the repository bookkeeping and final client handback. They do not explain why the live one-slot Cargo endpoints accumulated tokens before handback.

The wrapper grammar suite originally refused before test selection because import eagerly demanded Cargo scratch outside the checkout. The fixture and pipe-only checks can run independently. Cargo scratch admission now occurs only when a test actually calls the Rust probe. The physical empty-pipe test accepts the declared ticket artifact directory. The three focused checks passed with 72 assertions, including the independent Python oracle. The controlled Cargo baseline explicitly runs with the volume root as its working directory and writes into the ticket so the checkout’s `.cargo/config.toml` cannot affect the baseline. Its managed owner is still queued.

A read-only open-descriptor census within the two live build trees matched the original FIFO inodes. Each pool had one read/write descriptor in its Bun owner and two in its Cargo process. No sampled wrapper or native compiler held either original FIFO open during that census. This constrains the sampled custody, but a short-lived completed child could have opened and written the endpoint between samples.


### Separate source planning from long compile slots

Observed 2026-12-04 06:01 CET. The Process WASI source capture was first in the scheduler queue with a 1,024 MB request. Two long native compile jobs for the same owner occupied both per-agent slots. The TypeScript and Rust selectors apply the same class-blind limit of two, even though the capture releases its scheduler ticket once it seals the source. Increasing priority leaves that eligibility limit in force. The separate host admission still enforces physical memory headroom and the Warden state.

Add an explicit, bounded per-owner planning allowance to the shared scheduler policy. Run public source capture through that allowance with the same host reservation, pressure floor and custody guarantees. Give plans and compiles distinct admission diagnostics and measure the time between head-of-queue and first source capture. Exercise the same cases in Rust, TypeScript, and the independent scheduler oracle, including overlapping compile owners and an actual memory refusal.

The bounded planning allowance has been implemented and verified on a live Process source capture. Admission diagnostics remain a separate improvement. See [the implementation and evidence](process-scheduler-plan-admission-2026-12-04.md).


### Reduce the descriptor emitter’s native link closure

Recorded 2026-12-04 06:41 CET. The dev launcher rebuilt the Mesh model, Mesh engine and descriptor library. The descriptor executable reached the native final-link admission, where the observed cold estimate was 4,096 MB and the physical margin was 2,458 MB. The current component telemetry contains a descriptor-library observation of 343.4 MiB. It contains no descriptor-binary observation. The library measurement cannot size the executable’s link.

The descriptor emitter directly depends on the framework and OS kernel facades. Its guest contract and interpreter runtime each directly require both facades, so changing only the emitter’s imports leaves those dependencies reachable. Use the existing manifest, wire pack and Actor budget owners as the lower boundary of the guest contract, then measure the exact native unit graph and linker peak of the normal emitter target. Keep the existing component instantiation and descriptor equality gates while evaluating the smaller closure.

## Process pilot implementation order · 2026-12-04 08:46 CET

1. **Reuse one verified source plan across the requested owner tasks.** Add a schema-defined ordered list of exact project, target and configuration pairs. Resolve the graph once and expose per-owner terminal events, including the source and artifact identity. Typecheck can commit each owner receipt while preserving fail-fast behavior under cancellation. The current CLI expands project and target combinations and the Process check discovered six stale owners before starting a nested 178,286-file capture. Reuse an issued source lease only through the normal owner API. Benchmark one small package edit, one shared generated owner edit, and one unrelated replica edit. [Current typecheck trace](typecheck-owner-generation-trace.md)

2. **Make descriptor checking independent of the full runtime test link where the declaration permits it.** Give the descriptor owner a scoped import and generated-input manifest. Compare its result with the component browser probe on the same held inputs. A native Process freshness executable was about 1.52 GB after a 70-minute prototype compile. A proven dev emitter build produced a 15.24 MB binary, and a later rebuild was triggered by one generated schema index change. Measure the narrower native artifact and cold source path before replacing the native gate. [Freshness gate evidence](process-native-descriptor-freshness-gates-2026-12-04.md) · [Dev startup evidence](process3d-dev-boot-closure-audit-2026-12-04.md)

3. **Move phase diagnostics and restart ownership into the build API.** Record graph capture, admission, compile, link, publication and test as separate phases, then keep the selected action identity through the transitions. The Process WASI compile took 90m 27s and produced a 296,334,950-byte component. Viewer lost a Cargo child to memory pressure and recovered under its original owner. Future agents should be able to attach to that owner and inspect its completed work without parsing writer queue lines or starting another build. Score completed actions per host-hour at the existing guardrail. [V9 artifact evidence](process-v9-wasi-artifact-2026-12-04.md)

4. **Budget and instrument the physical worker dependencies before expanding fleet use.** Preflight both free bytes and inodes against the projected dependency image. Report per-stage work and terminal ownership independently of a busy publication loop. In the latest sample the Linux worker was 261,034 inodes below its tools-stage requirement. The longest observed Windows batch took around 25 minutes for eight changed bindings. Bench cold dependencies, resumed bindings and an unchanged store on each native platform before changing the readiness thresholds. [Fleet evidence](process-v9-admission-and-fleet-2026-12-04.md) · [Windows binding audit](process-windows-binding-allocation-audit-2026-12-04.md)

### Derive browser acceptance publication from the playground boot graph

The V9 Process preview accepted the Process and Robotic receipts, then returned 503 for Wood, Concrete and Metal. The browser loaded those required extensions from its boot graph, while the ticket publisher checked a two-component list. Extend the normal release and dev entry points to use one declared owner closure for the playground, renderer and profile. Each owner should deliver a source-bound component receipt, installed byte identity and served descriptor identity. Commit an activation only when the complete closure verifies, then have the browser scheduler require that activation receipt before requesting a run grant.

Measure number of component builds, number of partial activations refused, and minutes spent by browsers that reached startup with a missing required module. The V9 run gives a baseline of three missing extension generations and one World scenario that reached its assertions before the console gate reported the deployment problem.


### Carry a single locked graph through component admission

The retained material recovery first requests a 1,024 MB preflight. That command produces a Cargo unit graph and discards it. Its actual compile then produces a second locked graph, runs the exact component-owner validator and saves the graph before the compile starts. The Wood preflight has spent over forty minutes waiting in admission, so duplicate graph acquisition adds visible lead time even when graph generation is short.

Make the graph a reusable, receipt-backed input from planning to compilation, bound to the exact snapshot, Cargo lock, toolchain, selected package, target and compiler profile. The compile must still verify ownership and treat a different graph key as a new plan. Report separate queue times for graph admission and compiler admission, and count graph receipts reused per multi-component playground build.

A subsequent source read found the shared build driver had moved validation to preflight and now saves that graph. The compile stage currently trusts that the preceding preflight happened. The remaining improvement is passing a verified receipt through the normal compile entry point, with regeneration inside its existing admission when the exact proof is absent. This preserves the graph gate for both the grouped run and a directly requested build.


### Preserve evidence when the scheduler loses a runner

The previous Bridge and catalog scopes reached the script running stage after capacity delays, then each printed runner loss. Bridge had spent 2,911 seconds waiting for memory and catalog about 44,273 seconds waiting for capacity. Their result receipts show zero suites. The logs do not identify the runner process or its terminal event, so there is no evidence to distinguish a dead child, a stale heartbeat or an infrastructure cancellation.

Include the scheduler job and lease IDs, runner PID and process birth, last heartbeat, terminal event and any matched Warden decision in the result. Use that result to decide whether to recapture sources, retry worker setup or recover a lease. Track repeated infrastructure exits separately from test failures and publish their wall-clock cost.

### Measure Cargo planning by invocation

The managed Hub run lost its Cargo planning child at 788 MB during critical host pressure, while its root was booked for 768 MB. The Metal run lost a different planning or build helper to the same compressed-memory alarm even though that helper was below its grant. Record the capture kind, argument digest, elapsed time, child and tree peak memory, grant, and terminal governor decision together. Use those observations to budget graph capture separately from Rust compilation and to distinguish a booking shortfall from host-wide pressure. Collector memory and scheduler writer queue rotation are insufficient evidence of this failure. Start by instrumenting the existing capture boundary and comparing cold and reused graph receipts.

### Distinguish the three scheduler waits

During this Process run the writer messages repeatedly showed position 1 or 2 while the separate job ledger showed 14 queued tasks and two running under the same owner. The scheduler policy allows two concurrent jobs for that owner. The host-capacity ledger independently reported a memory-constrained budget. Keep these separate in progress reporting. Include the writer transaction or job ID, the owning process identity, the active admission layer and reason, and time at that layer. Test estimates with the native job ledger and do not infer ability to admit a compile from available disk space or a quiet writer queue.

### Keep compiler-dispatch memory proportional to admitted work

The managed native run configured one Cargo job yet accumulated dozens of compiler wrappers. The private FIFO reproduction confirmed that timed-out reacquisition could leave an extra token. The shipped offload path now retains the implicit token while remote execution is pending, including through local fallback. The delayed-refusal regression exercises the real offload command with synthetic transport. Measure live wrapper memory, admitted local compiler count, fleet light-slot count, fallback duration and cache hits separately. Any future implicit lookahead needs a supervisor that owns the borrowed token through cancellation and can prove that its Cargo jobserver still exists. Expose configured light slots and observed wrapper counts in build diagnostics.

### Validate the complete component lock set before compiling

The successor Process browser pipeline checks every selected component lock against one held source before compiling. It reuses the admitted graph receipt when the actual command, source, toolchain and compiler environment still match. The five V10 checks passed on one cut after Wood and Concrete were repaired. The final Wasm target is separated by source tag while the intermediate Cargo build directory stays shared. This avoids overwriting a running candidate’s build output without duplicating the intermediate cache. Measure fresh admission time, reused graph receipts and final artifact verification separately.

### Track compiled units and the remaining critical path

The live Process WASI build printed 757 distinct package-name starts, all matching the locked graph. The graph contains 845 distinct package names but 1,043 units. The final component crate had not started at the sample. The log did not provide structured completion, cache hit or per-unit elapsed-time records, so subtracting the counts cannot produce an ETA.

Have the managed Cargo owner join compiler artifact and build-script completion events to the locked graph using the full unit identity. Record scheduler waits, cache outcomes, compilation and component link durations independently. Forecast the remaining critical path from measured equivalent units, with the elapsed link and browser stages reported separately. A fixture should include repeated packages built for host and WASI, fresh artifacts, and an interrupted build with started but incomplete units. Test accurate counts and suppression of the ETA when comparable observations are missing.

### Publish reusable developer-tool artifacts through the fleet

The Darwin prototype descriptor emitter must arrive as the binary and its managed artifact receipt. The signed fleet operation catalog can adopt a graph generation and has no corresponding descriptor build or artifact adoption operation. Compiler-unit offload serves a different cache boundary. Add a signed builder operation for the declared host tools, returning the normal artifact receipt and content-addressed bytes keyed by sealed source, toolchain, host architecture, target and build profile. Verify the receipt at the same local acquisition path dev already uses so warm developer hosts consume the verified artifact without rebuilding its native closure. Preserve local compilation for an unavailable or inadmissible worker.


### Admit smaller critical-path work while large requests age

The next Process source capture requested 1 GB and repeatedly waited behind a 4 GB dev request. During that interval the system sometimes had room for the smaller reservation. The coordinator used the existing priority control for the source request, which later admitted when memory pressure cleared. Add fit-aware queue selection with bounded bypass and a deadline or reserved headroom for aging large jobs. Keep the pressure floor and the admission accounting active. Record runnable headroom and the explicit reason a fitting request is delayed.

### Hold one artifact source through its consumer graph

The grouped V10 preview shutdown released the source lane while mounted Viewer and Chromium still needed its manifest and descriptor files. The snapshot pruner considers unleased lanes under both age and surplus rules, so an intact directory at a single observation is weaker than custody. Model browser completion and custody completion as independent scheduler events. Let the original lane owner await all registered exact consumers, and make cleanup follow the custody event. Keep asset proofs bound to the immutable artifact digest so repeated handoff checks can verify local receipts while a preview is between reservations.


### Isolate published products and preview instances by candidate

V11's isolated raw Cargo target does not isolate its browser publication. The Process publisher still names one prototype module tree, one Preview2 vendor and shard-worker location, and one conversion work directory per plugin. Activation likewise targets one prototype React Process runtime. Those shared paths mean V10 and V11 cannot safely publish or activate independently even when their builds and ports are separate.

Reuse the framework's source-cut product roots and authenticated serve-instance roots. Thread one candidate identity through module publication, conversion work, vendor and shard support, activation, Vite, and cold and browser verifiers. Stage and verify each candidate before its own atomic activation. Bind the preview port lease and serving roots to the instance, and retain the sealed source until consumers exit. Verify the design with a two-candidate test that publishes and serves both versions in parallel, checks the exact served bytes per instance, and exercises failed activation and cleanup without altering the other candidate.


### Execute signed native checks from authenticated held source offers

The native request carries an expected source digest and proves it against the worker's local checkout. A worker that is ready may still be unable to reproduce an older held candidate after the shared replica advances. The compiler offload layer already builds and transfers bounded content-addressed input trees. An end-to-end native offer should bind the issuer, operation nonce, exact cut and selected-source identities to a verified bounded tree and retention lease. Materialize that tree into a private worker root. Verify the selected files before and after the test and sign the source, platform and terminal result together. The existing native route does not accept overlays, and should retain that property.


### Measure link cost independently from compiler offload

The native Process descriptor test compiled 489 of its 1,057 units off-host and still spent significant time at a memory-constrained local Apple linker. Its prototype-native profile already disables debug info and uses 256 codegen units. Measure local link RSS, duration, and input count separately from compiler work. Evaluate a lower-memory link configuration against the same source-bound native result before changing the profile.

The current WASI acceptance route has a different locked profile, isolated target and publication evidence from the managed component build. A compiler offload qualification should preserve its exact flags, dependency graph, held source, final linker behavior and artifact receipt. Native compiler offload success does not prove that the WASI route can be substituted unchanged.

The measured V11 Process WASI command took 80 minutes 25 seconds. The final crate took about 3 minutes 42 seconds, with roughly 25 seconds from the observed linker launch to the artifact timestamp. For this profile, prioritize dependency reuse and admission latency. Track peak link memory independently, since a short stage can still determine whether the build fits. [V11 Process timing](v11-process-component-link-2026-12-04.md)

### Serve verified components without rebuilding the startup closure

The ordinary dev command can refresh shared browser components during startup and activation retry. The authenticated source-cut path protects acceptance publications and currently rebuilds the selected boot closure before opening a listener. The next step is a read-only serve entry point that accepts a complete source-cut publication receipt, validates source digest, module bytes and activation identities, and creates a per-server instance from those verified inputs. Development can then open a known-good fixture immediately while the producer builds its successor, whose publication and activation have their own receipts. Add a concurrent integration law that holds an older browser instance across a successor publication and verifies both source identities remain independently readable. [Current dev startup and isolation evidence](dev-parent-reservation-audit.md)

### Give library code and test code separate package ownership

The locked Process WASI graph resolved three production library units from test paths. Model the intended ownership in package generation and validate the graph in CI. Keep production codec and app exports with the owning artifacts, and keep oracles and fixtures in test-only entry points. Measure the reachable graph and timed builds after the separation, since relocating runtime modules alone cannot make them cheaper to compile. [Locked graph evidence](process-wasi-runtime-test-taxonomy-2026-12-04.md)

### Expose unit-level waiting in build status

The native Viewer run spent 184 seconds inside one successful build-script miss while host capacity reported no unit waiters. Emit separate elapsed time for remote offload, local compile-slot acquisition, and execution, with the owner and lane. Distinguish that admission from the top-level scheduler and memory gate in status. Use those timings to determine whether to tune slot handoff, remote fallback, or compiler execution. [Viewer unit timing](viewer-native-unit-wait-2026-12-04.md)

### Reuse one admission for sequential material builds

In the V11 run the Wood extension waited about 6 minutes 47 seconds for memory admission and its Cargo command finished in 34.35 seconds. For a future run, hold one normal reservation for Wood, Concrete and Metal when they share the same memory and CPU budget. Run the existing per-component build under that live grant and preserve each locked graph, source stamp, isolated artifact, and terminal status. Verify cancellation releases the shared grant and that a failed component prevents publication. [Material timing evidence](v11-material-component-links-2026-12-04.md)
