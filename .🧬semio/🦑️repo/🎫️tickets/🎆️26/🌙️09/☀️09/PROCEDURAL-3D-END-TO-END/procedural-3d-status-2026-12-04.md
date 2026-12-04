# Procedural 3D status, December 4

Updated at approximately 18:46 UTC.

The WGPU renderer has passed the canonical current-source check. The React dev command has captured source cut `c8ab41b2bf99` and published its browser support. Generation3D still needs a verified serving URL and a mounted acceptance run.

## Dev launch

The canonical React job `procedural-3d-react-cut-native-16` published Flow for checkout `e10a20dff566`. Native generation `weMqcEG` compiled 1,058 units, linked Flow and completed all 11 stages with zero failures. Independent checks matched all 6,962 component source inventory entries to the sealed checkout, matched the raw Wasm to its receipt, and checked all transpiled output hashes after accounting for the browser vendor import relocation.

After that publication, a live scheduler schema edit stopped the previous process before its second component. The prepared driver now selects the scheduler from the same sealed checkout as the component. React attempt 17 proved first-pass scheduler admission on checkout `42563c5c9146` and reached 1,056 units in 79.2 minutes. It stopped before staging because Flow’s generated DAG and dispatch code needed a direct value dependency. The manifest and lockfile now record it. React attempt 18 reused the held compiler lane and published Flow from the sealed checkout `4acf73ae8b54`. Cargo exited successfully. Native generation `w4rbfDk` finished 1,058 units and all 11 stages in 71.6 minutes with zero failures. Independent checks matched the 334,098,385-byte Wasm to its receipt, all 6,326 component source entries to the checkout inventory, and all 34 transpiled files after accounting for the vendor import relocation.

WGPU attempt 08 completed Cargo and produced a 150.9 MB renderer Wasm in a held compiler lane. The provenance seal stopped the run before binding and publication. The file observer now charges each cumulative progress delta once. Attempt 09 received its 6,144 MB grant and completed Cargo. Source verification detected a window-config edit. The warm retry stopped on an unresolved `epoch_close_birth_ticket` method. The shared source gained that implementation. Attempt 10 completed Cargo, sealed provenance, ran wasm-bindgen, and published two browser files. The issued current-source witness returned true. Neither renderer has issued a serving URL.

## Fixes and verification

- Added the canonical prepared-source route for Generation3D React. It supports a one-component-at-a-time native build in canonical order and retains the issued source and emitter checks.
- Updated the exact Math and Hub Cargo lockfiles via their offline repository update commands. The updates selected zero new registry versions.
- Removed two confirmed dangling dependency publication links and reclaimed two retired snapshots and 7.85 GiB of isolated requester compiler intermediates. The requester’s final output directories were preserved. The host had 47.8 GiB free after the Flow publication.
- Connected scheduler limits to existing learned memory estimates. The scheduler and learning suites passed 41 tests with 335 assertions, and the normal CLI launched a child using an isolated queue.
- Distinguished stale preparation code from changing data. A real retry restarted itself after its resolver-lock implementation changed. The focused custody, subprocess wire and implementation-restart suites passed 15 tests.
- Restored the source-cut flag position check at the root request parser. All four route tests passed.
- Fixed two reproducible compiler collection defects that put held work at risk. Pressure planning excludes restart-held lanes and the removal claim rechecks current holds. Eleven focused tests passed with 75 assertions.
- Restored Flow’s declared workspace value dependency for generated code. Cargo metadata reproduced the missing edge before the fix and confirmed the restored direct dependency afterward.
- Fixed WGPU’s physical provenance budget accounting. The regression and digest memo suites passed 12 tests with 59 assertions.
- Fixed WGPU’s compiler receipt limit. Compiler setup now uses the smaller of the invoker’s transport limit and the 128 MiB Cargo receipt limit. Six focused tests passed with 1,813 assertions. The repaired admission allowed WGPU to finish Cargo. Its publication still depends on a successful provenance seal and binding.
- Updated the renderer descriptor test to match the authored Generation3D app actions and list/form window ownership. SQLite independently checked 16 action declarations, and the normal DOM-aware Vitest route passed all 17 tests.
- Bound the prepared driver’s scheduler source and Cargo configuration to the held checkout for preflight and wrapper admission. A targeted test reproduced the live-tree mismatch. Both related suites passed 15 tests with 116 assertions, and offline Cargo metadata accepted the actual captured scheduler manifest. The replacement React run published Flow. Its second pass selected the same checkout and admitted the scheduler from it, then received a three-core compile plan. The new generation is `wZn9EJk`. Its Cargo graph identifies `semio-hub-procedural-component` as the root of 1,266 units. The pass published Procedural after 1,251 compiled units and all 11 stages in 70.5 minutes with zero failures. Independent checks matched the 227,150,706-byte raw Wasm to its receipt, all 7,878 source entries to the held checkout and all 34 transpiled files.

- Fixed runtime closure traversal so an extension’s shallow host reference cannot hide dependencies reached later through a full reference. An app-scoped host can also expand when the same host is requested as a full shell. Bun and Node checks passed with 40 assertions, and an independent SQLite graph traversal agreed on all nine fixtures. The production resolver returned the same 13 Generation3D components from the captured catalog before and after the edit.

- Updated the build-unit pressure collector to honor a restart hold during planning and take the lane claim before deleting. The actual collector had removed WGPU intermediates during the Procedural build. The surviving final raw Wasm retained its recorded checksum. Tests reproduced the original issue and covered a hold issued after measurement. The collector, lane and restart-hold suites passed 35 tests with 1,416 assertions.

## Next milestones and timing

React needs the remaining boot component receipts, an owned serving URL and both mounted browser probes. The active catalog resolves both the boot and full Generation3D closure to the same 13 components. The command builds the boot set before serving. Flow and Procedural were verified on the preceding source cut. The Playbook pass used the same source cut in native generation `wAvScqI`. Its Cargo graph contains 1,051 units. The pass compiled Playbook’s main crate and reached 1,035 completed unit records. Its thin-LTO component link waited for physical memory. The broker grew its grant, and the host still fell below the link estimate plus its safety margin. Playbook now selects the existing lean prototype profile for future invocations. All 19 profile tests passed with 1,012 assertions. I cancelled the stalled React reservation after nearly six minutes of final-link waiting and queued attempt 19 under the updated policy. React attempt 19 then stopped when a newly declared derive workspace directory was absent during preparation. React attempt 20 received its grant after WGPU completed. It captured `c8ab41b2bf99` with 176,157 files and the newly present Value derive workspace manifest, passed overlay preflight and published the browser support shims and shard worker. The captured Playbook profile selects the lean prototype link. Flow has entered Cargo on the retained lane. Comparing the previous receipts to the new cut found 33 changed Flow source entries and 34 changed Procedural source entries. WGPU has a source-current renderer publication. Its normal dev launch still needs current components and mounted probes. A fresh check found stale shared publications for Flow, Procedural, BRep and Math. Acceptance covers authored examples, geometry, interactions, history, Generate, Viewer, export, import and reload.

There is no reliable serving or completion time. The remaining component and browser work could take hours at the measured pace. Flow took approximately 72 minutes on the new cut, compared with 143 minutes on the preceding successful cut. WGPU attempt 08 reached raw Wasm in approximately 30 minutes from Cargo admission. Attempt 10 has since finished source validation, binding and publication. Scheduler source custody and physical memory availability determine when the next compilation can make progress.

## Resource use

This host has 10 logical CPUs and 16 GB of RAM. React attempt 18 started with a 5,120 MB host grant. WGPU attempt 10 completed under a 6,144 MB host grant. A live WGPU sample showed two Rust compiler processes each consuming about 94% of one core and about 1 GiB of resident memory, with further compilation work active. The Flow pass used one Cargo job to leave headroom for codegen and linking. The procedural pass received a three-core Cargo plan. The native broker has mostly run one Rust compiler at a time under its memory budget. React reserved 8,969 MB against the scheduler’s 14,336 MB ceiling. WGPU released its 6,144 MB scheduler slot after publication. The two heavy jobs cannot fit side by side under these reservations. Terra agents completed several implementations and audits before further dispatch hit the usage limit. The latest fleet report listed 15 ready workers and zero idle workers. The tested Darwin and Linux candidates declined the portable verification request. React used verified fleet cache outputs where available, including eight reported cache hits during the Flow pass. At the latest sample React held a 5,120 MB host grant and used about 3,044 MB, with 1,242 MB spare above the floor and existing reservations. WGPU completed publication in roughly six minutes after physical admission on the final warm retry.

## 19:28 UTC check

React attempt 20 is active. The managed job owns a 5,120 MB host grant and reached 642 completed native unit records with five reported fleet reuses. The Cargo log showed no error-level diagnostics at the prior check. No TCP listener was present. The host had about 34 GiB of free space. The Rust linker, component publications and mounted browser checks still determine the launch time.

The WGPU raw file and both browser output files still matched the verified attempt 10 receipt. Four of 4,555 workspace source file entries in the linked compiler receipt now differ from the live tree. The earlier current-source proof is therefore historical. The first witness retry stopped at a missing framework export. After the startup repairs, an issued witness returned `current:false`, and all nine browser evidence watcher tests passed. The WGPU lane was placed on a fresh hold through the repository's existing lane function.

The ordinary WGPU launcher reads the shared browser component root. React's prepared-cut publications are in a distinct source-bound root. WGPU must pass its own current-source check and verify its ordinary shared boot components before serving.

## 19:33 UTC follow-up

The new issued WGPU witness confirmed `current:false`. Attempt 11 is queued through the managed 6,144 MB capacity gate with the previously verified binder. React's outer scheduler process lost its pause evidence, while its capacity grant, dev launcher and Cargo child remained live. The React pass reached 687 completed units and had no error-level Cargo diagnostics. The host gate keeps both heavy jobs from exceeding current physical headroom.

The repository CLI can start again after scoped repairs to run output, image recovery and pinned graph routing. The three browser evidence suites passed nine tests. Cargo preparation now treats a missing path as a concurrent edit only when the same attempt had already observed it. Its focused SQLite fixture passed 36 assertions. The running React process predates that preparation fix.

[Repo startup repair](repo-startup-repair.md)

[Cargo disappearance regression](cargo-disappearance.md)

## 19:37 UTC follow-up

The existing React launch reached 733 compiled Flow units and five fleet reuses. The capacity wrapper, dev process and Cargo child are alive. The scheduler records the original outer runner as lost and provides no attach command. The physical grant remains visible, and the managed WGPU retry has waited 246 seconds for memory. No React duplicate was started. The focused Cargo source disappearance test also passed through the repaired repo tool entry point with 36 assertions.

## Development speed

The priorities are to reuse proved preparation outputs across workspaces, build from immutable source cuts with explicit producer identities, and reserve disk and link capacity before starting a large dependency build. Prepared dev also needs a stable scheduler source and replayable, source-bound component receipts so a later framework edit cannot invalidate finished work. A qualified fleet worker should publish source-bound results and receipt evidence. Keeping compiler lanes through recoverable stops and publishing lightweight scheduler and fleet telemetry would let the next agent distinguish progress from repeated preparation or a stranded process.

[Detailed acceptance evidence](📓️codex-acceptance-2026-12-03.md)

[Development-speed review](development-speed-review-2026-12-03.md)

## 19:52 UTC follow-up

### Procedural 3D progress

The canonical React dev launch remains alive and has compiled 871 of the 1,074 units in Flow's Cargo graph, with five additional fleet reuses. The selected cut still has no published Flow component. React startup requires the rest of the 13-component boot selection, followed by the browser journey and export/reimport checks. There is no verified dev URL yet. Flow is the next observable milestone. Its recent progress is uneven, so the remaining unit count cannot establish a finish time for either Flow or the full journey. WGPU still needs an exact current renderer result, activation and the browser checks.

### Problems fixed and remaining risks

The earlier WGPU attempt produced a verified renderer. Live input changes subsequently invalidated its currentness, and a fresh attempt remains queued for 6,144 MB. The existing React scheduler runner was lost while its host capacity grant and the Cargo child continued. The fresh WGPU attempt and the existing React build are each represented by one live process tree.

Managed Cargo preparation now proves manifest, configuration, producer inputs and workspace discovery against the held source cut. The React prototype dev entry supports an explicit retained cut, and a real held-batch test verifies that it reissues proof and stops on the first immutable mismatch. Ordinary live-source churn still retries. The two custody suites passed 7 tests and 83 assertions. The combined routing suites passed 6 tests and 78 assertions. The new route has batch and request test coverage. A separate rerun of the custody, retained-batch and retained-route tests passed 9 tests and 100 assertions. The active React process predates these fixes. A retained launch still needs the full browser artifact receipt before it can safely skip completed components.

### Resource use

Native builds remain the fallback while fleet execution is being developed. The React dependency pass recorded five fleet cache reuses. Native agents handled implementation and independent audits while Cargo ran. The 16 GB host had about 2.1 GB of spare capacity under its admission policy at the latest check, against the 6 GB WGPU request. Disk had about 33 GiB free. The limiting resource for starting WGPU is safely available memory. The React compile is currently using a one-job grant, so total CPU use can vary substantially. Running duplicate compiles would compete for this grant and disk.

[Retained source cut evidence](retained-cut-evidence.md)

[Development-speed review](development-speed-review-2026-12-03.md)

## 20:08 UTC follow-up

Flow has compiled 1,022 units and reused 73, including ten from the fleet cache. The component has not published. The WGPU renderer request and the React acceptance watcher are still live. The fleet snapshot reported 16 ready workers but zero idle and zero working, with eight worker exceptions and several timed-out health/status readers. The fleet report did not establish an eligible executor for the queued renderer. Native work remains owned and advancing. The physical broker had about 2.6 GB of spare memory at that sample, against the 6 GB WGPU request.

The WGPU-only mounted launcher passed its policy and cleanup checks. Port 6118 was unoccupied on preflight and the supervised launcher can keep the dev server running after acceptance while its live tool session remains open. Actual launch still needs the current renderer and host capacity. The durable per-component completion record is being implemented with producer-owned model identity, the browser artifact reader and the browser byte receipt reader.

## 20:18 UTC follow-up

Flow reached 1,046 compiled units and 73 cache reuses. The dev, Cargo, WGPU wait and browser watcher processes were alive. The workspace volume had 29.7 GiB free, above the authored 25 GiB soft watermark. The separately mounted products and Rust cache images had 24.79 GiB and 27.82 GiB free in the independent sample. The cache owner had selected no eviction. No snapshots, products or cache entries were removed.

The ordinary WGPU entry has a 768 MB base process grant. Its renderer build currently lacks the per-unit component scheduler, even in a one-job invocation. There is no verified basis to replace the live 6,144 MB renderer request with that base grant. The queued native request therefore remains in place. The follow-up is to give the renderer fallback its own managed phase admission that releases before serving.

## 20:30 UTC WGPU boot preflight

The ordinary WGPU route selects a 13-component boot closure which equals its full selection. A fresh run of the same prepared check found zero eligible shared modules. Flow, Procedural, Flow BRep and Flow Math had owned browser publications but their source receipts had drifted. The seven other Flow extensions, Playbook and its Procedural module had no staged publication. The existing WGPU activation also lacks nine required components. The catalog declares no additional Generation3D engine binding. This is a read-only source and activation preflight, without starting a second WGPU command. The WGPU renderer Cargo pass was still live after 490 seconds, with 378 compile notices and no errors seen in its raw log. The fresh React retry was still queued.

## 20:52 UTC admission check

The two retry handles and React acceptance watcher are still live. The React host request remains queued for 5,120 MB after approximately 14 minutes. WGPU is first in the scheduler queue. The host showed 7,237 MB available before its reserve and accounting charges, with negative 739 MB effective admission headroom. Two other live build trees were still consuming memory, and one independently sampled descendant was actively using more than two CPU cores. They were left running. The fleet worker status reader timed out after five seconds, and its partial report showed 15 ready records and zero idle workers, so it did not identify a qualified remote executor.

## 21:37 UTC follow-up

### Procedural 3D and dev serving

React retry 24 is still running the prepared dev entry under its 5,120 MB host grant and a one-job Cargo limit. Its watcher remains attached to the exact owner. The run has not produced an admitted source cut. Prior passes restarted on live changes to Cargo preparation inputs and the warden implementation, so the prior 1,057 compiled Flow units do not measure progress on this retry. Their compiler lane is held through 22:06 UTC for potential reuse. WGPU retry 12 remains queued at position two for a separate 6,144 MB renderer phase. Its previous compiler attempt rejected outdated GPU call sites. Neither route is verified serving. A finish time remains unestablished until React admits a source cut or completes live preparation and WGPU gets its grant. After that, both hosts need a full component activation and a browser journey through both roles, all nine examples, and export and reimport.

### Repairs and validation

The plugin macro prelude and GPU frame callers passed focused checks. Held Cargo batches now verify their live scopes and replan stale batches before handing work to the completion callback. The workspace manifest writer avoids order-only member churn. The updated acceptance suite passed all 16 tests across five files. It now creates a genuine disposable cut and checks exact digest acceptance, rejection of a wrong digest with the same prefix, and rejection of changed fixture bytes. The browser proof resolves the selected catalog explicitly and checks the authored closure. These acceptance checks validate the evidence readers. The live browser journey remains pending.

### Resources and anticipated bottlenecks

The machine exposes ten logical CPUs and had 29 GiB free on the workspace volume. The active React job occupies the only grant available for these two builds under current scheduler reservations. This workload is not saturating all CPUs during preparation. Concurrent native agents have repaired code, reproduced failures, and independently audited the evidence while managed builds run. Previous fleet cache hits helped Flow, but recent status has not identified an eligible remote executor. WGPU queue admission and React preparation churn remain the immediate risks. If the current prepared React attempt exits, the supported live dev route can share the ordinary component cache with WGPU and retain the same browser acceptance requirements.

### Development speed

First, capture immutable inputs before running Cargo preparation on a writable derived checkout. Seal the prepared result with an explicit recipe and input identity. Second, publish source-bound component completion receipts so either dev host can reuse finished work after a restart. Third, acquire memory and disk reservations per build phase, especially for the renderer and linker, and release them when serving starts. Finally, report current build phase, queue cause, eligible remote executors, and reusable cache evidence in one status command. These changes address the churn, repeated proof work and opaque wait states seen in this run.

## 21:41 UTC follow-up

React retry 24 has now exercised the new held-batch validation in the real launch. It rejected a stale value snapshot reader manifest that had gained the snapshot-source-handback test target and began a fresh batch. The current attempt, its browser watcher, and WGPU retry 12 are still live. The React log has not yet admitted a cut. WGPU remains second in the scheduler. Its 6,144 MB request plus React's learned 8,969 MB reservation exceeds the scheduler's 14,336 MB cap. A bounded fleet poll did not identify a qualified renderer executor or prove that a smaller local reservation is safe.

Fourteen additional acceptance checker tests passed, including owned dev cleanup, WGPU pixel change, React history, and both export evidence readers. Strict Ajv exposed a portable schema flaw in the dev request conditions. The source-cut conditions now declare the existing required keys locally, without changing route policy. The focused real request and independent Ajv tests pass with 35 assertions. The full graph-free cold-entry test was stopped during repository-wide scanning. It did not establish an application launch.

The first 200 log lines after the live batch replan include four schema generator invocations. Each scope independently prepares and deduplicates recipes only within its own closure. Reusing the schema output across scopes requires proving the producer context and current inputs and outputs under the batch lease. Matching its log label or catalog digest alone cannot establish that proof.

[React cold-entry audit](react-normal-cold-entry-audit.md)

[Cargo preparation repetition audit](cargo-preparation-repetition-audit.md)

## 21:46 UTC follow-up

React reached batch replan 2 on a Generation3D manifest change, then reported a changed tool authorizer input and started the fifth bounded source retry. At this sample the owning launch and browser watcher were still live. The run has not admitted a cut. WGPU remains queued at the outer scheduler and there is no listener on port 6118. The capacity broker cannot see the WGPU request until the outer scheduler admits it.

The full React and WGPU journey probes now require an explicit empty page-error and renderer-fault list. Failing browser errors can no longer be hidden by passing interaction rows. The permitted WGPU cancel outcome still passes. The combined ticket suite passed 31 tests and 60 assertions across 11 files. The armed React watcher starts the journey in a fresh child and checks its exit status, so it will use the repaired probe when the dev lease is ready. This is checker validation. Browser execution remains pending.

The native fallback audit confirmed that entry preparation, staging and activation logs do not establish readiness. The serving transition publishes a TCP-ready lease tied to its exact process. Singleton fallback builds can still rescan Cargo selections that rely on generator recipes. An independent reuse audit found that complete producer evidence enters through the settled recipe observation. Reuse needs that verified row plus a closed execution identity and declared effect boundaries. A separate process sample found four superseded restart parents retaining around 256 MiB in summed RSS. One lightweight supervisor with serial child attempts would remove that accumulation while keeping capacity custody and cancellation.

[Recipe reuse audit](recipe-batch-reuse-analysis.md)

## 21:49 UTC follow-up

React retry 24 is running another workspace-root process after the fifth source restart and has resumed Cargo preparation. Its outer launch and acceptance watcher are alive. No admitted prepared cut was found among the three retained physical candidates: none had a successful exact batch seal in this run. The exact-digest entry requires a newly issued live held-batch proof with matching input bytes, locks, recipes and roster. WGPU still waits at the outer scheduler and there is no listener on port 6118. The volume has 30 GiB free.

A fresh Playwright Chromium with the WGPU journey's Metal/unsafe-WebGPU flags acquired an adapter, device and canvas WebGPU context. An isolated render pass cleared a 1×1 texture and returned exactly `[64, 128, 191, 255]` from GPU readback. The owned browser was closed. This establishes host submission/readback and leaves actual app presentation and mounted acceptance outstanding.

A dev process holds the outer compile scheduler reservation until exit, including while Vite serves. The scheduler has a service class and the physical broker's owner can shrink a grant, but the live process has no authenticated phase-transition channel to both owners. A safe design keeps one supervisor and live ticket, closes the compile child tree and completes artifact activation, verifies an enforceable service footprint, shrinks the physical grant, then atomically transitions scheduler class and accounting under the same live identity. If the second operation fails, the scheduler still overcounts and remains safe. Later compilation must reacquire both kinds of capacity before spawning. The generic 768 MB base request is not a measured service footprint.

## 21:53 UTC follow-up

React retry 24 and its exact acceptance watcher are still alive. The fifth source restart is progressing through generators and Cargo preparation. No cut or native component stage has been admitted yet. The carried root restart counter has advanced from one to five; it is a bounded counter for the ordinary failures observed here, with documented restart-policy exceptions, rather than a hard process deadline.

WGPU remains second in the outer scheduler. The repository-owned previous renderer lane was renewed through 22:20 UTC using its already verified raw output identity. At the physical-capacity sample, memory pressure was elevated: 2,949 MB available, negative 2,767 MB spare after reservations and floor, and 5,641 MB observed in the React process tree. An independently admitted 4,096 MB job had also just started. No second compiler or unrelated process changes were made.

The WGPU boot audit confirms that the native component-staged counter measures linked raw artifacts. The app gate must still prove browser publication of every component, complete activation, the fresh owned listener, and the full browser journey. The earlier Cargo package-addition log omitted its manifest. The owner invokes Cargo against the selected manifest and verifies the corresponding lock, so the sampled live lockfiles alone cannot attribute those earlier additions or establish a failure.

## 21:58 UTC follow-up

React retry 24 is still running under its original launch and physical grant. A live framework machine-state edit triggered the sixth bounded source restart, and the fresh child is progressing through Cargo preparation. No cut or native component stage has been admitted. WGPU remains queued and port 6118 is closed.

The React acceptance supervisor now verifies that the serving lease process belongs to the exact live launch, keeps the launch and lease identity pinned through both probes, and shuts down only its owned probe tree when authorization is lost. A SQLite ancestry oracle and real owned-process cleanup exercised this behavior. An independent combined run passed 19 tests. The superseded idle watcher was replaced after confirming it had no probe children and had not accepted any lease. The hardened watcher is live against the same React launch and log with its own evidence name. Neither dev process was restarted for the watcher change.

The production browser component uses the Hub procedural composition. The relevant Hub Cargo.lock already carries the new Generation3D schema-descriptor dependency. All 20 embedded schema leaves resolved. Locks sampled in other workspace scopes do not establish a production browser blocker.

## 22:02 UTC follow-up

React retry 24 is still running its sixth restart and refreshed the schema generator before continuing its held Cargo selections. Its hardened watcher is attached, and the same WGPU renderer attempt remains queued. No prepared cut or canonical listener has been admitted yet. A fresh fleet worker sample showed sixteen nominally ready workers and zero idle workers, with replica divergence or memory guard pressure on some nodes. It did not establish any executor with the exact source, binder and renderer capacity qualification. No duplicate compiler was started.

## 22:04 UTC follow-up

React retry 24 created the retained physical snapshot `8c9160ffadd17539b6fbcfc622ea70cebb234a95932101c8410b11acf85ae94e`. Its staging directory identified the live dev child. An independent check verified the full snapshot ledger digest and origin, then checked the recorded hashes and expected contents of all five plugin and GPU repair files. The snapshot contains 176,627 files and reports about 1.83 GiB of logical contents. The preparation proof has not admitted the snapshot for compilation yet. The capture owner, React watcher, and queued WGPU renderer all remain live.

The host volume had 26.54 GiB available and the mounted Rust cache reported 25.03 GiB available. The snapshot size measures logical content rather than physical allocation. No stale reclaim candidate had proven owner approval, and no files or images were removed. The existing Flow compiler lane is reserved through 22:32 UTC for reuse.

## 22:09 UTC follow-up

React retry 24 passed its captured Cargo seal and entered overlay preflight. It then exited after detecting a stale loaded repository Store implementation, following the sixth source restart. Its attached watcher exited when the exact launch disappeared. The normal live React dev route, retry 25, is now running with a managed 5,120 MB host grant and one Cargo job. It staged the 13-plugin session and entered component preparation. The hardened watcher is attached to the new managed capacity process and the exact fresh live log. No dev server is verified serving yet.

WGPU retry 12 obtained admission after the prior React run exited and reached source unit 621 of 870 before a real per-crate source extent refusal. The source reader had accepted 247,904 bytes and found the next 15,643-byte file, exceeding the 262,144-byte crate limit by at least 1,403 bytes. The two error messages describe the same aggregate breach. The reader refused the file before opening it. This was not a stale file-size observation. The owning crate is being repaired while the normal React dev run advances. No new WGPU compiler has been started ahead of the fix.
