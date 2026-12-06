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

## 22:14 UTC follow-up

The normal React dev run completed source admission for its descriptor-emitter prerequisite and entered native compilation. The previous emitter receipt reported 344 changed source files, so the existing owner is rebuilding it. React and its browser watcher are alive. The emitter has not yet published its completion record, and no browser route is verified serving.

The WGPU source-extent failure was reproduced with the real Rust closure reader. The owning crate now uses imports for repeated qualified paths. The actual closure is 261,516 bytes across 16 files, within the unchanged 262,144-byte boundary by 628 bytes. The closure and registered Rust syntax checks passed 2 tests and 6 assertions, independently rerun through repo after bootstrap recovered. The full crate typecheck is still pending. WGPU retry 13 is live and first in the scheduler queue for 6,144 MB.

Fresh repo invocation briefly broke on a nonexistent snapshot edit-health export. A concurrent change removed the stale snapshot door import, and the remaining invalid reference was removed from the build invocation. The conservative whole-tree health wait remains. The focused snapshot-door test and fresh repo status commands passed. The existing managed React process was left running and continued compiling.

[Instance source boundary evidence](instance-source-boundary.md)

## 22:17 UTC follow-up

The React descriptor-emitter rebuild advanced from 99 to 219 Cargo compiler-artifact messages, with no error-level diagnostics in the sampled output. It has not yet published its completion record. The dev launch and watcher remain alive. WGPU retry 13 is still first in the scheduler queue. The verified renderer/compiler lane is protected through 22:46 UTC.

The live React journey now revalidates the selected catalog, all fixture bytes and the mounted module source receipts at both ends of the run. The same-shape fixture regression changes only whitespace and proves it is rejected. The independent browser evidence suites passed 13 tests and 21 assertions. Held source-cut checks retain their ledger proof. These live checks establish source evidence at the two boundaries, without asserting an immutable live workspace throughout the interval.

Longer term, the existing `semio-plugin-instance-children` crate is the natural owner for the paid member-read lifecycle, beside its root-read and paged query owners. The app already depends on children without a reverse edge. Moving that cohesive operation and retaining thin app entry methods with the actual store and Original controls leaves materially more headroom than 628 bytes without changing the source budget. This extraction has not been applied during the live builds.

## 22:29 UTC follow-up

React's descriptor-emitter Cargo invocation wrote an executable `semio-plugin-describe` (15,238,760 bytes) and 594 artifact messages. The phase record reports 609 Cargo unit operations, including 322 compilations, 263 fleet unit restores and 9 local restores. No stable descriptor-emitter publication completion record was emitted. After the compile, the owning dev command reported stale loaded repository Store code and performed its first implementation restart. The exact outer React process and live browser watcher remained running. The restarted child is in source admission. The emitter compiler lane and previous Flow lane are retained through 22:58 UTC for verified reuse.

The final emitter unit forecast 5,438 MB against the 5,120 MB grant. Its supplementary request waited for one minute and did not grow the grant. An actual executable artifact was subsequently observed, so the recorded memory wait was not the final publication failure. The later Store restart was. WGPU remains queued and moved to position two behind a different scheduler owner. No duplicate compiler was started.

## 22:33 UTC follow-up

React's restarted owner accepted a fresh managed descriptor-emitter publication and entered the native component driver. The managed binary SHA-256 matched the compiled lane binary. Its owned compiler receipt records the same build directory, successful status and 594 unit records. This corrects the earlier inference that the Store restart necessarily preceded publication. The restart log alone did not identify that boundary.

React live retry 25 and WGPU renderer retry 13 both subsequently exited on the same missing `app_host_event_routing` Rust source declaration. The independent real closure test reproduced the refusal, and the original React watcher exited on loss of its launch. The implementation is present under the dedicated close-maintenance owner. Additional outdated root paths were identified in that same concurrent move. The instance owner is repairing the declarations before either build is retried.

The app source-closure test now passes after the moved files were restored to valid declared paths and two nested mounts were replaced. It reports 247,329 bytes, below its authored cap. This only proves the app closure and Rust syntax. The repository is concurrently splitting close and maintenance into an owned dependency. At the latest sample the new crate, workspace entry and app dependency exist, and app call sites are using the borrowed lifecycle contexts. The actual composer context construction and removal of the three old direct root mounts are still required for semantic readiness. The work proceeds on that integration and a focused readiness test before either compiler is restarted. The scheduler has no active or queued command at this sample.

## 22:37 UTC follow-up

The composer context builders landed and borrow the actual Original bookkeeping, app fields and derived member-read terminal witness. The three obsolete root mounts were removed, completing the source wiring for the new close-maintenance owner. The independent readiness probe now passes using the repository Rust source reader. The app closure is 193,300 bytes across 11 files. The split close-maintenance closure is 85,616 bytes across 7 files. Both are within their unchanged limits for the sampled macOS arm64 configuration. A real typechecked build remains required.

WGPU renderer retry 14 was submitted first and now has the 6,144 MB scheduler reservation. It is waiting for its physical host grant. Ordinary React retry 26 was queued behind it with a 6,144 MB host request and one Cargo job. The hardened live watcher was armed against the exact new scheduler ancestor so it will verify descendant ownership when React serves. No browser route is verified serving yet.

[Close-maintenance readiness probe](close-maintenance-readiness.ts)

## 22:44 UTC follow-up

WGPU retry 14 remains alive at host admission and has not entered Rust compilation. In a recent sample it had 5,558 MB usable against 6,144 MB requested. Other graph and Rust checks are active. React retry 26 and its browser watcher are alive; React is still in the outer queue. Both independent source-closure checks remain green. The relevant root and Hub Cargo locks already contain the new close-maintenance package, its app edge and its 34 declared direct dependencies. Full Rust typechecking is pending.

The previously retained Flow and WGPU lane mounts and shard images are now absent, even though their last observed hold records had future expiration times. Existing records do not establish which path removed them. Ordinary lane collection honors the hold; authored emergency clamped-image retirement can override it, and the explicit partition reset checks leases independent of holds. No manual deletion or restore was performed. The managed descriptor emitter and its compiler witness remain present. A newly admitted build can try normal local and fleet unit caches, but reuse of those two former lanes is no longer available.

The host broker exposed two overlapping grant rows for the same edit-health Rust process. The issue comes from an outer validation grant and a separate test-file grant that observe the same process tree. Removing that overlap alone would not have admitted WGPU at the sampled physical memory. The proposed durable fix is one authenticated, sufficient phase owner rather than a heuristic deduplication.

[Linked-unit admission and nested grant analysis](linked-unit-admission-wait-2026-12-03.md)

## 22:47 UTC follow-up

The WGPU 14, React 26 and React browser watcher handles were verified live. WGPU still waits for the 6,144 MB physical grant. At the latest detailed broker event it had 4,716 MB spare after memory accounting. React remains in the outer scheduler queue. A fresh fleet worker check was incomplete, showed zero idle workers, and produced no qualified source, binder and capacity evidence for offload. No new compiler was started.

Review of the edit-health overlap found that graph discovery currently needs the outer grant, then the Rust gate computes a dynamic inner grant. Removing either grant without adding an authenticated phase handoff would leave real work under accounted memory. No production change was made to this admission path. Both close-maintenance source closures still pass; the full Rust build remains the next verification gate.

## 22:49 UTC follow-up

WGPU retry 14 received its 6,144 MB host grant and passed source admission for all 871 renderer graph units. It then exited during Cargo graph recheck because a repository-wide dependency of the fleet dashboard pointed at a readiness manifest that had not arrived. The exact manifest and Rust entry have since arrived, verified at the declared dashboard path. The root workspace includes the package and the lock contains the dashboard edge. No source was changed to compensate for the transient missing-file state. Passing source admission also means neither of the previous instance path and extent refusals recurred in this attempt. Rust compilation did not begin.

React retry 26 now owns the scheduler slot and waits for its physical 6,144 MB grant. Its watcher remains attached to the exact launch. The fresh WGPU retry 15 is first in the scheduler queue. Both attempts and the watcher are live. Neither dev route is verified serving.

## 22:55 UTC follow-up

React retry 26, WGPU retry 15, and the React watcher were verified live. React has waited more than seven minutes for its host grant while an unrelated graph planning job retains 4,277 MB. The graph job had an actively running child at the process check. WGPU remains first in the scheduler queue. The managed descriptor-emitter binary still matches SHA-256 `9c0138f1cfe4f5a867e15b84b73f592c76c05b3bc2ef4ea3b04496bebcde30c4`; its intermediate compiler lane has since disappeared. No cleanup or restart was done by this task.

The WGPU workspace failure audit found an existing retry for typed concurrent edits, but the graph capture retains only selected compiler units and selected recipe inputs. It does not preserve evidence for every unrelated workspace manifest read by Cargo metadata. A safe improvement would retain bounded authenticated workspace member and manifest observations from the successful initial planning pass. On graph recheck error, it can then retry only on a proven change and preserve an unchanged Cargo failure. No generic Cargo 101 retry was added.

## 22:58 UTC follow-up

React retry 26, WGPU retry 15, and the React watcher remain live. React has waited more than ten minutes for the physical grant and is still in the broker's queue. WGPU remains first in the scheduler queue. No dev listener or browser acceptance has been verified. No process was restarted or lowered in memory while the managed requests remain live.

## 23:02 UTC follow-up

React retry 26, WGPU retry 15, and the React watcher remain live. React has waited more than thirteen minutes for physical admission and WGPU is still first in the scheduler queue. The unrelated graph-plan job still had an active worker at the process check. Neither dev route is verified serving.

The native Cargo graph recheck now handles the narrower proven-drift case. If the owned graph child exits 101 without a signal, the build rechecks its already authenticated recipe observations once. An observed owned input change can use the existing bounded build retry. A current recipe preserves the original Cargo error, and cancellation and unrelated process failures retain their meanings. The neutral fixture, independent AJV/SQLite oracle and real manifest-witness test passed 2 tests and 25 assertions, independently rerun. This repair does not infer a change to an unrelated workspace manifest that the recipe never observed. No compiler was started to validate this guard.

## 23:11 UTC follow-up

React retry 26 received a 6,144 MB host grant and reached component Cargo preparation. It exited because the newly arrived fleet-readiness package appeared twice in the root workspace membership. The duplicate was removed while preserving the original member order and the actual package. Python TOML and the native preparation parser independently validate the current 712-member contribution. React retry 27 is queued with its exact browser watcher. Its physical request is 5,632 MB, 194 MB above the last observed 5,438 MB emitter-unit estimate. This gives a lower startup request on the constrained host. Later units can still use the managed growth path.

WGPU retry 15 also obtained its physical grant, then exited before compilation because the shared Cargo registry could not resolve `serde_json` offline. The actual compiler home only had the registry cache tag and lacked its index and source trees. Host free space was 46.54 GiB; the available evidence does not establish why the registry was cleared. The broad Cargo-only dependency target was cancelled during source snapshot preparation after the repository's narrower root fetch route was verified. The managed `repo cargo` fetch with network access is live and building its source lane. It has not yet restored the registry. A further renderer retry is pending that prerequisite. The generic `repo dependencies sync --all` text is not the Cargo registry owner in the current repository.

## 23:15 UTC follow-up

The managed root Cargo fetch completed its source-lane clone and is queued at the scheduler, behind the earlier React job. Its parent has `CARGO_NET_OFFLINE=false` and the normal invocation carries that network authority. The shared compiler registry now has the index, archives and extracted source for both required `serde_json` versions. A bounded scan still found 137 root lockfile registry versions and 282 Hub versions without either a cached archive or extracted source, including platform-specific packages. These counts establish a partial cache, not failure of all target dependency closures. The root fetch has not settled, so no additional WGPU compiler has been submitted. React retry 27 and its exact watcher remain live.

The incorrect bilingual offline Cargo diagnostic now recommends the authored Cargo setup target `repo run workspace:deps-cargo`. The real diagnostic fixture uses simulated owned Cargo outcomes and independently verifies that command resolves to the Cargo owner. It passed 1 test and 9 assertions, independently rerun. No compiler or network work was started by that diagnostic test.

## 23:19 UTC follow-up

An independent read of the shared Cargo registry found every one of the 709 root-lock registry package versions present as an archive or extracted source. It also checked the exact version and checksum in each sparse-index entry. This clears the specific missing-registry evidence for the root renderer scope. The normal renderer build still needs to validate its selected current closure. The later Hub lock has a larger, partially restored cache and its normal preparation remains required.

WGPU retry 16 was submitted after that check. React retry 27, the exact React acceptance watcher, the root managed fetch and WGPU retry 16 are all live. React is first in the scheduler queue, the fetch is second and WGPU is third behind the other active compile owner. At a recent host sample only 3,448 MB was available before the safety floor, with warning memory pressure.

Capacity classification currently treats the authenticated Cargo fetch as noncompiling for source custody but as general Cargo for scheduler memory learning. A future scoped dependency-fetch class could preserve its real network and storage grants while avoiding unrelated compile peak estimates. No admission policy was changed during the live work.

## 23:22 UTC follow-up

React retry 27, the root managed fetch, WGPU retry 16 and the attached React browser watcher were verified live. Their order remains React, fetch, WGPU behind the active compile owner. A recent host sample had 7,068 MB available before accounting and negative 1,015 MB effective spare. A fresh fleet check timed out reading worker detail and reported zero idle workers, with no executor that could be qualified for the exact renderer source, binder and memory request. No extra compiler was launched and neither dev listener is verified.

## 23:25 UTC follow-up

React retry 27 moved out of the scheduler queue and into physical host admission. Its request is 5,632 MB. At the latest detailed broker event it had 2,456 MB effective spare while other managed work was still active. The managed root fetch is next in the scheduler and WGPU retry 16 is second. All four handles, including the React browser watcher, were verified live. Neither dev route has a verified listener.

## 23:34 UTC follow-up

React retry 27 passed host admission and dev session setup, then stopped on the same duplicate fleet-readiness workspace member. At inspection the live root had already been changed again and contained exactly one entry. The actual strict parser accepts the 712-member contribution. No stale-error edit was applied. React retry 28 was submitted with a fresh exact watcher, and is now first in the scheduler queue. The repeated duplicate could not be tied to a specific writer. The normal crate-tree authoring path deduplicates additions. An existing explicit members repair republishes all workspace memberships, so it was left alone while the actual manifest was already valid. Automatic repair would need independently proved generated membership provenance under the existing exclusive preparation lease.

The scoped managed Cargo fetch exited successfully and bound its result to source snapshot `6b7b7613cc6b`. Its candidate lockfile write was dropped because the live lockfile changed concurrently. The earlier exact live registry inventory remains a separate observation. WGPU retry 16 then received its physical 6,144 MB grant, admitted all 873 renderer source units, crossed the Cargo graph recheck and started actual Rust compilation, including `serde_json` 1.0.154. Only warnings were observed at the latest sample. Renderer publication and mounted browser acceptance remain pending.

## 23:39 UTC follow-up

WGPU retry 16 remains in native Rust compilation. Its raw Cargo log advanced from 99 to 228 compile notices and reported no error diagnostics at the latest sample. The dev wrapper batches compiler output, so its shorter stream is not the authoritative unit-progress sample. This does not yet verify the renderer publication or completion of the full Rust graph. React retry 28 and its exact watcher remain live behind WGPU in the scheduler. No dev listener is verified.

## 23:43 UTC follow-up

WGPU retry 16 ended with actual Rust E0433/E0425 in `semio-framework-value-snapshot-read` for `RetainedCloneSourceAdmissionBirth`. The type already exists in source custody and the retained-clone contract forwards it. The intermediate clone-source crate root omitted its explicit reexport during the split. That reexport is now present. The source-owned chain was independently checked with the SQLite oracle. The check is source-level, while compilation remains the authoritative type verification. WGPU retry 17 is first in the scheduler queue. The earlier compiler lane is retained through 00:10 UTC for potential reuse.

React retry 28 received its 5,632 MB host grant and reached component preparation. Its live watcher is still attached to the exact launch. The previous workspace duplication failure has not recurred at this sample. There is no verified dev listener or browser acceptance yet.

[Retained admission export check](retained-admission-export.py)

## 23:49 UTC follow-up

React retry 28 reached its managed descriptor-emitter rebuild. The previous publication reported 11 changed source observations beginning with Cargo.lock. The new emitter run reached 340 Cargo artifact records with no error diagnostics in the sampled output. It has not yet published, and the process and attached browser watcher remain live. WGPU retry 17 remains first in the scheduler. No dev server is verified serving.

The emitter freshness implementation computes all changed paths but only reports count and first path. The count can include observations from both compiler input and Cargo checks. A sound future refinement would preserve source provenance for overlapping facts and avoid redundant checks only where the Cargo projection proves coverage. The observed message alone cannot establish that the current rebuild is redundant.

## 23:56 UTC follow-up

React retry 28 completed the owned descriptor-emitter rebuild. Attempt `23ab588f-e4b8-4f36-abe7-806dce1e78bb` reported `stage: complete, result: built`. The current publication receipt has 596 compiler unit records, successful status and no cancellation. Its executable matches the newly built lane binary byte-for-byte, SHA-256 `87ca0ecce4b97d467fdf2e7aac15543ef828516754e83ca87b94280bdb312865`. The dev command has entered its first native component pass and Cargo planning, with one local compiler job. The exact browser watcher remains live. WGPU retry 17 is first in the scheduler. No dev listener is verified yet.

## 00:00 UTC, Dec 5 follow-up

React retry 28 is compiling its first native component, the actual Hub Procedural package for `wasm32-wasip2`. Cargo admitted all 1,156 source units. The native driver's latest counters show 261 units compiled and 12 reused, including 3 fleet restores, with no component staged yet. The raw Cargo log scan found no formatted errors at that sample. The React watcher stays attached and WGPU retry 17 is still queued. No dev listener or browser acceptance is verified.

## 00:05 UTC, Dec 5 follow-up

React retry 28 is still compiling the Hub Procedural component. Its structured Cargo stream now has 446 artifact records and no error-level diagnostics at the latest sample. The clone-source crate and `semio-framework-value-snapshot-read` produced artifacts. The snapshot-read result is a non-fresh Cargo artifact for `wasm32-wasip2`, providing real type evidence for the reexport fix on this target. It does not substitute for the WGPU renderer build on its target. The Procedural component is not yet staged or served.

The queued WGPU renderer attempt and React browser watcher are alive. WGPU is second in the scheduler. Its previous compiler lane was present and the restart hold was renewed through 00:35 UTC. No browser listener or acceptance is verified.

## 00:14 UTC, Dec 5 follow-up

React retry 28 now has genuine non-fresh `wasm32-wasip2` artifacts for both the extracted close-maintenance crate and its plugin instance-app consumer. This typechecks the shared split that formerly blocked source admission. The live Procedural Cargo stream has 690 artifact records and no error-level diagnostics at the latest sample. The final component and dev listener remain unverified. The exact React watcher is live and WGPU retry 17 remains second in the scheduler.

## 00:20 UTC, Dec 5 follow-up

### Progress and expected finish

The actual Hub Procedural component is compiling for `wasm32-wasip2` under the normal React dev command. The sample has 765 structured Cargo artifact records and no error-level diagnostics. The native driver's latest periodic sample reported 753 compiled units and 33 restored units, with 27 local and 6 fleet restores. These counters measure different events. The 1,156 admitted source units do not establish how many compiler invocations remain. The next checkpoint is the staged Hub Procedural artifact, then the remaining component bundles, the authenticated React serving lease, and the full browser acceptance. The WGPU renderer, browser binder, and WGPU acceptance follow their own native build. No reliable finish time is available from the active run.

### Problems fixed and remaining risks

Earlier runs exposed a missing retained clone-source type export, a plugin instance-app source budget violation, and duplicate workspace membership during replica churn. This React run passed native workspace preparation and produced genuine non-fresh WASI artifacts for the repaired value snapshot and split instance crates. The managed descriptor emitter was rebuilt and published against the current sources. The remaining risks are new target-specific compiler or staging errors, source changes before the live mount, and browser failures that only the full interaction run can expose.

### Resource use

Two parallel audits checked compiler progress and both admission layers. React holds 9,651 MiB of a 14,336 MiB scheduler budget. WGPU requests 6,144 MiB and is second in the queue, behind a default run-many request. The sampled host gate had 1,191 MiB of effective headroom. The React grant had a live compiler descendant. Another heavyweight local job would exceed both sampled admission limits, so the existing jobs and watcher remain in place. The build uses a local compiler and verified reusable artifacts from the fleet.

### Development speed

The linked development-speed review covers explicit build-to-serving resource transitions, retention of proven compiler artifacts, dependency-level source observations for concurrent edits, and durable fleet placement. The immediate resource measurement supports releasing measured build capacity when the supervised process enters serving and reacquiring it for expensive lazy work. Keep browser acceptance bound to the exact staged bytes so faster build and startup paths preserve verification.

### Dev server

The normal dev command remains active with a browser watcher attached to its exact process ancestry. The watcher is waiting for the owned serving lease. No dev URL or acceptance result is verified yet.

## 00:33 UTC, Dec 5 follow-up

The same React dev launch and its acceptance watcher remained live through repeated handle checks. The Hub Procedural component's Cargo stream reached 945 artifact records without an error-level diagnostic. Native build reported 946 compiled units, 73 reused units (66 local and 7 fleet), one active unit, and no staged component. The watcher is still waiting for the launch's owned serving lease. WGPU remains second in the scheduler. The previous WGPU compiler lane hold was renewed until 00:58 UTC, preserving those artifacts for possible reuse.

The normal prototype browser support preflight found the Preview2 shim under the prototype modules root. Its owner manifest lists 15 JavaScript files, matching the installed package's browser JS roster. The normal dev path runs support publication before component staging. The current component still needs its verified link, staging, descriptor and browser module publication, followed by serving and browser acceptance.

## 00:46 UTC, Dec 5 follow-up

The active React dev process reached 1,082 Cargo artifact messages without error diagnostics. The current compile produced Procedural math arithmetic, vector math, BRep sources and geometry measurement artifacts. The final component has not yet appeared. The browser watcher remains attached and awaits the live lease. WGPU remains second in the scheduler. A concurrent read-only disk audit measured 35.16 GiB free on the host volume and 194.62 GiB available on the store mount. The driver floor is 2 GiB and there was no measured reason to evict active or reusable build data.

## 01:06 UTC, Dec 5 follow-up

Cargo finished successfully for the live Hub Procedural component. The final compiler-artifact message reports `fresh:false` for `wasm32-wasip2/prototype/semio_hub_procedural_component.wasm` in lane `p69b0af`. The output is 233,428,127 bytes. All 1,078 distinct package/target keys from the actual 1,273-unit Cargo plan have matching compiler artifact records. The native driver reports 1/1 staged and one browser publication stage running. The two measured 3D app library peaks exceeded the advisory threshold. The active authored enforcement mode is `report`, so those warnings do not cause failure by themselves. Browser module publication, serving, and end-to-end acceptance remain pending.

The existing prototype native transpiler was confirmed executable. The WGPU renderer attempt remains second in the scheduler. Its prior compiler lane hold was renewed until 01:24 UTC.

## 01:10 UTC, Dec 5 follow-up

The linked React WASI component passed compiler provenance sealing for 7,411 files. The model step then rejected `.cache/.cargo/config` because its source row did not carry a lowercase SHA-256. React retry 28 and its attached browser watcher both exited with status 1 before serving. The ordinary prototype browser completion receipt was not published. The previous inner module receipt predates the run and provides no acceptance evidence. The linked lane `p69b0af` has an authenticated restart hold through 01:39 UTC. The separate WGPU build remains alive in the scheduler, now first in its queue. A targeted producer audit and model-source repair are underway.

## 01:12 UTC, Dec 5 follow-up

The sealed native receipt records `.cache/.cargo/config` as a genuine absent Cargo invocation probe with a null digest. It is not a compiler unit input or a file with corrupt digest bytes. The live producer and consumer now preserve and accept that null observation. The source consumer changed at 00:42 UTC after retry 28 began, so a stale loaded parser is the leading explanation for the terminal rejection. Current producer-to-consumer, schema, Ajv, and Python oracle checks passed together (15 tests, 68 assertions). A fresh actual publication remains necessary. No digest coercion, omission, or source-code change was made during this audit.

React retry 29 was submitted through the normal live dev command and is second in the scheduler. Its exact-ancestry browser watcher is running against the new launch and awaits its serving lease. WGPU remains first in the scheduler. No current dev URL has been verified.

The exact missing-config regression now covers schema acceptance, canonical round-trip, a new present digest changing the receipt and stale verdict, and rejection of an unprovable undefined digest. The expanded provenance and source suite passed 16 tests with 73 assertions. A later scheduler audit confirmed unrelated run-many activity at 9,651 MiB of the 14,336 MiB admission budget. WGPU (6,144 MiB) and the React retry remain live in the queue, with insufficient scheduler capacity to admit either alongside the running reservation.

## 01:37 UTC, Dec 5 follow-up

The retained React 28 closure was replayed against the current read-only provenance and source encoders. All 1,256 compiler leaf identities yielded 28,167 source rows, including the absent Cargo configuration probe. Source digest and Merkle root both reproduced the saved native report. This demonstrates that the actual captured data is representable by current code. Live publication custody and browser acceptance remain separate checks. The React 28 lane hold was renewed until 02:06 UTC, and React 29 remains first in the scheduler, with its acceptance watcher live.

WGPU 17 acquired its 6,144 MiB grant, selected the same lane as the previous attempt, and passed all 874 source admissions. Its canonical renderer uses `wasm32-unknown-unknown` and the pinned `wasm-bindgen` 0.2.129. The live Cargo run emitted hundreds of compilation notices. Active source changes in the store and retained-value dependencies caused typed snapshot retries, including a retry after the first observed batch exceeded 500 compilation notices. The build remains active and the standard Cargo owner refreshed Cargo.lock against the live manifests. No WGPU completion witness or dev listener exists yet.

## 01:50 UTC, Dec 5 follow-up

WGPU 17 exited after a real E0432 in the plugin ABI guest-fault schema. The source now imports `Fault`, `FaultCode`, and `FaultOrigin` directly from its existing diagnostic-crate dependency. SQLite and TOML checks confirmed ownership and dependency wiring; the revised import still needs a Rust build on the WGPU target. Shutdown separately reported that a lane receipt changed before retirement. The retention audit found no self-hardlink reproduction, and the diagnostic does not identify the changed file or field. The fail-closed receipt check was kept intact. The WGPU lane was held through 02:08 UTC, and WGPU 18 is live at host admission awaiting 6,144 MiB.

React 29 obtained its host allocation and began rebuilding the managed descriptor emitter, reusing 451 Cargo artifact records and rebuilding 129 before it stopped on two real E0433 imports in the guest contract. The two paths now use the concrete Pack record cursor and kernel owners. The guest contract declares the direct cursor dependency and uses a direct Pack dev dependency for decoding in tests. The focused SQLite/TOML check went from zero of four passing to four of four. The normal Cargo owner still needs to prepare the lockfile and typecheck the fix. React 30 has been started through the normal live dev command and is first in the scheduler. Its exact-ancestry browser watcher is live. Neither renderer has a verified dev URL.

## 02:34 UTC, Dec 5 follow-up

WGPU 18 acquired its 6,144 MiB host grant, admitted all 874 source units, and compiled in lane `pdd8707`. The held previous WGPU lane was absent when the new run selected a lane. The logs do not establish why it disappeared. Several live store and plugin source changes triggered authenticated retries, including one after more than 700 compiler notices. The latest failing pass reported two E0308s in the renderer's render-snapshot allocation observer. The source now invokes the generic observer separately for each closure and retains callback ordering. WGPU 18 exited with status 1. WGPU 19 is live, first in the scheduler. Its previous compiler lane and the staged React lane both have holds through 03:04 UTC.

React 30 acquired its 5,632 MiB host grant, refreshed the catalog, and entered the descriptor emitter build. The current attempt has emitted 169 compiler artifact records with no reported errors. Its fresh browser watcher is still waiting for the owned serving lease. The Generation3D closure has 13 components. Nine had no normal prototype module directory in the physical audit. The other four had historical module markers that need current-source checks. Neither app is verified serving.

Added a managed held-checkout fallback for Generation3D WGPU prototype. It uses the exact owned cut/control lineage, includes the renderer manifest in the same authenticated Cargo preparation batch, compiles against the held manifest/configuration/lockfile, and publishes renderer, module and activation products under the exact cut's digest. The renderer verifier independently checks the held source and actual Cargo evidence, and the WGPU server uses the received cut and its own artifact read custody to serve the prepared output. The command admission and activation suite passed 6 focused tests with 76 assertions. Other focused renderer, verifier, prepared-entry and server suites also passed. No actual held renderer build, prepared server or browser journey has run. The ordinary WGPU and React runs remain the primary live work.

## 02:50 UTC, Dec 5 follow-up

React 30 built and published its managed descriptor emitter (attempt `d644f34c-dd44-4fd2-a588-3fa143ccf76d`, `complete: built`). Cargo emitted 596 artifact records and genuinely rebuilt the ABI, guest contract and descriptor crates on the host. This verifies the repaired imports on the emitter target. Normal dev then entered the actual Hub Procedural WASI compilation in run `wwI0ZyQ`. The current Cargo stream has 315 artifact records and no error-level diagnostics. WASI output filenames confirm the prior lane `p69b0af` is selected. The native summary has no staged component yet. The exact React browser watcher remains live. WGPU 19 remains first in the scheduler.

The prepared WGPU branch now emits a bounded source record only after the actual prepared renderer observation has passed verification and the cut activation has published, while the parent still holds the exact cut and before it opens the child. The record contains the source digest, managed snapshot root, renderer destination and verified file digest roster. Its schema admits the two required binder files and bounded canonical `snippets/` files. The cut-aware WGPU watcher checks exact launch ancestry, current artifact paths, renderer HTTP bytes, and module/activation identity before exercising the existing full renderer and geometry journey. The parent and focused integration tests passed 16 tests and 276 assertions. The watcher and launch-policy tests passed 10 tests, including independent Ajv agreement on the ready schema and boundary cases. Neither prepared WGPU browser acceptance nor live serving has been verified.

The three WGPU boot outputs in the live workspace are regular physical JavaScript files under the authored generated directories. The prepared parent verifies their publication before snapshot capture. Existing overlay bindings map local workspace packages into the captured overlay and reject package bindings escaping that root. The earlier stale Store failure did not identify a particular changed implementation file; the current nonservice implementation pin may address it, pending a real prepared launch.

## 03:04 UTC, Dec 5 follow-up

React 30, the exact React acceptance watcher, and queued WGPU 19 remained live through repeated handle checks. In native run `wwI0ZyQ`, Cargo reached 692 artifact messages with no error diagnostics. The snapshot-read, plugin ABI and plugin instance-app artifacts are non-fresh and target `wasm32-wasip2`. The plugin close-maintenance artifact also appears. The native driver's latest periodic sample shows 625 compiled units, 74 reused, and no staged component. Neither browser run has started.

The prior WGPU compiler lane `pdd8707` remained present with actual target build entries, and its repository cache hold was renewed until 03:29 UTC. The separate host audit measured 29.74 GiB available on the host volume and about 190.24 GiB on the store mount. The current effective memory budget at that sample was insufficient for WGPU to compile beside React. No cache cleanup was warranted.

## 03:14 UTC, Dec 5 follow-up

The same React 30 Hub Procedural component compiler, exact browser watcher and queued WGPU 19 handles remained live. The React WASI Cargo stream reached 857 artifact messages and 679 of 1,079 distinct package/target keys, with no error diagnostics. The plugin guest contract now has a genuine non-fresh `wasm32-wasip2` artifact, independently confirming the repaired imports on the component target. The output also passed the Flow host crates. No component is staged yet, and the watcher remains at the serving lease gate.

At one audited sample, the 74 reused units comprised 69 Cargo-fresh artifacts and five fleet wrapper-cache restores. A zero local wrapper-cache count did not mean the Cargo lane provided no reuse. A nearby cache sweep retired 903 entries classified as changed dependency or source inputs. Individual React 28 miss causes cannot be reconstructed because older lookup records rotated. A bounded before/after record of unit key inputs and retirement reasons would distinguish source/extern key drift from eviction without weakening cache admission. No cache policy was changed.

## 03:57 UTC, Dec 5 follow-up

React 30 successfully linked and published the Hub Procedural component and browser module in native run `wwI0ZyQ`. Cargo exited successfully after 1,257 artifact records and the native report finished 11 stages with zero failures. The fresh `wasm32-wasip2` file is 233,513,906 bytes and hashes to `4b7f4652ef1bc9da90832c7c969b1bbc5907f3d53062ca6ecdfcdc1929131161`, matching the published component receipt. The sibling browser byte receipt lists 41 outputs and records the same source/provenance digests. The 28,185-row source list preserves `.cache/.cargo/config` with a null digest. This is actual success through the model/source gate that stopped React 28.

Live source churn remains material. As the same launch advanced beyond the first component, the next descriptor emitter prerequisite reported three changed source files. Its first changed file, `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs`, is included in the newly published Procedural source list. A targeted live hash did not match that source row. The publication proves the captured build and its bytes, while this observed edit makes its source witness stale against the present workspace. There is no evidence the next component pass is rebuilding Procedural itself. The react launch's next emitter rebuild and exact browser watcher remain active. The 12 other boot components still need current verification or production.

WGPU 19 remains first in the scheduler. The previous WGPU cache lane hold was renewed until 04:27 UTC. A new fleet snapshot again found no eligible idle worker or supported transfer of an existing owner. Neither browser run has completed and no dev URL is verified.

## 04:09 UTC, Dec 5 follow-up

React 30 completed and published its second managed descriptor emitter (attempt `3c7b78a7-ea28-481f-a42c-5f234e091313`). A Cargo lockfile capture became stale during lifecycle validation, and the retry reused 596 Cargo artifacts. The same normal live dev command entered native run `wnA7lMg`, whose actual Cargo plan roots at `semio_hub_flow_component` and contains 1,080 units. At its first progress sample the driver reported 49 compiled, 28 reused, and no staged Flow component. The React browser watcher remains attached to launch PID 37715. WGPU 19 is still first in the scheduler. No browser listener or acceptance was verified.

Fixed boot activation for subsequent normal Generation3D launches. React now passes its full authored boot set to the existing required-activation and retry policy. WGPU now makes the same currentness and full receipt checks, and rebuilds stale required components before starting its unchanged browser server. The focused combined route, prepared parent and activation tests passed (9 tests, 206 assertions). WGPU evidence uses simulated script ports with real verdict/retry logic. React 30 had already loaded the previous code, so these changes do not alter its in-flight control flow.

## 04:25 UTC, Dec 5 follow-up

The same React 30 launch, its acceptance watcher, and queued WGPU 19 remained live through repeated handle checks. Flow run `wnA7lMg` advanced to 602 Cargo artifact messages without error diagnostics. The actual plan has 885 distinct package/target keys, with 429 represented in the current artifact stream. The driver reports 583 compiled units, 83 reused, one running, and no staged Flow component. The component and serving lease remain pending.

An independent early sample found the owned Flow Cargo process moving a unit through its wrapper and scheduler. The zero-running heartbeat was associated with an active transition, and compilation subsequently advanced hundreds of records. That sample measured about 7.77 GiB free in the compiler lane and 30.95 GiB on its backing host. Effective memory headroom was 2,584 MiB, insufficient for WGPU to start alongside React. The prior WGPU compiler lane hold was renewed until 04:55 UTC. No dev URL or full browser result was verified.

## 05:08 UTC, Dec 5 follow-up

The original React 30 browser watcher reached its three-hour deadline and exited with status 1 before a serving lease appeared. The scheduler launch PID 37715 and its build remained live. A new watcher was started against that exact launcher PID, original launch timestamp and original live-source log. It is at the same serving-lease gate. No compiler or dev process was restarted.

Flow run `wnA7lMg` reached 1,040 Cargo artifact records and matched 862 of the 885 distinct package/target keys in its actual plan. The Cargo error scan remains empty. The driver reports 1,004 compiled units, 129 reused (93 local wrapper restores and one fleet restore), and one active unit. The final Flow component has not yet linked or staged. The retained WGPU cache hold was renewed until 05:21 UTC. WGPU 19 remains first in the scheduler. No dev URL or end-to-end pass was verified.

An independent streaming SHA-256 check matched all 41 files and 240,174,208 bytes of the earlier Procedural browser module to its sibling byte receipt `5dbd009ffba6b72208c55cb61d52ab4de7a2c5b63867ecf81a035fe0f5d239ee`. This checks the published disk bytes. The separately observed live source change still means that publication alone cannot establish live source currentness or browser acceptance.

The lockfile package comparison found substantial candidate overlap between Flow and the remaining extensions. Math shared 567 of 577 reachable package/version pairs and BRep shared 630 of 743. These lockfile traversals include optional, development and target-dependent edges. They do not predict exact Cargo units or cache hits, and do not support a reliable full finish time.

## 05:27 UTC, Dec 5 follow-up

Flow finished and produced a fresh 345,065,479-byte `wasm32-wasip2` artifact. Native run `wnA7lMg` finished 11 stages with zero failures and sealed compiler provenance for 6,221 files. The raw Wasm SHA-256 `a76a802a363a8e837448413a77a2421bf362be3e87b7c0f899b78b5182a777ed` matches the published component receipt. The source list has 22,541 rows. An independent SHA-256 check matched 41 browser files and 349,908,257 bytes to their fresh sibling receipt `e84b8780375c8ff1349976987f9f4c275fbb87518a147c7277094cd37ca3e729`.

The Flow prototype descriptor warning is advisory. Its sealed app assembly and command sources match the corresponding live file hashes. All 11 editor and two viewer IDs missing from the emitted action rosters are present in its command rosters, matching the authored command declarations. Other content differences have not been independently reconciled, so the committed pair was left intact.

A further live shared source change in kernel history made both completed Procedural and Flow source lists stale. The active React command started a third descriptor emitter build before its next boot component. I queued React 31 on an exact frozen checkout, attached its automatic cut-aware acceptance watcher to PID 11619, and cancelled only the superseded React 30 launch through its owned scheduler ticket. React 30 and its dependent watcher exited before serving. The cached publications were retained, and the previous React compile lane hold was renewed through 05:54 UTC. React 31 remains queued; frozen preparation and browser serving are both unverified.

The handoff allowed WGPU 19 to start. It received 6,144 MiB, confirmed the pinned `wasm-bindgen` 0.2.129, admitted all 874 source units and selected the held lane `pdd8707`. Its current Cargo output shows 159 compile notices without errors. No renderer publication, dev URL or full browser pass is verified.

The two actual component graphs share 906 unit identities out of Flow's 1,080. Of those, 661 have identical outgoing dependency edges. Actual Flow reuse was 129 units, so the graph overlap does not establish warm compiler equivalence or a remaining ETA. The capacity audit confirmed a two-job cap can be requested for future launches, but two actual `rustc` processes still require both compiler admission and memory headroom. It did not establish a safe exact higher reservation or observed speedup.


## 05:45 UTC, Dec 5 follow-up

WGPU 19 finished successfully. The normal prototype renderer published a 201,013-byte JavaScript binding and 180,865,827-byte bound Wasm. I streamed and matched the independent SHA-256 values of its owner script, compiler receipt, 151,262,454-byte pre-bind artifact and both published outputs. The managed live-source verifier returned `current: true`. I started the normal WGPU dev route with its browser watcher and a request to keep the verified process serving. Dev admission, boot activation, the listener and browser acceptance are still pending.

React 31 took the released scheduler slot and advanced through Cargo source preparation. Its browser watcher is attached to the original frozen-checkout launch. The frozen source digest and browser acceptance are still pending.

The live WGPU startup now checks the renderer after required boot activation, then rechecks all required component verdicts and the activation receipt before serving. A stale input takes the existing bounded activation retry. The combined React, WGPU and prepared boot gate tests passed (10 tests, 258 assertions). WGPU compiler lane retention was renewed through 06:15 UTC. The latest fleet sample had 16 ready workers and zero eligible idle workers, so builds remain with the native scheduler.

WGPU dev obtained its 768 MiB launch reservation and reached managed Cargo synchronization for the Procedural, Flow and Playbook components. The synchronizer had no Cargo child while React was using exclusive Cargo preparation. The process evidence indicates contention for preparation custody. It does not identify a confirmed stalled lock or owner, and no existing supported path preserves source and component freshness while skipping the synchronization. React continued through multiple preparation recipes and had no issued cut at the last check. Both original launches and their watchers remain active. I renewed prior React lane retention through 06:17 UTC.

The native capacity sample measured 6,785 MiB available and 2,076 MiB effective scheduler headroom with a 2,048 MiB system floor. The fleet sample showed no eligible idle machine and no demonstrated way to transfer either running launch. The active browser finish condition still requires the 13-component boot set and authenticated renderer as applicable, followed by browser checks for viewer and editor across the nine authored examples, plus document transfer where configured. There is no reliable finish time before the final component admission and artifact reuse are measured.


## 05:52 UTC, Dec 5 follow-up

React 31 advanced through selected Cargo preparation and into physical capture. The first capture attempt rejected a changed stage-run Rust command file identity. Its original managed process continued the bounded capture retry. A candidate directory appeared under the snapshot cache, but no admitted digest or frozen Cargo pass was reported at this check. WGPU still has a managed synchronization child and had no listener. Both original launches and the attached React watcher remained live.

The repeated entity catalog generator messages came from different required Cargo preparation selections. The generator compares output bytes and keeps the existing files when they agree. Both observed entity-kind outputs retain their Nov 14 modification time. The repeated messages therefore did not establish edits during this launch. Per-selection Cargo.lock changes and the actual observed Rust file replacement are separate.

Fixed a mounted acceptance gap before the live WGPU listener started. The WGPU component wire check now computes the canonical font, vendor and shard support digest for both ordinary live and frozen WGPU, and compares each complete staged module's support-qualified digest with its activation row. React continues to compare the private instance receipt to its component-only digest. The language-neutral fixture covers a same-ID module replacement, replaced support, missing support, incorrect receipt framing and matching receipts. The focused Bun suite passed five tests. SQLite and an independent Python SHA-256 check confirmed all seven new fixture cases, and Node syntax checking passed. This change strengthens browser acceptance. The production startup and private-copy custody audit is recorded in `📓️activation-identity-design.md`.

The browser hardware preflight used the canonical WGPU Chromium flags on a temporary loopback page. Chromium requested an actual WebGPU adapter and device, submitted a buffer-clear command, and read back the expected zero. It reported Metal 3 with `fallback: false`, then closed. This establishes that the local headless browser can execute GPU work. It does not exercise the SEMIO renderer, launcher, or browser journey.

React 31 advanced to the managed overlay preflight. The prepared parent reaches this boundary only after sealing and revalidating its preparation proof. The active React capture owner physically holds snapshot `5a4ef69cbf21bd3c658b55ecfabf9bbc09cc1a54fc1ddd3855407d17e4ee18ea` (177,000 files). The log has yet to print a digest in a serving-ready record or demonstrate the first frozen boot component. WGPU progressed out of its initial preparation wait and completed two managed synchronization steps. Both launches remain live, and neither listener has been verified.

The combined WGPU identity, mounted launch policy and journey contract tests passed (15 tests, 58 assertions). A separate ticket-local React regression reproduced a coherent same-ID replacement being copied into a private instance with an older source activation identity. The matching publication worked and the two mismatch scenarios failed as expected on the existing implementation. The production correction is in progress with the frozen React launch retaining its admitted inputs.


## 06:03 UTC, Dec 5 follow-up

React 31 explicitly logged frozen source digest `5a4ef69cbf21bd3c658b55ecfabf9bbc09cc1a54fc1ddd3855407d17e4ee18ea` after publishing its canonical browser support files. It detected eight descriptor-emitter inputs that differed from that selected cut and started its emitter prerequisite. The native scheduler helper built locally and published its output to the fleet. One mounted compiler lane was refused on storage commitment and workspace selection continued. WGPU completed its Cargo synchronizations and started its own live-source descriptor emitter. Its real Cargo stream had 180 built artifact records and no error diagnostics at the latest sample. There was no admitted boot component or listener yet for either route.

Fixed React private-instance startup and warm journey reseeding so both require the activation receipt to match every selected staged module together with the actual retained font and shared support bytes. The seed checks the entire set before copying shared artifacts and reuses the already observed raw module digests during the existing verified copy. The same-ID replacement, changed font, changed support and preservation cases passed, as did eight focused existing instance tests. An independent native smoke run opened the physically published prototype font through the repository artifact reader and staged the actual Math browser component into a ticket-local private layout. A matching receipt exited 0. A changed receipt exited 1 with the expected identity error and kept the earlier private module and receipt intact. This is a startup/seed integration check. Full activation, browser serving and session-long immutable custody have additional checks pending. The already-running React 31 cut was captured before these source edits, so its eventual browser result will apply to the authenticated cut.

React's real descriptor-emitter Cargo process uses the selected snapshot manifest and Cargo config. It entered compilation on lane `qe86b74` within the existing home image after the optional separate image was refused. WGPU's independent Cargo process uses the live manifest. The sample counted 48 built artifact records for React and 186 for WGPU with no compiler errors emitted. Both launch handles and the React watcher remained live. The independent combined current suite passed 16 tests with 107 assertions and skipped the long two-server browser case.

An emitter ownership audit found the prepared and live producers use the same mutable mode/platform publication, even while validating different source roots. The runtime later retains a content-addressed emitter pin, but selecting that pin from the shared slot can race replacement, and the prepared parent revisits the shared slot for successive singleton passes. The source-qualified correction is in progress. It will add the emitter as an exact prepared Cargo selection, publish directly to the existing full-evidence pin from the held cut, and thread that one pin through boot and demand.


## 06:10 UTC, Dec 5 follow-up

The original normal WGPU dev owner had 768 MiB reserved against roughly 1.2 GiB of noncompiler overhead in the broker's sample, leaving zero effective compiler budget. Exclusive fallback was progressing at roughly five artifact records per minute over consecutive samples. The original owner had no listener and had published 208 compiler-artifact records before I retired that launch through the mounted launcher. It exited, and I set a managed hold on its descriptor-emitter lane `q7134ea` through 06:38 UTC. The verified native renderer was retained.

The sole replacement WGPU launch, `mounted-cfba2524-75f5-46bd-8a6c-1d93934928da`, obtained an explicit one-CPU, 3,584 MiB retained reservation after waiting for host capacity. It reached the canonical dev source-admission stage. Compiler lane reuse and a positive effective broker budget still need to be observed under this launch. Its mounted acceptance has a six-hour phase deadline and will retain the owned server after full acceptance. The prior renderer and Flow compiler lanes were renewed through 06:40 UTC. React 31 remains on the original authenticated cut and reached 385 emitter compiler-artifact records without reported errors.

Implemented source-qualified emitter ownership for new unpinned Generation3D prototype launches. The exact emitter Cargo package must be in the actual held preparation batch. The producer compiles against the held source, checks Cargo and source evidence, publishes its captured executable and full compiler receipt directly to the existing three-digest pin destination, and reopens its owned reader. The prepared parent passes one pin to the boot and demand owners. Relevant integration routing and simulated compiler capture tests passed, including a separate local run of 11 tests and 276 assertions across the producer, prepared parent and WGPU gate. Active launches were created before these prepared changes. No real compile has yet exercised this new producer path, and neither browser listener has been verified.


## 06:17 UTC, Dec 5 follow-up

React 31 built and published its descriptor emitter from the authenticated frozen checkout. The real Cargo plan reports 611 units and 680.270 seconds. The managed prerequisite attempt `41994f22-c735-4d9f-b83e-2958b3ee283f` completed with result `built`. The freshly linked, published and pinned executable matched the same SHA-256 `80458f0e2a7fedac772b8c28907b2ca6d195f5da8e62faa6396e1e4e2a1eed6c` at 15,239,896 bytes. Independent streaming hashes of the pinned executable, 3,736,843-byte compiler receipt, and 3,698,604-byte index recomputed the actual pin directory digest `21de95111a8ffb3a2e49a683ff945443b1c75eb2e75cd35bf648a2ed8ceca1b0`. Its owned marker declares 4,029 files. This is the original launch's verified pinned-emitter path. The first boot component and browser journeys still need verification.

WGPU 20 reclaimed the explicit 3,584 MiB reservation after the earlier rebook wait and completed nine live Cargo synchronization steps. The funded dev owner and both browser watchers remain active. A compiler budget and actual cache reuse from the funded WGPU emitter pass are still pending.

A bounded WGPU regression reproduced a remaining startup gap: matching component IDs and source-current facts can allow older activation bytes alongside newer published module bytes. The real ordinary WGPU config uses static shared module and extension mounts and guards only captured renderer/font files. The held reader check before serving is in progress. Full lifetime capture remains a larger design item because the current Vite capture has a 1.5 GiB aggregate budget and nine required module sizes are still unmeasured.

React 31 advanced into its first genuine frozen browser component build, native run `w3ihPJy`, after retaining the exact emitter pin. The native job allocator admitted three Cargo jobs under the existing memory reservation. The external one-CPU request does not cap that observed inner build plan. No completed component publication was reported at this check.

WGPU 20 completed 11 Cargo synchronization calls and invoked its live descriptor-emitter prerequisite. It accepted the new reserve and still found one live source input different from the recently published React cut emitter. This is an observed invalidation between the two legitimate source scopes in the old shared slot. The already-running launches use the earlier implementation. New frozen Generation3D launches use their direct pinned publication.

A browser-readiness preflight independently hashed the physical frozen React snapshot ledger to the selected digest. All nine geometry fixtures and three catalog/projection files matched their recorded SHA-256 rows. Both held and live catalog projections declared the same nine Generation3D IDs at this sample. The nine held and live fixture files were byte-identical. This establishes that today's frozen scope has the correct authored geometry references before the real browser run.

Prepared WGPU acceptance now binds the chosen catalog projection and all nine physical fixture bytes to the held snapshot ledger, with a fresh oracle check. Ordinary live WGPU checks unchanged catalog and fixture bytes across wire, journey and transfer. React still uses its existing launch catalog projection. The regression with a real captured checkout confirmed that a same-ID fixture with changed bytes is refused. A separate local rerun passed 14 tests and 34 assertions. Browser behavior remains unverified until the active app routes serve.

A fresh fleet status page contained 15 ready worker records and zero idle records. Its worker reader timed out on part of the view. No eligible alternative placement was established, so both canonical builds remain local.


## 06:29 UTC, Dec 5 follow-up

The exact managed WGPU renderer currentness check now returned false for the previously verified renderer publication. An independent SHA-256 comparison of 4,560 compiled worktree source rows and 712 invocation files, plus 10,625 invocation absence probes, found physical changes in the retained-clone Rust source admission file, the workspace Cargo.lock and the root Cargo.toml. The previous binary and provenance remain available, but are stale against the sampled live source. The active WGPU dev route has its own required renderer recheck and rebuild before listen. No separate renderer build was started while both managed compilers are active.

Frozen Flow is compiling the actual Hub component on the retained lane. Latest observed component counters reached 289 compiled and 26 reused, without stage completion. WGPU's funded live emitter reached 167 Cargo-fresh artifacts and 331 rebuilt without any error diagnostics. Both original active launch handles and their watchers remain live. No browser listener or full acceptance has been verified.


## 06:33 UTC, Dec 5 follow-up

Funded WGPU linked and published a new live emitter at prerequisite attempt `3472c173-b0aa-4348-8490-cc851b322b7c`. The real native log reports 388 rebuilt artifact records and 208 Cargo-fresh records. The deterministic compiler-input fence then refused that publication for current selection because shared source `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs` changed. The original managed dev process began its first bounded live retry. No duplicate WGPU launch was started.

Frozen Flow advanced past preemptive compiler-image reclaim checks. One managed reclaim removed 194 eligible units and reported holding 4,065 active units. Neither build hit a terminal disk-full error. I verified and deduplicated four older identical Wasm captures under this ticket's generated output using atomic copy-on-write clones. Their paths, modes, modification times and SHA-256 contents were preserved. The measured free-space increase across the operation was 583,630,848 bytes, with other activity still running. No active compiler artifacts or receipts were removed.

The existing prepared WGPU owner can request a particular retained cut. It must issue its own real batch for all boot, renderer and unpinned emitter inputs and compare that result to the cut. The current root Cargo manifest and lockfile already differ from React's held cut, and there is no verified WGPU batch for those earlier bytes. Same digest alone does not allow skipping the component driver. Strict mounted WGPU presently requests a fresh cut when that option is selected. Prepared WGPU remains a fallback if the live retry cannot converge.

The collector audit distinguished repeated work from log noise. The initial frozen Flow sample contained nine soft scans and 43 join notices, seven no-result outcomes and one substantive reclaim. The observed threshold was 22.8 GiB soft with a 38.0 GiB target. The cross-process stamp already limits another soft attempt to once per 30 seconds if still due, and hard headroom recovery is separate. A focused change is in progress to skip the automatic image kick and 256 MiB canary when no collector removed bytes, while preserving the kick for actual removals even before host free space reflects them. Both launch handles and the React watcher polled live.


## 06:38 UTC, Dec 5 follow-up

WGPU's original funded process completed 23 total synchronization calls across the initial and retried dev attempts and entered emitter attempt `ca803f7b-5517-49da-8356-bcfb81576b6b`. This is the original mounted launcher and 3,584 MiB capacity owner. The new emitter had entered its shared artifact check, without reporting new compilation or a second completed prerequisite yet. React's first frozen Flow pass reached 484 units compiled and 26 reused, with no component staged.

Separate statfs checks saw 3.017 GiB free in the active Flow lane and 22.269 GiB free on the host. Compiler-image reclaim ran but repeatedly reported that the remaining eligible scope was held. No ENOSPC has been observed. The previous WGPU renderer and live-emitter lanes were retained through 07:06 UTC. No active lane was deleted or manually collected. The completion requirements and their current evidence are recorded in `procedural-3d-completion-evidence.md`.


## 06:41 UTC, Dec 5 follow-up

The funded WGPU retry selected the retained `q7134ea` build directory, admitted all 524 source units, formed a 611-unit artifact plan and received one compiler core. The first actual artifact reuse under this second emitter attempt is still pending. The frozen Flow pass remains active and is above 491 compiled plus 26 reused units, without a completed browser publication.

Landed the soft-reclaim optimization. The aggregate collector now reports the sum of its existing allocated-byte estimates. Automatic reclaim skips the image kick only when its collectors removed zero bytes, and still kicks after a nonzero collection when the physical host-free reading has not increased. Hard headroom and ENOSPC recovery remain on their separate paths. My independent local reruns passed 18 soft-reclaim tests with 182 assertions and the focused hard-recovery test with 15 assertions. No live process was restarted for the production change. A zero-byte collection does not attest whether a previous unrelated operation left trim pending.


## 06:45 UTC, Dec 5 follow-up

The same React frozen Flow pass reached 573 units compiled and 54 reused, with no component staged yet. The prior live Flow run measured 4,311.7 seconds including the compiler and final staging tail. The current run has no final timestamp, and its intermediate rate does not establish a finish time for all 13 components.

The active WGPU retry had 414 Cargo artifact notices marked non-fresh. Both emitter attempts used the same compiler lane and target directory. The lower-level lookup history proves that several identical unit keys were restored in both attempts, while other previously restored keys missed in the retry. These notices therefore count wrapper invocations. They cannot establish 414 actual recompilations or the cause of the individual misses. The retry remains live with no reported compiler errors or completed second emitter yet.

## 06:51 UTC, Dec 5 follow-up

Funded live WGPU emitter retry `ca803f7b-5517-49da-8356-bcfb81576b6b` linked a real executable in the retained compiler lane and recorded its completion. Component initialization entered the content-addressed emitter capture for `ded20a4f46635ff82746b92242e590356ab36602962006ff7404b8930299bcbe`. The WGPU renderer currentness check, native boot closure, listening endpoint and browser runs remain ahead.

React Flow reached 637 compiled units and 54 reused, with one active unit at 33.3 minutes and zero components staged. The scheduler emitted a frozen budget heartbeat while work already admitted continued. Both native owners and the browser acceptance watchers remain active. Completion is still hours-scale if the closure needs repeated cold builds, with the historical 72-minute Flow pass only a reference for the first component. More parallel agents have no effect on a single compiler bottleneck or a one-core memory admission grant. The 5,632 and 3,584 MiB reservations keep the two builds active without starting a competing compiler.

The reuse audit found that passes inside one native generation receive the same target and build directories from `native-build/🧩️component-pass/🟦️.ts`. Separately issued component runs still need compatible lane, source, target, profile and feature identities to reuse their common units. The next component's actual target, unit graph and wrapper hit events will be the first evidence of its reuse rate. The React pass subsequently reached 663 compiled units, 54 reused and one running at 34.3 minutes. The host has ten cores, with budgeted dev compiler concurrency limited to one per launch and 21.3 GiB workspace storage available in the sample.

## 06:56 UTC, Dec 5 follow-up

The funded WGPU launcher finished the content-addressed emitter capture. An independent pin check found executable SHA-256 `80458f0e2a7fedac772b8c28907b2ca6d195f5da8e62faa6396e1e4e2a1eed6c` in the physical binary, compiler index and owner receipt. The same mounted run then entered its 13-component native build, selected compiler lane `p2cc2aa`, and began source admission. Its initial native build heartbeats still showed zero compiled units and zero components staged. React frozen Flow reached 689 compiled units and 56 reused with one running at 37.3 minutes. The exact owned process trees were alive and had no TCP listener at the inspection.

The host recorded memory pressure with a transient capacity rebook wait; WGPU source admission and React compilation continued. Workspace free space varied near 20 GiB. A bounded disk audit found no high-value cleanup target with both proven ownership and expiry after excluding active lanes, retained renderer, source cuts and unknown owners. Fleet remains unsuitable in this sample because its own hard disk reserve was unmet. Neither launch or watcher was replaced.

The independent React watcher has its own three-hour deadline and can reattach to exact live PID 11619 and the original source-selection bounds. WGPU's six-hour mounted owner deadline is distinct. That owner closes its process on acceptance failure or expiry, then retains serving only on a successful run. Exact ownership and the same-launch React watcher command are recorded in `launch-deadline-audit.md`.

At 06:57 UTC React reported 703 compiled and 57 reused with one in flight. WGPU completed the sampled 1,331-unit source-admission traversal for a build pass, then its outer capacity lease entered a rebook wait behind two earlier requests. The mounted owner and native runner remain alive. The native heartbeat had zero compiler units and components staged at 4.1 minutes. The host briefly sampled normal pressure again, but the queue still reported negative spare beyond the configured floor. The traversal is evidence of source admission only, not a component build result.

## 07:00 UTC, Dec 5 follow-up

Renewed the retained WGPU renderer compiler lane's managed affinity hold through 07:28:40 UTC. The renderer still needs a fresh currentness check after component closure. The live WGPU reservation remains active at 3,584 MiB but is trying to rebook that same amount for component-build work. Its native owner is the warm generation `wSZ6gxv`, with 11 passes covering 13 components. Source admission finished, and no compiler units or staged components have been reported. The concurrent graph plan and React grants still constrain the queue.

React reached 710 compiled units and 57 reused at 42.8 minutes. The exact active Flow lane has a separate 16 GiB macOS image, with 2.168 GiB free in the 07:00:30 sample while the host had 20.395 GiB free. The shard's 768 MiB hard watermark is a partition pressure threshold and does not reserve remaining link space. The managed growth implementation requires release of the lane on macOS, so the active compiler was left intact. The repo's current acquisition and out-of-space mechanisms carry typed headroom/refusal outcomes. Their use for this attempt depends on the exact build's terminal result. See `react-flow-lane-headroom-audit.md`.

At 07:01 UTC the same WGPU owner rebooked its 3,584 MiB capacity after 299 seconds. The actual Cargo child PID 49703 had entered `build --target wasm32-wasip2 --profile prototype` against the live Hub manifest with Flow, Playbook and Procedural selected together. This confirms it moved past the component-build memory gate without a restart. No WGPU component artifact notices had arrived in the sample.

By 07:02 UTC the first WGPU pass had compiled 26 units, reused one reported fleet-cache unit and had one compiler running. The actual unit graph on disk is 1,448 units with three roots. React reached 724 compiled, 60 reused and one running against its 1,080-unit Flow-only graph. Its heartbeat also reported one fleet-cache restore. These are unit-level cache hits during local native compilation, distinct from placing a full compiler action on the fleet. Physical free space in the React shard was 2.091 GiB with 22.002 GiB on the host. No component had staged in either launch.

The WGPU plan's observed unit graphs have 2,444 distinct topological identities across 9,987 entries. Most later ThinLTO plugin passes share 849 of 851 units with an earlier regular pass. Only 150 additional identities would match in a control that ignored LTO alone. This is potential higher reuse within the same generation, subject to physical target placement, cache events, and provenance. The evidence and comparison method are recorded in `wgpu-component-unit-graph-audit.md`. The previous Flow link output was ~329 MiB on the same React compiler shard, and its later staging uses the separate component image. The artifact size is a lower bound and does not establish a safe link-space forecast.

## 07:11 UTC, Dec 5 follow-up

React31 terminated with exit 1 and its observer terminated after loss of the owner. Its last scheduler evidence was 752 compiled and 72 reused. The admitted native reserve stopped the build with 2,047 MiB free and 2,048 MiB required on the lane. This was the in-flight reservation check, not the partition's lower generic hard watermark. After release, the 16 GiB lane had 14.047 GiB free with no resize ledger entry. The prior 345,065,479-byte Flow WASM remained, but the inspected old target's dependency directory was gone. I renewed the remaining lane hold through 07:36:54 UTC. Automatic cleanup or another owner may explain the release; the responsible actor was not established.

The exact old source digest still exists. Its root Cargo manifest and Cargo.lock differ bytewise from live inputs, so I selected a fresh canonical prepared launch instead of trying to reuse an old process-local custody proof. React32 queued without starting the build. Its explicit outer scheduler raised the request from a 5,632 MiB minimum to 9,651 MiB using a learned compile-class estimate. I cancelled only that owned queued attempt and launched React33 through the explicit 5,632 MiB managed capacity interface. Top priority applied to its own scheduler job allowed it to reach host admission without stopping other jobs. At the sampled admission it was 472 MiB short of the configured memory floor. Observer session 4279 is armed against React33 outer PID 69310 and the new launch log; build tool session 4212 is live. WGPU remains on its original owner and reported 307 compiled units and three reused at the 16.6-minute sample.

The in-flight reserve recovery gap is being addressed in the native build path. A normal idle lane re-acquisition can choose a different lane, and a time-based retention hold permits eviction under pressure. A safe recovery therefore needs to hold the exact lane claim across settled compiler shutdown and detached managed growth, then prove same-lane capacity before resuming the frozen generation.

At 07:12 UTC WGPU reached 358 compiled units and five reused, with one active and zero staged. The exact React33 owner and watcher sessions remained live and the reserve request was still waiting. The native watchdog now carries the confirmed availability and reserve in a typed ENOSPC for both compilation and staging. Its neutral fixture and SQLite verification passed alongside 21 focused tests, with the original cancellation behavior still in effect. Automatic same-lane recovery remains open. The ordinary pool claim covers whole-lane collection, while the finer unit collector's in-shard marker is unavailable through detach and remount. A dedicated outer recovery marker can address this without suppressing owner-authorized pruning on ordinary lane acquisition.

## 07:16 UTC, Dec 5 follow-up

Native WGPU reached 446 units compiled and seven reused at 22.7 minutes, with one active compiler unit and zero staged components. Its outer launcher, Cargo 49703, and mounted watcher are still alive. React33 launch PID 69310 and acceptance watcher remain live. A machine capacity evaluation put its exact request first and blocked it for memory at 4,607 MiB available under the effective capacity limit versus 5,632 MiB required. The subsequent ordinary 4,096 MiB request was in queue-order wait. Top priority on the inner request would not increase the actual headroom and was left untouched.

Fleet origin disk recovered above its hard reserve, reporting 33.5 GiB free versus 27.4 GiB required. Worker reports still showed 15 ready and no idle workers, and offload telemetry listed the running native compiler locally. Several report sources were incomplete. No verified worker or supported remote owner handoff for the held React build was identified. Unit-level fleet cache remains usable where authority matches.

Parallel recovery work now covers two owner boundaries: a parent-volume exact-lane recovery lease plus managed same-lane growth, and compiler watchdog attribution plus the bounded resume inside the same awarded lane. Staging disk shortfalls must retain their current independent handling. No active launch has been restarted for these changes.

## 07:21 UTC, Dec 5 follow-up

Native WGPU reached 565 compiled units and ten reused at 28.2 minutes. No component was staged at the sample. React33 remains queued at managed memory admission with its watcher live. A bounded process audit found no proven terminal-launch process from this ticket that could release useful host memory. No other work was stopped.

The same-compiler-volume recovery is now wired through the managed pool and the plugin's native component driver. The owned lane retains its external process claim while its inner liveness marker is briefly absent. The driver requires a settled compiler attempt and an unambiguous limiting device, preserves the existing cancellation and staging behavior, and retries once only when the managed image owner verifies growth of the same backing image and sufficient free space. I reran the pool and storage-gate suites together and got 38 passing tests, 1,033 assertions. The fake lifecycle handoff was still being integrated at the time of this sample. No physical APFS resize or real application recovery has been verified.

An alternate sequence may avoid a second cold native closure. Both ordinary live clients use the same prototype publication root and boot closure. Once all 13 current WGPU publications exist, an ordinary live React launch can select the already-prepared modules after the usual currentness and support checks. It still has to build and verify its own React bundle and activation. Explicit emitter selection or a prepared source cut can change reuse. This is a fallback contingent on actual current evidence, and no existing launch was replaced for it.

At 07:23 UTC the exact React33 request was admitted with 5,632 MiB at 7,721 MiB host available and a 2,048 MiB floor. The original owner began real source preparation and regenerated the entity catalogue before running declared Cargo recipes. The observer remains attached to PID 69310. WGPU reached 608 compiled and ten reused at 30.2 minutes. I extended the managed holds of the prior WGPU renderer compiler lane and the prior React Flow compiler lane to about 07:54 UTC at 32 GiB host free.

The subsequent independent two-suite rerun exercised the actual handoff transition against real process claims and a simulated image lifecycle. It passed 39 tests and 1,066 assertions. The pool owner's latest isolated rerun passed 16 tests and 117 assertions, and the temporaries collector suite passed 20 tests and 796 assertions. A replay review is tightening attribution so an attempt that has started side-effecting stage work or contains jobs cannot be replayed automatically as a simple compiler-only attempt. A physical resize and full native application recovery are still unverified.

At 07:25 UTC the post-review combined verification passed 40 focused tests with 1,078 assertions. The replay guard excludes completed or started side effects and job plans from the exact-lane retry. The actual warden and generic image-relief wrappers preserve the typed reserve result, and unrelated operating-system ENOSPC still follows its existing route. The targeted worktree whitespace check passed. The React replacement continued through its owned preparation recipes. Latest WGPU sample: [native-build] 639 unit(s) compiled, 115 reused (111 local, 4 fleet), 0 running · 0/13 component(s) staged · 0 stage(s) running · stage cache 0 local / 0 fleet hit(s) / 0 miss(es) · cpu 26.4 % · rustc RSS 0.0 GiB · charged 0.0/0.2 GiB · admitted-wait 0 · 32.2 min

## 07:29 UTC, Dec 5 follow-up

The same React33 PID 69310 passed multiple selected Cargo update and fetch phases. The bounded log comparison counted 13 recipe execution notices and three distinct recipe identities, equal to the completed recipe counts in React31. It has not yet logged an issued source digest or descriptor emitter selection. The progress suffixes in `cargo:preparation:state:<n>` count filesystem operations, not files or percent completion. Both owned process trees were alive and had no TCP listener at the inspection.

WGPU remained in the 1,448-unit group with 664 compiled and 115 reused at 36.2 minutes. Neither a linker success nor component staging was observed. Both watchers were polled live. The managed pool recovery change has a separate real APFS primitive check: the existing isolated shard test passed 19 assertions, moved its own mounted shard from 1 to 2 GiB and verified held/busy refusal, retained files, receipt and ledger. It cleaned its isolated mounts. That check was not an application attempt. The additional validation compares physical backing identity and mounted capacity before and after the operation.

At 07:31 UTC the isolated APFS rerun passed 21 assertions after adding an exact backing device/inode comparison and a mounted filesystem capacity measurement. The same image grew from 1 to 2 GiB and retained its files and durable metadata. The test cleaned its two owned mounts and scratch directory. The isolated test's input budget is synthetic. The result verifies the managed image mechanism used by the compiler lane, while the combined pool/driver tests cover custody and retry decisions separately. WGPU reached 690 compiled and 115 reused at 38.2 minutes. React33 was still running declared preparation with no issued source digest or descriptor emitter notice.

## 07:33 UTC, Dec 5 follow-up

React33 rejected its first snapshot observation because the APFS verification test source changed when its same-backing checks were added. It entered bounded attempt 2 of 5 under the same owner. The workspace snapshot selects root entries and recursively walks them, so the framework test is included by that capture boundary. The log does not establish that a Cargo preparation recipe reads this test. No narrowing or override was applied. A read-only audit is checking whether an authored exact closure can cover this case without weakening custody.

The WGPU build's same `cargo` PID 49703 was still active and its Rust compiler was executing `semio_plugin_actor_input_wire` at 96% of one core in the process sample. React's owned preparation child was using CPU and about 2.4 GiB resident. Both watched process trees had no TCP listener. The host sampled normal memory pressure and briefly negative budget headroom for new reservations, so no additional compiler was started.

At 07:43 UTC the same React33 launch passed the retry and took source cut `6d3e4435d560b50685def1aabb91cd2f5f2210e57b379785410dd373dca42927`. Its on-disk snapshot ledger recomputed to exactly that digest, with 177,046 files, 324 links and 1,972,047,090 bytes. The captured APFS test now matches the live test bytes. Owned Cargo PID 23071 was building the descriptor emitter's prototype manifest directly from that physical cut. Cargo had reported 325 wrapper-invoked units at sampling. Neither Cargo non-fresh flags nor that sample count distinguish real compilation from wrapper cache restore. The log shows generation of a new content-qualified emitter rather than selecting the old physical source without review. The pending browser watcher remains attached to the original owner.

WGPU's same native run passed 712 compiled and 118 reused at 42.7 minutes, with zero components staged. The capture-boundary comparison is in `prepared-cut-membership-audit.md`. GIS component scoping changes held dependencies and demand, while the actual current snapshot API can only narrow top-level roots and then recursively selects all descendants. The safe narrower design requires a closed per-path Rust and TS/runtime input selection plus verified listings and absences. There was no basis for excluding runtime-facing ancestor trees or all tests in today's launch.

The replacement cut's whole-ledger SHA-256 and nine authored geometry fixtures were independently verified with a streaming Python read. Both launch catalogues and the procedural composition descriptor match their held-ledger hashes and the live bytes. Their Generation3D selection has the same exact nine IDs as the physical fixtures. This evidence is scoped to the new cut. Browser rendering and document-transfer checks remain pending.

At 07:44 UTC WGPU reached 841 compiled and 146 reused, including 20 reported fleet-cache restores, with one active unit at 51.2 minutes. No component had staged. React's authentic-cut descriptor pass had 366 wrapper-invoked records and was still running after 410 seconds. No executable publication, native boot component, or listening owner was reported in this checkpoint. The host volume had 28.45 GiB free.

## 07:47 UTC, Dec 5 follow-up

WGPU reached 879 compiled and 146 reused at 54.2 minutes. It has not yet staged a component. An independent physical sample verified that its compiler output and target share the 96 GiB managed compiler volume, with about 28.7 GiB available at sample time. The later staging directory is on the separate component volume with about 13.1 GiB available. Thus the active WGPU pass does not inherit the previous React Flow build's separate 16 GiB compiler-shard limit. Remaining link peak and host-backed growth are unknown. Both builds share the host disk, which measured 28.25 GiB free in the newer sample.

React33's exact-cut emitter pass reached 440 Cargo wrapper-invoked records. A bounded lane lookup sample on `q5cc940` found 75 local cache hit records, three fleet cache hit records, and 305 cache misses. The independently bounded lane event tail had hits and matched miss/publish activity. These are sample event records rather than total cache hits or unique recompilations. The owned build retained its reservation and had not reported a completed emitter executable. Both build and watcher handles were confirmed live; neither launch owned a TCP listener.

## 07:49 UTC, Dec 5 follow-up

Renewed the prior WGPU renderer compiler lane's managed affinity hold through 08:19:19 UTC and the prior React Flow compiler lane's through 08:19:23 UTC. The live builds remained on their own owners. Local compiler throughput continued. The React emitter reached 481 wrapper-invoked records after 740 seconds, while WGPU reached 888 units compiled and 149 reused at 56.7 minutes. Neither has a new linked or staged component result yet.

The WGPU broker audit confirmed that a primary Wasm cdylib link can ask its authenticated parent for additional memory and must still satisfy physical headroom and the warden. Existing progress with a low charged budget, one running Rust unit, and zero admission wait does not require restarting. On a final link, a sustained bounded wait with no active compiler or an explicit growth/physical refusal would indicate a different condition. No such link request was observed in the sample.

Fleet status at the same time identified both active Cargo jobs as local and reported 15 ready, zero idle workers. The host content store was 1.5 GiB above its own hard reserve. Cache hits remain available where unit identities match, and no separate fleet placement was started.

## 07:52 UTC, Dec 5 follow-up

React33's descriptor emitter reached 527 Cargo wrapper-invoked records at 890 seconds. WGPU reached 897 compiled and 149 reused at 59.2 minutes. Neither run showed a new publication in the sample. Both exact build and watcher handles remain live. The workspace free sample was 28.39 GiB.

The prepared emitter route does not emit the same prerequisite stage markers as the earlier live route. Its evidence chain is the raw executable Cargo event, same-owner exclusive capture and shared read of its emitter pin, and native component use of the pin under the same held proof. The pin key hashes the binary, compilation receipt and index hash tuple. I checked the format against the previous retained artifact and set up an independent comparison for the active exact-cut binary, receipt and retained index when its owner publishes them. The current attempt is still before the raw link.

At 07:57 UTC WGPU's initial three-component Hub pass exited 101 after 3,314 seconds with zero links. Its raw Cargo JSONL has error E0599 at the typed-operation caller. The failed compilation's temporary provenance receipt binds StepContext source to SHA-256 `b277cc0765056e9b8a2d19c89b8750563412831bc938b9d8420ee2d8f9df3256` and lists the step-context compile units as observers. The physically captured 79,855-byte file has no adaptive-work method. The live provider and React33 frozen provider are byte-identical at `4fb97996d054bbbdb95f997df4ea9412f7255ed965db664a023cc0151c9ede58` and define the method. The live and held caller bytes also match. This establishes the concrete stale provider input without changing the present Rust API. The next existing cargo PID 63153 built Flow BIM in keep-going pass 01; its 3,072 MiB admission is for that next pass, not yet a retry of the three failed Hub roots.

Around 07:59 UTC React33's exact frozen emitter linked at 15,239,896 bytes, with SHA-256 `80458f0e2a7fedac772b8c28907b2ca6d195f5da8e62faa6396e1e4e2a1eed6c`. Same-owner exclusive capture and shared read identify pin `7a030beef248fec7197f7d157a87699c55f071df36ea2df8b28bab4dd121630e`. I independently recomputed the pin from physical binary, compilation receipt and index bytes; checked the binary fingerprint in the compiler unit and retained index; and bound the manifest path to frozen digest `6d3e4435d560b50685def1aabb91cd2f5f2210e57b379785410dd373dca42927`. This is a new verified receipt and pin even though the binary content matches the earlier emitter.

At 08:01 UTC the original WGPU keep-going generation was still accumulating independent units in pass 01, reporting 1,017 compiled and 174 reused overall, with no component staged. I left that owner running. Its existing driver checks failed-pass source observations after downstream work settles and can return a typed concurrent-edit retry with managed lane retention. A separate duplicate launch would compete for its current compiler reservation. If the owner later terminates, the normal live route is the warm recovery candidate after rechecking current inputs. The exact React held digest is a fallback candidate: live and held root Cargo manifest, lock, configuration and Hub manifest match in the sample, but WGPU still has to issue and verify its own renderer, emitter and component preparation batch. A prepared build can change grouping and lane affinity, so its reuse is conditional.

## 08:04 UTC, Dec 5 follow-up

React33 completed the exact-cut emitter and published canonical browser support shims and shard worker. Its scoped production instrumentation counted 611 planned units, 424 compiler invocations, 156 local unit restores and 16 fleet restores. Measured Cargo time was 1,196.812 seconds, and consume/pin time was 75.013 seconds. The owner remained active after support publication, but neither a native Flow heartbeat nor a listener had appeared in the sample.

The existing WGPU keep-going Cargo child is still Flow BIM on the original owned build directory. WGPU reached 1,028 compiled units and 174 reused overall, with no stages complete. The process snapshot caught an active Rust child, and the managed host sample showed only 632 MiB of headroom for new reservations. No additional compiler was started. I tasked a bounded investigation of early verified drift recovery for a serial first pass before any link or stage side effect, using the existing single-pass machinery and keeping the active processes intact.

At 08:05 UTC React's support publication was still its latest log line. The same owned Bun PID 91510 sampled at 86.4% of one core with 3.2 GB resident and an open file under the exact held checkout. That is activity within the frozen source tree after support publication. It does not identify a particular call or establish that a Flow Cargo child has been issued.

At 08:07 UTC React33 entered native generation `wLQUkWP` with one pass, one component and no jobs from exact source cut `6d3e4435d560`. The lane record identifies the component as `semio-hub-flow-component` and the selected lane as `p69b0af`. Its separate 16 GiB compiler volume had 14.039 GiB free. Three slots were selected from the admission plan, with `CARGO_BUILD_JOBS=1` limiting the actual local jobserver to one. The new cohort had begun full native input checks; the graph, compiler units and completed component publication were still pending in this checkpoint.

At 08:09 UTC the live React Flow Cargo process was PID 79710, targeting `wasm32-wasip2` and selecting `semio-hub-flow-component` from the exact held Hub manifest. Its actual graph on disk has 1,080 units and one Flow root. It reached 28 compiled and 21 reused at 2.9 minutes. WGPU's keep-going build was still active and reached 1,185 compiled and 213 reused overall at 76.2 minutes. Neither run had staged a component.

The first-pass warm recovery follow-up allows only a live, strictly serialized, job-free grouped plan to retry its first affected pass before publishable effects start. It uses the existing exact dependency drift evidence and requires the re-observed grouped Cargo graph to equal the first plan before resuming the same owned lane. Focused verification covers eligible and excluded paths, refusal of a changed graph, and existing single-pass behavior. The independent failure-churn suite passed all 42 tests with 160 assertions, and the scoped whitespace check passed. The driver streaming test's direct route refused because it needs an issued parent Script invocation; the managed file route was waiting for workspace edit-health and had not started a test compiler. That integration test was not counted as passed. The running WGPU owner predates this code.

## 08:11 UTC, Dec 5 follow-up

The same React Flow owner reached 51 compiled and 30 reused at 4.9 minutes. WGPU's keep-going owner reached 1,237 compiled and 222 reused overall at 78.2 minutes. Neither run had a component staged. All three live process handles completed a bounded observation and remained active.

The final targeted grouped drift suite passed 43 tests and 176 assertions in my rerun, including the one-slot/no-fleet serialization fixture. The managed test-file dry-run confirms the streaming integration belongs to the `native-component-streaming` process suite and is runnable on this host. It did not execute the suite. Only 820 MiB of managed headroom was available at this checkpoint, so I kept the active native builds funded rather than starting an extra test compiler. The previous managed test attempt was still in edit-health when cancelled; no streaming result is claimed.

At 08:12 UTC React Flow reached 61 compiled and 31 reused. WGPU reported 1,262 compiled and 223 reused across the failed Hub pass and its keep-going work. The separate active Flow and BIM raw Cargo streams had no compiler error or component link in the inspected records. Both dev owners and the React watcher polled live again.

## 08:15 UTC, Dec 5 follow-up

The running WGPU BIM graph has 851 planned units and includes both StepContext provider target variants and the typed-operations consumer from the failed lean pass. The four physical provider metadata files matched by each pass's actual Cargo artifact events gave a targeted coherence signal. In the failed lean pass, artifacts `493e6749abf4e9ef` and `144491ae8cf7ba81` contain the existing receiving-work identifier but zero appearances of `with_native_receiving_adaptive_work`. The two active BIM pass metadata files `c2112c301a4c7292` and `1fe9b72979b661c5` each contain the adaptive identifier once. This is a byte-level comparison of the compiler metadata, not a proof of the complete source digest, exported signature, or final component. At 353 wrapper-invoked records the BIM stream had no error-level diagnostics and the consumer's artifact had not appeared. This supports retaining the useful keep-going work while monitoring it through an actual compile result.

React Flow reached 67 compiled and 35 reused in the early 08:13 observation. Neither app had a component staged or an observed listener in this cycle.

At 08:16 UTC React Flow reached 88 compiled and 39 reused, and WGPU reached 1,306 compiled and 231 reused overall. Sustained activity remained visible in both owners. The active React compiler volume had 13.93 GiB free and WGPU's shared compiler volume about 29.1 GiB. The earlier WGPU renderer compiler lane's affinity hold was renewed until 08:45:51 UTC. The React and WGPU component lanes are under their live owners, so no additional timed retention was applied to them.

## 08:20 UTC, Dec 5 follow-up

Three bounded observations retained the existing live sessions. The raw React Flow and WGPU BIM logs reached 165 and 426 wrapper notifications respectively at 08:19 UTC. Neither raw stream had emitted the typed-operation artifact, a final component, or an error. For BIM I cross-checked the 851-unit topology against package, target, features and platform observed in the raw Cargo stream. At 08:17 UTC it matched 393 of the 665 transitive dependency units of the affected typed-operation consumer. That measured prefix explains why a method-bearing provider artifact does not yet yield a caller verification. Unmatched rows are unconfirmed, not inferred recompiles. The fleet still reported zero idle workers, and local managed headroom was 875 MiB in the same interval. No additional compiler was started.

React: [native-build] 179 unit(s) compiled, 58 reused (52 local, 6 fleet), 0 running · 0/1 component(s) staged · 0 stage(s) running · stage cache 0 local / 0 fleet hit(s) / 0 miss(es) · cpu 48.7 % · rustc RSS 0.0 GiB · charged 0.0/0.0 GiB · admitted-wait 0 · frozen · 14.4 min

WGPU: [native-build] 1384 unit(s) compiled, 250 reused (206 local, 44 fleet), 0 running · 0/13 component(s) staged · 0 stage(s) running · stage cache 0 local / 0 fleet hit(s) / 0 miss(es) · cpu 18.3 % · rustc RSS 0.0 GiB · charged 0.0/0.1 GiB · admitted-wait 0 · 87.2 min

## 08:28 UTC, Dec 5 follow-up

When managed headroom recovered, I ran the native component streaming test through its declared `repo test-file` owner. Snapshot `7bfbb36ad3f9` contained 181,731 files and took 244.11 seconds to verify. The remote cache-health check returned HTTP 503, and the runner selected its normal local route, booking 526 MiB after about 27 seconds. The owner entered the actual suite and produced a terminal failed per-file row. The first test failed after 4.1 seconds with `Native graph planning admission closed`, and the other reported failures followed closure of that shared test Original. These are not seven independently established causes. The earlier edit-health wait and the remote fallback are separate from this actual test result.

The planning owner now closes its gate to new work while still allowing operations already admitted to check their real cancellation control and settle. I independently verified both focused tests and all 24 assertions, including the issued-control case. The managed streaming rerun is live as session 36688 and produces its own `managed-native-streaming-integration-0828.log`. It may reveal another initiating error that the original cleanup message hid. The active application launch processes were not changed for this test or fix.

## 08:35 UTC, Dec 5 follow-up

The local repo launcher briefly failed before executing even `capacity status`. Live policy had gained the optional 2,048 MiB nested task plan floor, together with its consumer and test, while the strict process host-capacity schema still rejected the new key. I added the corresponding optional bounded integer property to `definitions.Estimates`. The real repo command startup and scoped diff check passed afterwards. Independent AJV verification accepted both the authored policy and omission of the optional property, and rejected zero, string input and an unrelated extra key. This did not restart either dev owner.

The managed streaming rerun pinned `ea524e955087` in 19.29 seconds using 11 copied files across two rounds. I increased only its own 768 MiB request's priority because the other waiting 4,096 MiB request exceeded the measured managed headroom. It remains in the normal general-lane gate and has no test result yet. Its earlier failed result and the new planning-owner focused tests remain separately recorded.

WGPU's active BIM pass produced Wasm archive `libsemio_plugin_instance_typed_ops-c289da98f4c4925c.rlib`, 43,234 bytes, SHA-256 `27e8ea4048f15b97901c617c52900f6de7d7ae3ff5fa63df0b7ae57e336bd`. This is the actual consumer that failed in the earlier Hub pass. Its companion metadata is present, and no new compiler error was seen in BIM at 793 artifact notifications. The BIM component itself had not yet linked. React Flow reached 525 compiled and 99 reused. The host volume sampled 25.71 GiB free with both owners still active.


## 08:42 UTC, Dec 5 follow-up

Both dev build owners and the independent React watcher remain active. React Flow on the held source cut emitted its own Wasm library for the typed-operations crate that failed in WGPU’s old lean pass. Its Cargo stream reached 690 wrapper-invoked records. WGPU BIM reached its final component cdylib compiler unit, PID 43491, after 833 wrapper-invoked artifact records and no reported error. There is still no observed successful BIM link or stage. Nine planned passes follow BIM. The current WGPU release requires a replay of the failed Hub pass, either by its existing source-freshness retry or by a new admission. Link and cache timings for the remaining work are still unmeasured, so there is no reliable browser-ready ETA.

The machine has 10 CPU cores and 16 GiB RAM. Both native owners use one Cargo job each under memory control, and workers from the available agent slots independently checked disk custody, the WGPU pass order and retry policy, and test admission. The work fleet reported 15 ready, one working and zero idle; existing builds continued on the local fallback and used 52 fleet restores in their latest combined progress rows. The host disk dipped to 24.65 GiB and the managed soft-watermark reclaimer started, with 10 GiB requested. I left its custody checks in place. The active component lanes stay with their owners and the separate WGPU renderer affinity hold now expires at 09:10:49 UTC.

The managed streaming test’s general lane had 0 MiB of room even with queue priority, because the two native reservations and the two growth grants reserved the lane’s budget. The focused planning tests are still the latest completed verification of the fix. I sent SIGTERM only to the existing test process after confirming its PID and command. Its terminal log shows it had been admitted with 540 MiB immediately before the signal and started the native-component-streaming runner. It exited 143 after about five seconds of runner activity, without a test verdict. I restarted that test with the official interactive lane setting, under normal capacity enforcement with local fallback. Session 24436 is capturing its source snapshot and logs to `managed-native-streaming-integration-0842-interactive.log`. Neither dev build was interrupted.

The interactive test sealed snapshot `d7c31efaece5` in 14.23 seconds, using 34 copied files over two rounds. The cache-health check returned HTTP 503. The local request advanced from the general-lane rejection to actual host-memory admission and queued behind the disk reclaimer, which then ran. The host subsequently reported 24.67 GiB free and marked the managed reclaim futile. The test still awaits enough real memory, and there is no new integration result.


## 08:45 UTC, Dec 5 follow-up

The interactive rerun entered the managed native-component-streaming suite with 695 MiB of its 768 MiB request, after the disk collector released its grant. It returned exit 1. The initiating test ran for 4.96 seconds and failed at `cargoProfileConstraintsForOwnerV1` through `planCargoProfilePolicyV1` and `passHistoryProfileV1`, with `Registered actual Cargo profile workspace owner required`. The remaining six failures inherit the closed shared Original. This is a different initiating error from the earlier graph planning admission failure. The runner verified all 2,468 read inputs still matched the live tree. I corrected the earlier test status above after checking its terminal log.


## 08:50 UTC, Dec 5 follow-up

WGPU BIM pass `prototype-01` exited 0 with one component linked. The raw artifact is 60,443,975 bytes, SHA-256 `e8aaf90080dab84b7ea2d2310afbad57faa671e1db6247ef2c58ebd964a139e7`, with valid WebAssembly component magic. The descriptor and native transpiler returned and left local outputs. The pass then reported a checksum-backed source-provenance inconsistency, with two versions of the job outcome budget crate. The newer 73,844-byte version `b89a53fb32a01a67ed884b5d2f2d4d772c39d08725c2d6c5a74b19c7fcaa11ab` matches live source and the pinned React cut. The old WGPU run therefore lacked publishable release provenance for both the lean Hub and BIM passes.

After the BIM stage settled, I stopped the old WGPU owner through its mounted watcher's SIGTERM handler. The watcher reached its terminal state and its recorded descendants were gone. The pooled compiler lane `p2cc2aa` and the linked BIM Wasm remain present. I then started a fresh normal live WGPU launch with the same grouped Cargo affinity, local fallback, and its own mounted browser acceptance watcher. The replay is session 72569, log `procedural-3d-wgpu-mounted-21-coherent-replay.log`. The current typed-operations provider and consumer and the newly reported budget file all match the React held cut. The replay will validate actual compiler input use again. React Flow stayed live and reached 757 wrapper-invoked records with no observed compiler error.

The native streaming history-key fix now uses the same pure Cargo role and target-profile selection as the actual compiler planner. It no longer requests registered workspace authority merely to determine the artifact's LTO history bucket. Actual compiler policy still requires a registered repository owner. The new neutral regression passed with 11 assertions, and the 22 existing profile suites passed with 1,135 assertions. The managed test started across snapshot `3c6f79a16c5c` in session 57174 and reached the actual runner, with its terminal verdict pending at this observation.

The managed streaming test requests genuine nested Cargo capacity even though the fixture stubs Cargo’s output. The waiting growth request names its own 768 MiB test grant. Its allocated and waiting amounts have changed as capacity is sampled and there is no verdict yet. The fresh WGPU launch is also live behind normal capacity admission at 3,584 MiB. I placed a timed hold on its now-idle grouped lane through 09:21:41 UTC so the healthy linked WGPU output and potentially reusable units remain available during that wait.


## 08:57 UTC, Dec 5 follow-up

Managed native-component-streaming session 57174 returned an authoritative failed per-file result after the owner's 420-second deadline. It had been admitted with a 768 MiB root grant and later waited on an owned nested Cargo growth request of about 2.9 GiB and on an attempt to rebook the root grant. The 0848 log has no individual assertion verdicts. The local run followed a content-store HTTP 503. It was pinned to snapshot `3c6f79a16c5c`; four of its 2,471 tracked inputs changed live during the run. The test process and its capacity requests have exited. The focused history and profile tests remain the completed verification of the profile fix.

React Flow reached 832 raw compiler artifact notices with no error or final link. The fresh WGPU launcher is still live at its 3,584 MiB capacity gate. At sampling there was only 225 MiB of managed headroom with a live 6,041 MiB graph-plan reservation and a 5,632 MiB React reservation. I retained the original WGPU request and its warm lane. The completion checklist now reflects the valid BIM link, rejected provenance and pending coherent replay.

WGPU was admitted at 08:58 UTC with its full 3,584 MiB booking following the end of the unrelated host graph-plan grant. The mounted owner created run `mounted-2823c0a4-a7d0-4a3d-8cd5-671c157e5fde` and its normal dev child began source admission. React Flow reached 844 raw artifact notices in the same interval. Both dev processes and the independent React watcher are live. Neither app has an accepted browser listener yet.


## 09:02 UTC, Dec 5 follow-up

Both dev owners and the independent React watcher remain live. React Flow reached 884 raw compiler-artifact records. The new WGPU owner completed generated inputs and Cargo dependency synchronization. It has not yet announced a new Cargo generation, so there is no evidence it has reused the warmed p2cc2aa lane or the old emitter.

The host volume reached 22.36 GiB free, with its hard watermark at 13.5 GiB. React lane p69b0af had 11.82 GiB free, and its active pass has a 2 GiB floor. The managed host reclaimer has now made three futile attempts and was in cooldown. I tried an official dry-run for unused source snapshots, but it never received its 2 GiB capacity grant. I cancelled only that advisory waiter, confirmed terminal exit 130, and removed no cache data.

The prepared React route launches the remaining 12 components sequentially, each via its own native generation on the same held cut and pin. The completion contract requires validated model, browser and byte evidence under custody for each component. An isolated stage log cannot be treated as a durable resume marker. The development-speed review records an aggregate lane design that would preserve these constraints.


## 09:06 UTC, Dec 5 follow-up

The new WGPU owner had completed 12 Cargo synchronization commands. Its live emitter check found nine changed consumed files, first `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs`. It started emitter attempt `95fdc9b4-2b40-44b5-aa85-b255583724a5` and had reached the authentic emitter manifest's offline locked Cargo update. No assumption of stale receipt reuse was made. The React Flow driver had reached 918 raw Cargo artifact events in the previous sample and was compiling a later graph mutation crate. There is still no final React component link or new WGPU component generation.

The fourth managed host collection completed without reclaiming host bytes. Current source routes both requested cache areas to the Cargo owner's collector, so a generic managed-area exclusion is not the reason. The active compiler lane and runs can retain candidates. The host volume sampled 21.48 GiB free. The checkout snapshot owner's scoped `prune` can select unheld generations below its separate 20 GiB floor under per-generation locks; it is destructive, has no dry-run, and requires normal admission. No pruning was launched. The checked React cut remains protected by its live holder.

By 09:07 UTC, live WGPU emitter Cargo PID 5066 was building `semio-plugin-describe` under the exact authored manifest in the same `q7134ea` target directory as the previous live emitter. The wrapper was already invoking a real build script. This confirms warm directory selection, not the number of reusable units or a fresh linked emitter. React Flow reached 938 raw artifact records, and the same two dev owners and React watcher remained live after a bounded poll.


## 09:09 UTC, Dec 5 follow-up

A dependency-identity join of React Flow's actual Cargo events against its 1,080-unit graph matched 965 compiler or build-script units. It left 115 conservatively unconfirmed units, including eight build-script identities that could not be separated by package alone. The deepest remaining dependency chain contained 22 units, through Infinite DAG, the Flow host, the Flow artifact editor, and the Hub Flow component. This is topological depth, with no measured link-time estimate. The exact final component artifact was still absent.

The WGPU emitter on q7134ea reached 232 wrapper-invoked artifact notices. These raw notices include possible unit-cache restores and do not establish compile or reuse totals. There is no emitter link or completed prerequisite event yet. The host volume sampled 21.15 GiB. The fifth soft automatic collector reached the Rust owner's reclaim phase under normal admission. No cache directory was manually retired.

A time-scoped sample of the WGPU emitter wrapper ledger recorded 203 cache hits and 29 misses, with corresponding publications for all 29 misses. Broker replay records duplicate the hit events and are not another set of restores. I independently checked 2,111 repository-file hashes from the previous authenticated emitter receipt and index. Exactly nine files differ, with no missing or unstable files in the sample. Eight match the React held cut. The ninth is the job construction module, changed at 08:31:55 UTC after that cut. The exact matches are in `wgpu-emitter-live-source-drift.md`. This still requires the fresh emitter's complete link and source recheck.


## 09:12 UTC, Dec 5 follow-up

The same WGPU emitter Cargo owner has 311 local unit-cache hits and 86 completed misses in the latest lane ledger sample, compared with 203 hits and 29 misses at the earlier sample. Replay rows echo the hits and are excluded. There is still no linked executable or completed emitter prerequisite. The React Flow compiler advanced through later application libraries, including the stdio table dependency. Sessions 4212, 72569, and independent watcher 4279 remain live after a bounded poll.

The native checkout snapshot owner prunes on capture, before or after taking the cut. It does not regularly prune on a running prepared owner. The active React cut still has a live process holder and the other two copied cuts currently have no holders. Source pin digests outside lease-held consumers would need explicit preservation before invoking pruning. The host volume is above the snapshot owner’s 20 GiB pressure threshold. No snapshot retirement was authorized by that threshold at this observation.

By 09:14 UTC the WGPU emitter had 491 wrapper-visible artifact events, and the same React Cargo process was compiling the Flow host core from the pinned cut. The host volume recovered from 21.03 GiB to 23.01 GiB free in the observed interval. The automatic collector counter did not report a successful reclaim, so the source of that gain is unverified. No scoped prune or deletion ran.

The active React Cargo stream reached 1,004 wrapper-invoked records. I inspected the expected lane output and the exact cut-qualified completion paths. The 345,065,479-byte Wasm already present in the lane was last written at 05:17:53 UTC by earlier work. No current root link event, model head, browser byte receipt or completion receipt exists yet. The future current Flow completion must contain the held digest and emitter pin, and its browser receipt hash must match the retained file before this stage can count. WGPU reached 526 raw artifact notices in the same interval and was still active after another bounded poll.


## 09:18 UTC, Dec 5 follow-up

The new WGPU live emitter produced its raw executable at 09:16:41 UTC. The exact active Cargo artifact was 15,239,896 bytes, SHA-256 `80458f0e2a7fedac772b8c28907b2ca6d195f5da8e62faa6396e1e4e2a1eed6c`, under lane q7134ea and its current target slot `3fca47eef9ab53371c344765d10bc364`. It matches the previous binary bytes. The subsequent Cargo planning capture nevertheless rejected an outdated locked workspace and the same owner entered its existing snapshot retry. The raw binary did not acquire a valid fresh pin. The second compile attempt cleared initial source admission with 524 scanned inputs and a 611-unit artifact plan.

I independently compared the current root manifest and lock with the held React cut. The only root workspace manifest change is four added members, and the lock contains the corresponding four package entries. The live manifest and lock have the same 09:15:34 UTC modification time and their own distinct hashes. The tool configuration hash still matches the held cut. The retry addresses the real workspace edit without loosening the locked build.

React continues through Flow host and artifact editor dependencies. The logged frozen state is admission control for new units and does not stop the current compiler. Its post-link raw stage requires its reserve plus twice the current Wasm size and will only publish completion after source provenance and model/browser receipts validate. Both existing dev owners and the React watcher polled live.

The inner retry reported 596 Cargo-fresh artifacts, but its parent Original still held the earlier workspace size. It refused that source evidence and the normal outer snapshot owner restarted once, creating live dev child 29311 and implementation child 31369 underneath the same mounted watcher. The root manifest and lock retain the same 09:15:34 UTC modification times and hashes, so two retry messages do not establish two separate writes. The new child has reached generated inputs and component preparation. I renewed the held p2cc2aa grouped compiler lane through 09:49:43 UTC to preserve its available warm work during the restart.

The later live WGPU child detected a preparation implementation edit in the owned-execution capture module and restarted again under the same watcher (2 of 6). This is separate from the prior workspace membership edit. I verified that the ordinary live emitter publication directory now contains the executable, compiler receipt and index for the new root manifest. Their derived key is `8299b1402d5fbe16dc04d7e9334901f228c762627e360374994ec6be91809db7`. The current manifest hash matches the index, but the immutable `ep/darwin` pin directory for this key was absent and the prerequisite had no completed event.

The mounted WGPU runner now accepts the exact existing React source digest when explicitly supplied. It forwards the digest to the normal prepared WGPU command and requires the same digest in the authenticated renderer readiness record. The original live and fresh-capture routes still pass the focused tests. I independently ran 13 tests and 56 assertions across the mounted policy and source identity, including schema and SQLite checks. The option is available if the live source or implementation keeps changing. Neither dev owner was stopped for this change.


## 09:24 UTC, Dec 5 follow-up

The same mounted WGPU owner remains active after the second outer restart. Its active implementation child started at 09:20:21 UTC and its latest owned synchronization was for Flow List. The live workspace manifest used in the retry was last changed at 09:15:34 UTC. The changed preparation implementation's displayed modification second is immediately before child start. No new retry message, emitter acceptance event, native generation, or lane acquisition is present yet. React Flow reached 1,030 wrapper-invoked records with no root artifact or completed cut receipt. Both app owners and the independent React watcher polled live. Latest storage was approximately 22.09 GiB host and 10.92 GiB inside the React compiler lane.


The current WGPU child progressed through four additional Cargo synchronization completions after restart, and was preparing the Flow dictionary package. The build remains in component preparation. The older React cut is a conditional fallback. Its renderer manifest and Cargo config match live bytes, but a WGPU held preparation using the new workspace lock would correctly reject the old cut. Bare prepared mode can instead capture a new consistent cut. I retained the progressing live owner while both managed processes polled live.


## 09:27 UTC, Dec 5 follow-up

The existing WGPU owner progressed from Flow Primitive through Flow Draw to Flow Logic synchronization, with no new retry or terminal error. The new child still has to accept and pin the emitter. React Flow reached 1,034 wrapper-invoked records with no current root link. The catalog-configured localhost ports, React 6018 and WGPU 6118, both refused connection at the sampled moment. App owners and the independent React watcher remained live in the bounded observation.

The preparation speed audit found that live synchronizes are scoped to each exact package set and its durable witness cannot skip recipe-bearing selections. It did not find an existing safe transfer of this live owner’s in-flight graph to a prepared launch. The development-speed review records a route for deduplicating provably identical generation work without dropping selection-specific checks.


## 09:29 UTC, Dec 5 follow-up

The progressing WGPU restart completed Playbook Procedural preparation and started descriptor prerequisite `2b4dcb86-54a0-408b-a112-511cab1fdfb1`. Its terminal result was `fresh`. The same owner then captured the immutable emitter tuple `8299b1402d5fbe16dc04d7e9334901f228c762627e360374994ec6be91809db7` and logged shared custody. The binary, receipt and index all exist under that key and independently reproduce it. The receipt's executable is indexed as retained. All nine previously changed input hashes in the receipt and index independently match live files. This is the first accepted emitter in the fresh live WGPU owner, enabling component work. React Flow reached 1,036 wrapper-visible records and still has no root link. Both owners were live when sampled.

By 09:30 UTC, the same accepted WGPU emitter owner had opened warm component generation `warWpLI` with 11 passes, 13 component builds and no independent jobs. Its logged Cargo build and target directories use the retained lane `p2cc2aa`. This is the new live generation. It has not yet produced a first Cargo result, and the retired generation's BIM output remains only prior-build evidence.


## 09:33 UTC, Dec 5 follow-up

The new WGPU owner published all 11 Cargo graph files in `warWpLI/l`. I verified that each graph file is byte-identical to the corresponding graph of the retired generation, preserving topology. The first 1,448-unit lean graph selects Flow, Playbook and Procedural. Source admission for its large 1,331-unit scope completed with 10,953 files and 168,729,341 bytes. The two sources implicated before have their newer live hashes. File identities and graph topology do not yet establish what this first Cargo pass consumes.

The retained `p2cc2aa` lane is under the new owner's build custody. The native driver requested 3,360 MiB of compiler growth before first Cargo; initial usable spare was 481 MiB, and the request has remained live. The competing compiler cache reclaim did not block the build because the image had about 22.5 GiB free. React Flow was still active and matched 1,049 of 1,080 Cargo units in a previous exact graph join, with no current root artifact. A prior same-profile Flow final observed 3,522 MiB peak and took 122 seconds. Its historical Wasm size would imply about 658 MiB above the stage reserve when copying twice. Those are historical measurements; current final admission and link evidence remain pending.

The active WGPU growth request remains 3,360 MiB. Its exact queued arrival was 09:32:03.607 UTC, 180 ms after the parent command’s 3,584 MiB rebooking. At 09:35:54 UTC the same parent reservation was still 3,584 MiB with about 2,368 MiB observed, while React held 5,632 MiB and the host reported 166 MiB spare to the managed budget. The timeline raises a question about when the growth estimator read parent allowance. The observed facts do not prove a stale calculation, so I left both active grants untouched while investigating the owner and existing fixture.


## 09:39 UTC, Dec 5 follow-up

The same React Flow compiler finished the Hub Flow editor app and entered the Hub Flow viewer app. Its current root Wasm and cut-qualified receipts were still absent. The WGPU memory waiter persists unchanged. Managed headroom briefly sampled 814 MiB, still below the requested 3,360 MiB.

I confirmed a framework defect independent of the current process sample. The parent component scheduler computes an incremental amount from its original allowance, and the production growth port can increase that same parent’s authenticated booking as it prepares to acquire more. The old increment nevertheless remains fixed when the new supplementary request is queued. A focused regression and repair are in progress. The current WGPU wait may be related, but timing alone cannot establish what allowance its already-running code read. Neither running app has been restarted.


## 09:43 UTC, Dec 5 follow-up

React Flow's current Cargo run emitted its final Wasm artifact at 09:42:21 UTC and then signaled successful Cargo completion. The reported manifest is from held cut `6d3e4435d560b50685def1aabb91cd2f5f2210e57b379785410dd373dca42927`. The current lane file is 345,218,944 bytes, valid WebAssembly component header, SHA-256 `ee9615b609b9bfd0c56789256f690844e7ebf006c42a0d726c5839cad934772f`. The independent check did not yet find the cut-qualified model, browser byte receipt or completion receipt. The React owner must finish publishing those before advancing.

The component parent-growth regression now proves the old request could include memory the parent had just acquired. The repaired growth port recalculates after authenticated rebooking, returns only the amount it really reserves and refuses underfunded answers. Both actual capacity and component broker fixtures passed in independent focused suites. The existing WGPU request predates this code and remains queued. No active owner was restarted or reconfigured.


## 09:45 UTC, Dec 5 follow-up

The same React Flow owner staged a 345,218,944-byte copy of the current raw Wasm with the same SHA-256 `ee9615b609b9bfd0c56789256f690844e7ebf006c42a0d726c5839cad934772f`. Its stage identity is the Flow manifest. The stage also emitted 232,305-byte interface JSON (SHA-256 `b475ce638a37301f37b90dc53c18b568a07b578297cd9e47fb4297f68588c184`) and a 71,570-byte canonical descriptor (SHA-256 `83ac13465a27a5d68943e0d2cad0a92ac38ce10df021e7a0db8778a783d1dd50`). The staged descriptor outputs are separate from compiler provenance and cut-qualified browser publication. Those remain pending.

The WGPU 3,360 MiB growth request is still queued under the original WGPU owner. It was made at 09:32:03.607 UTC and the policy bounds the wait at 900 seconds, measured before its parent rebook. The approximate deadline is 09:47 UTC. The existing scheduler can fall back to one pass under the current allowance if growth is refused; final compilation still has its own strict custody checks. I retained the live owner and its completed source admission while waiting for the actual result.


## 09:48 UTC, Dec 5 follow-up

The existing WGPU growth request reached its authored wait bound and disappeared from the capacity ledger. The owner logged that the first pass would run alone, and actual Cargo PID 90147 started the locked Hub lean pass using retained lane `p2cc2aa` and selecting Flow, Playbook and Procedural. The current `warWpLI` pass log already contains {'cargo-fresh': 110, 'wrapper invoked': 1}; Cargo freshness is separate from unit-cache reuse. The existing React and WGPU owner processes were left running. No grant was edited to obtain this result.

React Flow's native browser transpiler ran against the current staged component and produced a transpiled work directory. Its compiler provenance seal, retained model, byte receipt and prepared completion still require verification. Host free storage sampled 20.93 GiB, with about 10.24 GiB inside the active React Cargo lane and 11.6 GiB inside the component stage image.


## 09:50 UTC, Dec 5 follow-up

React Flow's retained pass receipt is `cargo-unit-provenance-release-c3347990bec42fb68f3749049be3435a.json`, SHA-256 `1fab2ac68847ebc836aa0e381166c7af13bc410c53b9326d42994adef1de8a11`. It reports success, one component root, 1,063 observed artifacts and 17 build scripts. The exact manifest and working directory are inside the held source cut. Its root unit records the current staged Wasm hash and the held source input checksum. The current owner emitted `compiler provenance sealed`. Its local prototype descriptor-difference warning is informational; the owner retains the freshly emitted descriptor for this prepared build. Model and browser completion remain pending.

The new WGPU lean pass emitted both a retained Rust artifact and dep-info for the Wasm budget crate. I independently made the repo's BLAKE3 implementation hash the current file and matched its rustc dep-info value `8dd111e16154136c90d006a4caa228000ecf9dafbccd55afe38c24b3b1fdae79` and 73,844-byte length. This verifies the budget file for that one current Wasm unit. It does not cover the host variant or the later typed-operations consumer. At the sampled 284 Cargo-fresh and 24 wrapper-invoked records, no error-level diagnostic was present. Host storage sampled 20.57 GiB free, with the hard 13.5 GiB floor still clear.


## 09:52 UTC, Dec 5 follow-up

The prepared React Flow owner published model head `ffbb0f736bfe59c8f1d36bb8`, scoped to the current held cut. The model's actual `📦️component.wasm` rehashed to the same SHA-256 as the current raw and staged Wasm. Its physical descriptor matches the model receipt, and the source ledger and model receipt agree on the source-tree digest with 22,511 source rows. The model is for Flow, profile prototype and target wasm32-wasip2. The cut-qualified browser module and its completion receipt still require their own verification.

The later sample verified both existing build owners and the React watcher live. WGPU reached 333 Cargo-fresh and 75 wrapper-invoked records with no observed error diagnostic. React's browser output and completion receipt were still absent. The host volume sampled 20.30 GiB free. The checkout snapshot owner retains the current React cut through PID 91510. Two older cut holder directories were empty and no new capture was observed. I left them in place while storage remained above the snapshot owner’s 20 GiB pressure threshold.


## 09:56 UTC, Dec 5 follow-up

Both host and Wasm variants of WGPU's budget crate now have rustc dep-info carrying the same BLAKE3 checksum and 73,844-byte live source. This resolves the prior two-version discrepancy for those actual emitted variants. WGPU still has to build the typed-operations consumer and seal the remaining pass. The current lean process reached 342 Cargo-fresh and 91 wrapper-invoked records with no observed error diagnostic.

React Flow's current browser work directory contains transpiled JS, types and three core Wasm files, plus its probe input from the emitted descriptor. The current owner has now logged the local probe stage. No cut-qualified browser or completion receipt was present in the last sample. The host volume sampled 20.15 GiB. The active React cut still has a live holder. Historical references to 5a4 are preserved as a retained-cut contingency, although exact admission was never established. The older 8c9 cut has no live holder or observed process reference. No scoped prune was launched while the own 20 GiB pressure threshold remains clear.


## 09:58 UTC, Dec 5 follow-up

The local React Flow browser probe wrote its semantic output. The browser module publisher still needs to finish its cache settlement, support custody checks and final byte receipt. Neither current browser completion nor the next native singleton was observed. WGPU progressed to 352 Cargo-fresh notices and 118 wrapper-invoked records with no observed error diagnostic.

The host dropped below the checkout snapshot owner's 20 GiB pressure threshold, to 19.89 GiB. I rechecked the current React holder and limited the managed prune to the checkout snapshot store. The request keeps both the active 6d3e4435d560 cut and the retained 5a4ef69cbf21 candidate. The remaining older cut 8c9160ffadd1 had no current holder or observed process reference. The normal repo tool is queued for memory in session 22309. No snapshot retirement or disk recovery is claimed. Both dev owners and the independent watcher remain live.

The managed prune was admitted at 1,137 MiB, exited successfully, and reported only the old unheld cut `8c9160ffadd1` removed. I independently checked both requested retained cuts still exist and that the active React holder marker is present. The host volume then sampled 21.02 GiB free. React Flow's cut-qualified browser module directory now exists; its byte receipt and prepared completion are still pending.


## 10:02 UTC, Dec 5 follow-up

The current React Flow browser byte receipt appeared under the held cut. I rehashed all 41 listed files against the physical published module and matched their byte counts. The browser receipt SHA-256 is `7f641fe7c16307d6d297787855c5384a6f218b45923ba928225bda60ecd20637`. Its cut digest, source-tree digest and sealed provenance root match the retained Flow model, and the published component receipt is byte-identical to the model's component receipt. The separate prepared completion record still needs to bind the model, browser receipt and emitter pin before the owner can advance to the next singleton.


The React native progress tally reported 225 additional reuse hits after its Cargo pass had finished. Source inspection confirms the display reads all new reuse events from shared cache lane `g` without identifying the collecting driver. These totals do not establish which run restored a unit. The current completion evidence continues to use the exact Cargo artifact and provenance rows. No changes were made to the compiler cache or its keys to alter telemetry while both builds were live.


## 10:06 UTC, Dec 5 follow-up

The current React Flow singleton completed. Its published prepared completion record binds held cut `6d3e4435d560b50685def1aabb91cd2f5f2210e57b379785410dd373dca42927`, retained model generation `ffbb0f736bfe59c8f1d36bb8`, browser byte receipt SHA-256 `7f641fe7c16307d6d297787855c5384a6f218b45923ba928225bda60ecd20637`, and exact emitter tuple `7a030beef248fec7197f7d157a87699c55f071df36ea2df8b28bab4dd121630e`. I independently verified those bindings against the physical artifacts. The completion record itself hashes to `e19fcbd75781bd1aae3a8b307439f28597393063f60ce21c31bec03618d344f5`. This is one completed component of the React boot closure. No app listener or completed browser journey is yet established.

The active WGPU lean pass emitted the same typed-operations source package that failed in the retired generation, as a current non-fresh Cargo artifact with SHA-256 `5262eee4a6315b06de532b4678ce680c955dcecc29c9bccbcf7e6408a058e5e7` and 12,006 bytes. The exact current host and Wasm StepContext provider dep-info checksums match live source, and both current provider metadata files contain the adaptive receiving method. The Cargo log showed no error at this witness. The three Hub roots and the complete WGPU provenance seal are still pending.


## 10:07 UTC, Dec 5 follow-up

The current React Flow driver finished with zero failures. Its report records 11 stage runs and 7,253 seconds end to end. The prepared parent moved into workspace selection and is waiting to rebook its 5,632 MiB reservation after the first component retired, with host memory pressure raised. The next component's actual Cargo graph and output are not yet observed. React's cut-qualified Flow completion receipt remains valid.

WGPU's active lean pass reached 426 Cargo-fresh and 265 wrapper-invoked records with no observed error diagnostic; the previously failing typed-operations artifact was already emitted. Host free storage recovered to 23.18 GiB, and the original React compiler lane sampled 12.86 GiB free. No new snapshot prune or process restart was undertaken.

The same React parent regained its 5,632 MiB reservation and advanced under the existing held cut and emitter. It opened the second native generation `wzMj5rg` for one pass and one component build. Lane mounting had begun, but its exact Cargo graph and compiler outputs remained pending. The 10:08 fleet snapshot still had 15 ready, one working and zero idle workers, so I continued the existing local fallback.


## 10:11 UTC, Dec 5 follow-up

The new React singleton `wzMj5rg` is using the retained `p69b0af` build and target lane. It has completed the one-unit build-scheduler source admission under the same held cut. The component's own graph and real Cargo command are still pending. This run's observed lane reuse is stronger than an assumption based on the package-set affinity. The active Flow module and its completion receipt stay on the selected source cut.

WGPU's current pass still has Cargo PID 90147. The active exact Rust unit after the last Cargo artifact is `semio_plugin_actor_input_wire`, running at approximately one core. The first-pass roots have not linked yet. Host free storage has recovered above 25 GiB in a sample. That was a host observation, not an attribution to a new manual cleanup.

The exact second React root is `semio-hub-playbook-component`. The current `wzMj5rg` graph has 1,059 units and one Playbook component root. The owner completed its 942-unit source-admission scope, recording 7,187 files, then started Cargo PID 33884 from the exact Hub manifest inside the same held cut. The process uses the previously selected p69b0af target lane. Current reuse and link results have not yet been claimed.

The full recursive graph comparison confirmed 875 common unit identities between Flow and Playbook on the held cut. The comparison covered package, target, profile, platform, mode, features and dependency-edge identity. There are 184 Playbook identities with no match in the 1,080-unit Flow graph. The shared target directory makes the matching units candidates for reuse. Early new Playbook artifact notices are wrapper-invoked; they alone do not prove compilation or cache restoration. Both app owners and the independent React watcher remained live in a bounded follow-up.


## 10:15 UTC, Dec 5 follow-up

Playbook has demonstrated an actual local compiler cache restore. The sampled process ancestry placed wrapper PID 39379 under the current prepared React owner, and that PID recorded a local hit for `semio_framework_value_persistent`. Its Cargo artifact stream still labels wrapper work `fresh:false`. This establishes one current restore without relying on the shared progress tally.

The active lean WGPU process continues compiling the binary I/O registry dependency. No current Cargo error or root artifact has appeared. Its earlier failed typed-operations crate is already present in this generation. Both dev owners and the independent React watcher remained live in a bounded observation. There was only 54 MiB of managed headroom in one capacity sample, so I did not add a competing build.


## 10:17 UTC, Dec 5 follow-up

Both native compilers are still taking work under their existing owners. React Playbook reached 229 wrapper-invoked records. The independently attributed Playbook restore of the persistent-value crate used the same compiler-cache key that Flow had previously published. The event lineage links the two operations, though it does not prove that the original physical CAS generation survived unchanged. WGPU reached 458 Cargo-fresh and 318 wrapper-invoked records, with no error diagnostic sampled.

I reverified the current host and Wasm dep-info for both of WGPU's previous conflicting sources. StepContext matches the live source's 81,446 bytes and BLAKE3 `e213056580dbc0e17b259f84f236940e9647c8680f134cc041ac876648edc2ca`. The two budget variants match 73,844 live bytes and BLAKE3 `8dd111e16154136c90d006a4caa228000ecf9dafbccd55afe38c24b3b1fdae79`. These four artifacts support the current source observations without establishing the first pass’s full provenance.


## 10:19 UTC, Dec 5 follow-up

In the current React Playbook graph, 368 of 1,059 units had unambiguous Cargo artifact matches at sampling. Nine notices were ambiguous and seventeen build-script runs do not necessarily emit artifact notices. The longest remaining graph path is 102 nodes before the Playbook root. That is dependency depth, not elapsed-time prediction. All 377 sampled Cargo artifact notices were wrapper-invoked; the already attributed cache restoration remains separate proof of reuse by this owner.

The active WGPU lean pass worked through a 3D B-rep intersection dependency and still had all three Hub roots pending with no observed error diagnostic. Procedural had the largest unmatched dependency branch in the graph comparison. Both dev owners and the independent watcher were live. No new grants or processes were introduced.

## 10:23 UTC, Dec 5 follow-up

React Flow is complete with a sealed compiler receipt and verified browser package and component completion. React Playbook had emitted 495 compiler-artifact records through the wrapper by 10:22:58 UTC, with no component link or Cargo error. Eleven React boot components are still queued behind Playbook. WGPU's first shared Flow, Playbook and Procedural pass recorded 513 Cargo-fresh artifacts and 373 wrapper-invoked records at 10:23:10 UTC. No root artifact or Cargo error had appeared. Both admitted local builds continue. The catalog-declared TCP ports 6018 and 6118 both refused connections.

The React authored-example gate now requires a positive renderer vertex count at the active geometry revision for every authored example in the matching edit or view surface. Eight focused tests passed, including a language-neutral fixture checked against SQLite and rejection of missing or stale draw records. Live browser verification is pending. The WGPU audit found that aggregate draw counts and mesh census records carry no shared revision or drawn mesh identity. The ticket records this evidence gap and is investigating a reversible pixel witness using an existing control.

The host reported ten logical CPUs, 16 GiB of installed RAM, 6,641 MiB available under normal memory pressure and load 8.77. Two native owners hold independent one-job grants of 5,632 and 3,584 MiB. The workspace had 23.8 GiB available against a 13.5 GiB hard floor. Work ran concurrently on React acceptance and a WGPU evidence audit while the two builds progressed. The finite grants and final-link memory forecast still govern safe Cargo concurrency.

There is no reliable completion time. The next checkable milestones are the Playbook link and completion receipt on React and the three initial root links on WGPU, followed by remaining component publication, real dev listeners and both browser journeys. The existing development-speed review ranks authenticated recipe deduplication, reuse of a shared compiler lane, runtime closure reduction, truthful concurrent progress attribution, and reuse of artifact verification results.

## Acceptance follow-up

The broader React verification set passed 18 tests across the exact-owner lease, fixture draw, transfer evidence, watcher evidence, example geometry and round-trip check. The WGPU authored-example watcher already captures one screenshot per journey row and a separate before, hovered and restored Box Shell pixel sequence. The Mushroom transfer run records the exported STL and its source, import and reload states. Capturing the preview at those three transfer states will allow manual visual verification without requiring a product rebuild.

A later independent capacity audit found only 104 MiB of managed headroom, one queued 2,048 MiB request, and the 3,584 MiB WGPU owner temporarily observing 4,098 MiB. The fleet snapshot showed zero idle workers, and its status marked several sections as partial. No additional compiler job fits the currently verified capacity. Both build owners were retained.

## 10:29 UTC, Dec 5 browser acceptance checks

The WGPU authored-example gate now combines current fixture publication with a positive draw on the addressed edit or viewer surface. The fixture with edge geometry alone can use a line draw. The solid transfer requires a fresh surface mesh draw after the imported graph observation and records the current imported geometry, without claiming that the aggregate census identifies which mesh was rendered. The same run attempts three clipped screenshots for manual review and records any capture failure.

The final focused combined React and WGPU suite passed 34 tests across 10 files. Both declared dev ports still refused connections, and both build owners remained active. Browser and screenshot verification remain pending startup.

At 10:29:49 UTC, React Playbook had emitted 652 wrapper-invoked records. WGPU had emitted 519 Cargo-fresh and 428 wrapper-invoked records. Neither active pass had emitted a root component artifact or a Cargo error.

## 10:31 UTC, Dec 5 disk headroom

An independent read-only audit measured host free space first at 22.423 GiB and then at 22.113 GiB, still 8.613 GiB above the host floor. The fleet CAS reports a separate reserve and had just collected unleased objects. React Playbook is using the retained p69b0af compiler image and WGPU the active p2cc2aa lane in the parent Rust image. No additional unheld reclaim candidate was established, so both active images and source cuts were preserved.

## 10:34 UTC, Dec 5 screenshot custody

The canonical WGPU probes record the exact captured PNG byte lengths and SHA-256 digests. The ticket visual inventory checks the 18 authored and three Mushroom captures against their local receipts, run identity, time window, current listener evidence and image readability. It flags uniform and transparent images for review. These are local unsigned records, and visual inspection still establishes which geometry appears. The focused combined WGPU suite passed 22 tests. No current live capture exists yet.

- wzMj5rg: {'wrapper invoked': 688}, latest semio_plugin_actor_input_decoder, root/build-finished observations [], errors [].
- warWpLI: {'Cargo fresh': 533, 'wrapper invoked': 452}, latest semio_s_artifact_stdio_dwg_sqlite_drawing_2, root/build-finished observations [], errors [].

## 10:35 UTC, Dec 5 disk placement audit

The live cache reclaimer reported every remaining compiler unit held by an active build, with no eligible target directory. The host still had about 21.8 GiB free in the later sample. The configured fleet store has roughly 131 GiB free and is a distinct NFS filesystem. The supported machine-state override relocates the entire cache and control namespace, so applying it during the live builds would divide cache and lease ownership. No active storage path was changed.

## 10:39 UTC, Dec 5 native owner check

Repeated live polls preserved React build session 4212, its watcher 4279, and WGPU build session 72569. React Playbook recorded 753 wrapper-invoked artifacts and WGPU 539 Cargo-fresh plus 495 wrapper-invoked artifacts. Both Cargo owners had active rustc descendants. Neither root component nor Cargo error had appeared. Both catalog ports refused connections at 10:38 UTC. The most recent host sample had 21.1 GiB free, above the 13.5 GiB hard floor.

## 10:47 UTC, Dec 5 native build and snapshot floor

Six live polls saw both Cargo owners and continuing artifact records. React Playbook emitted 865 wrapper-invoked records. WGPU emitted 544 Cargo-fresh and 568 wrapper-invoked records. Neither pass emitted a root component artifact or Cargo error. Both dev ports continued to refuse connections.

Host free space reached 19.918 GiB, just below the managed snapshot preparation threshold of 20 GiB and 6.418 GiB above the live hard floor. An independent snapshot audit found only the two protected cuts, including the React source with its live holder, so there was no unheld snapshot to remove.

## 10:52 UTC, Dec 5 native poll

Five further samples kept both Cargo owners and the independent React watcher live. React Playbook emitted 928 wrapper-invoked records. WGPU emitted 552 Cargo-fresh and 636 wrapper-invoked records. Both active passes lacked a root artifact or Cargo error. The latest host sample was 19.267 GiB free, 5.767 GiB above the hard floor. The two declared dev ports continued refusing connections.

## 10:58 UTC, Dec 5 native poll

Both Cargo owners were active across the six polls. React Playbook emitted 972 wrapper-invoked records. WGPU emitted 552 Cargo-fresh and 671 wrapper-invoked records. At the final sample both had active rustc descendants, and neither pass had emitted a root component artifact or Cargo error. The two dev ports continued refusing connections. Host free space was 18.602 GiB, 5.102 GiB above the active-build hard floor.

## 11:05 UTC, Dec 5 native poll

Eight more live polls confirmed both Cargo owners progressing without a root artifact or Cargo error. React Playbook emitted 1,011 wrapper-invoked records. WGPU emitted 552 Cargo-fresh and 682 wrapper-invoked records. Both ports still refused connections, and the final two owners had busy Rust compiler descendants.

Host space was 17.549 GiB free, 4.049 GiB above the active-build hard floor. The earlier unheld cut records 1.836 GiB logical bytes and differs from the active React cut. APFS copy-on-write prevents inferring a physical recovery amount from that ledger. Its usefulness as a different fallback and lack of an impending hard-floor violation favored retaining it at this sample. No storage paths or build processes were changed.

## 11:08 UTC, Dec 5 retired source cut reclaimed

As host free space fell to 16.814 GiB, the standard lease-aware snapshot prune ran under an admitted 1,945 MiB command grant with `--keep=6d3e4435d560`. It returned exit 0 and exactly one removed ID, `5a4ef69cbf21`. The retired path was absent afterward. An independent check confirmed the exact digest from the retained React source receipt, holder marker for PID 91510, and both original Cargo owners 33884 and 90147 with their expected parents. The next host sample showed 18.649 GiB free, 5.149 GiB above the active-build hard floor. The retired cut had no holder markers and had only been retained as a possible alternate.

## 11:12 UTC, Dec 5 native poll

Both original Cargo owners were still progressing with active Rust compilers after the snapshot removal. React Playbook emitted 1,020 wrapper-invoked records. WGPU emitted 553 Cargo-fresh and 740 wrapper-invoked records, including the procedural 3D import I/O library. Neither pass emitted a root component artifact or Cargo error, and both dev ports still refused connections. The latest host sample was 20.783 GiB free, above both the 20 GiB snapshot-preparation threshold and the 13.5 GiB hard floor. The observed headroom reflects the whole host and cannot be attributed entirely to the snapshot removal.

## 11:23 UTC, Dec 5 React Playbook root library

The React Playbook pass reached the actual `semio_hub_playbook` rustc child PID 49610 under Cargo owner 33884. It was still working after 3m39s in the last sample, before its library artifact or final component link. The current pass had emitted 1,040 wrapper-invoked records. WGPU continued compiling through its dependency pass, with 560 Cargo-fresh and 823 wrapper-invoked records. Neither pass had emitted a root component artifact or Cargo error. Host free space was 18.688 GiB. Both ports still refused connections in the 11:19 check.

## 11:27 UTC, Dec 5 React Playbook component link

Cargo's `wzMj5rg` pass emitted the actual `semio_hub_playbook_component` cdylib and `build-finished success=true` after linking against its held-cut library. Before completion the process tree showed `wasm-component-ld` and `rust-lld` writing the exact Playbook component. The physical linked Wasm file is 286,430,931 bytes, has the WebAssembly component header, and independently hashes to `3859751a3c9e3c458a3fed413b127fb2cf6202dfdcad98deceb25ed9f333358a`. Its final modification time is 11:26:54 UTC. The Cargo artifact names the held React source. The build owner moved on to artifact capture, with component-model and browser publication receipts still pending. WGPU continued compiling its first batch, and neither dev listener was open.

## 11:33 UTC, Dec 5 Playbook compiler provenance sealed

The Playbook staged Wasm in run `wzMj5rg/w/07311afef86dab87e141288d` exactly matches the independently hashed raw 286,430,931-byte component. The native driver sealed `cargo-unit-provenance-release-c7b08572e9886539f886a6375e87786f.json`, with SHA-256 `b41aaeac8ec864692a8dbbf31f9355b5b30609b66f5dbf38c6000dff8474af56`, exit status 0, 1,042 units, and 17 build scripts. Its owner manifest and working directory are on the held React cut. The native stage reported one of one components staged and all stage tasks complete. The retained model and browser publication receipts were still pending when sampled. WGPU was compiling the Flow editor after the 3D viewer app.

Host free space was approximately 15.36 GiB while the automatic host collector was active. A read-only audit found no significant safe retired output in ticket scratch. Its logs were too small to change the storage outlook, and the large raw Wasm file is retained evidence. No additional cleanup ran during this check.

## 11:36 UTC, Dec 5 host pressure and tool source admission

Host free space dipped to approximately 13.1 GiB and the capacity controller started its hard-pressure cache collection. It later sampled at 14.108 GiB, with both launch owners still live and WGPU artifacts advancing. No manual product-generation removal ran. The published Playbook model and browser receipts were not present at this sample.

A parallel cache status command repeatedly failed source admission on the missing relative Nx plugin surface module. The live arguments module imports the missing file, so recovery is being investigated as a concrete tooling issue. The controller's collection had only reached source admission at its previous status sample. A read-only recovery audit found no supported individually collectable product-generation scope and no meaningful retired ticket scratch candidate.

## 11:37 UTC, Dec 5 cache tool recovery

The hard-pressure collector was failing source admission on the same missing relative module as cache status. Its implementation had moved into the Nx plugin arguments subtree. The executor import and the relocated module's process-identity import now resolve at their actual paths. The actual executor load reproduced the error before the correction and succeeded afterward. Five focused tests passed with 21 assertions. The same canonical cache status session then succeeded, and the original emergency collector advanced through Rust reclaim into source-snapshot collection. Host space recovered to approximately 15.56 GiB while that collector remained active. Both original build owners and the independent React acceptance watcher were live. Playbook publication remained pending after its linked bytes and compiler provenance were verified, and WGPU continued compiling.

## 11:43 UTC, Dec 5 retained Playbook model and WGPU roots

React Playbook's retained model is `component-models/288f9654545228b790a5f0a7/4cf80a295f8299bad2b997c6` under the exact held browser cut. I verified the head references that generation, the model's 286,430,931-byte component rehashes to the linked Wasm digest, and its descriptor and emitter tuple match the recorded model receipt and pinned emitter. The semantic descriptor is `83b877c3e606856485c657bbc3e052bb76b40cdc3271f2bae0bb32ec3fc49125`. Playbook browser byte inventory and prepared completion were still absent at the final check. The module directory still contained the already-complete Flow package.

WGPU's same `warWpLI` first pass emitted its `semio_hub_playbook` Rust library artifact and then started the actual `semio_hub_procedural` compiler child. No WGPU component cdylib or Cargo error had appeared. All three live session handles persisted through polling. Host free space improved to 18.251 GiB after the cache tool recovery. The collector reported an online return of freed Rust image blocks while explicitly preserving the image's active compiler owners.

## 11:50 UTC, Dec 5 Playbook browser bytes and first WGPU link

React Playbook's browser byte receipt appeared under the held source cut with SHA-256 `09a32f5c70e55c8c729b85e5cae76a2c9ba061bb7dac2a7d8681e9f99a211326`. I independently verified all 41 physical outputs, their lengths and digests, and the exact component receipt and source/provenance association with retained model `4cf80a295f8299bad2b997c6`. The final prepared completion record was pending at 11:50 UTC.

WGPU's `warWpLI` first pass emitted all three directly required Rust libraries, then linked `semio_hub_flow_component`. The current WGPU lane's Wasm component is 345,092,209 bytes, file time 11:49:39 UTC, and SHA-256 `f0344140954f395057d6b41ed86b39a611fadafadd2d5e9a8854c5ea6756d666`; I verified its component header and stable file identity while reading. The multi-component Cargo pass continued for Playbook and Procedural and had no error. At 11:50 UTC free space was 16.742 GiB.

## 11:52 UTC, Dec 5 React Playbook publication complete

The Playbook prepared completion SHA-256 is `771491833ab6ea6394ce79b21a23bbd016da0e0a7c428e919b72e865a29b8126`. I independently verified that it points to the exact held source cut, pinned emitter, retained model `4cf80a295f8299bad2b997c6`, and previously rehashed 41-file browser receipt `09a32f5c70e55c8c729b85e5cae76a2c9ba061bb7dac2a7d8681e9f99a211326`. React now has two complete prepared browser components, Flow and Playbook. WGPU still has one exact linked component in its first batch, Flow, while the actual Procedural component rustc process was active at 11:52 UTC. The outer build and watcher handles all remained live. Host free space was 16.965 GiB.

## 11:56 UTC, Dec 5 second WGPU component link

WGPU's same `warWpLI` first pass emitted a non-fresh `semio_hub_procedural_component` cdylib after Flow. I verified the Wasm component header and stable-file SHA-256 `750fd0bcc74c5dd3936e4d8d67600c66ada3592e41cb1c786b782ad75cbdaba1` for the 233,621,875-byte artifact, mtime 11:55:18 UTC. The same Cargo owner moved to the Playbook component wrapper. No overall Cargo completion or error had appeared yet.

React's Playbook driver produced its zero-failure final report for 11 stage runs and 6,113 provenance files. The unchanged prepared owner subsequently entered native workspace selection for its next singleton. Both React browser completions and the keyed Playbook retained model still verified.

## 12:01 UTC, Dec 5 WGPU first batch linked and React Procedural started

WGPU's same `warWpLI` first Cargo pass returned exit 0 with all three roots linked. Its final Playbook Wasm is 286,420,967 bytes, SHA-256 `a0baba93b181ccf775e08110a03cc9cd8f73c696a6cbaa4b6b22b175fdf35ed0`, mtime 12:00:08 UTC, with an independently verified component header and stable file identity. The driver reports 1,431 total artifact records in 7,945 seconds. All three raw outputs are verified. The enclosing WGPU launch remained live, and its compiler release receipt, ten remaining boot components, and renderer were pending.

React moved from its two complete browser packages to the third native singleton, Procedural, in generation `w1NxCiL`. Cargo PID 17023 descends from the unchanged prepared owner 91510 and uses the exact held manifest, package `semio-hub-procedural-component`, target `wasm32-wasip2`, profile `prototype`, and 1,274-unit graph with one root. It had 209 wrapper-invoked records with no error. The latest host sample was 17.862 GiB.

## 12:10 UTC, Dec 5 first WGPU stage custody and growth wait

I independently rehashed the three WGPU staged Wasm files in `warWpLI/w` and matched all of them to the verified raw links and expected package owners. The driver reports three of thirteen staged components. Its local publication work advanced through describe and transpile stages for the first batch. No compiler release receipt was present in the last run-directory sample.

The same live WGPU owner had an additional 6,432 MiB capacity request queued for about 588 seconds. The host showed only about 1,551 MiB of managed headroom. The wait outlasted the 300-second threshold named by the capacity diagnostic, which is not yet a terminal admission verdict. The earlier smaller request progressed through the run-alone path under this same owner. I did not cancel or duplicate the current request while investigating the observed bound.

React Procedural advanced to 463 wrapper-invoked records with no Cargo error at 12:09 UTC. Both original build owners and the independent React watcher remained live. The latest host sample had 17.83 GiB free.

## 12:16 UTC, Dec 5 WGPU local fallback started BIM

The native growth schema declares 900 seconds, separate from the capacity diagnostic's 300-second threshold. The actual 6,432 MiB request returned to the run-alone path at about 12:15 UTC. The unchanged WGPU parent logged the exact `prototype-01` fallback and started Cargo PID 48363 for `semio-s-plugin-flow-bim-component`, on the native `wasm32-wasip2` prototype target. The `warWpLI/l/cargo-prototype-01.jsonl` stream was writing. No manual cancellation, grant override, or restart was needed. This is the fourth component's compilation and its artifact is pending in the current run.

React Procedural reached 596 wrapper-invoked records with no observed Cargo error. All original build and watcher handles were still live. The latest host sample was 18.282 GiB free.

## 12:22 UTC, Dec 5 live pass progress and future WGPU readiness budget

React Procedural emitted 693 wrapper-invoked records. WGPU BIM emitted 81 Cargo-fresh and 269 wrapper-invoked records. Neither current pass emitted its root artifact or a Cargo error. The same build owners and React watcher remained live. The fleet worker snapshot reported 15 ready, one working and zero idle. The latest host sample was 16.389 GiB free.

The remaining WGPU passes can each ask for a new bounded growth reservation if the current parent allowance cannot carry them. To preserve progress on a future slow-build retry, the ticket launcher now accepts an opt-in WGPU readiness period of up to 86,400 seconds. It starts the existing, independently bounded browser and receipt checks when the exact owned listener becomes available. The outer command must have sufficient lifetime. This option changes no in-flight process. The combined launch-policy and canonical-identity tests passed 14 tests.

## 12:30 UTC, Dec 5 warden restart and build progress

The host warden stopped updating at 12:23:06 UTC, PID 56758 disappeared, and its supervisor repeatedly reported a missing schema for the newly introduced system-daemon observer. The real capacity status command reproduced the same error. Read-only inspection found no authoritative relocated copy while the shared change was incomplete. A retained React source entry would derive the wrong workspace and watermark namespace, so it was unsuitable for recovery.

The authoritative schema then arrived in the shared tree and the original supervisor started PID 70310. I verified canonical capacity status worked, and a separate process audit verified the fresh enforce-mode state and matching warden lock. Both original build owners stayed live throughout. At 12:30 UTC React Procedural reached 827 wrapper-invoked records. WGPU BIM reached 123 Cargo-fresh and 451 wrapper-invoked records. Neither pass emitted its root artifact or a Cargo error. Host free space was 15.082 GiB.

## 12:44 UTC, Dec 5 snapshot progress tooling recovery

A shared snapshot progress change supplied its schema, two call sites and neutral tests before the implementation file appeared. The missing module blocked the repo CLI and subsequent emergency collector invocations. I used read-only native process and filesystem observations while the wrapper was unavailable. The missing source was then created exclusively from the existing schema, fixtures and typed contracts, with bounded closed records, increasing completion values, and no timer-only progress. The normal repo capacity status worked afterward. The existing managed tests passed 2 with 11 assertions, and I independently reproduced all five publisher and five observer rows with SQLite. The newly admitted automatic hard-pressure collector advanced beyond bootstrap to source-snapshot collection.

Both build owners persisted. React Procedural reached 957 wrapper-invoked records. WGPU BIM reached 193 Cargo-fresh and 640 wrapper-invoked records and emitted the BIM Rust library. The BIM component link remained pending. Neither current pass emitted a Cargo error. The latest host sample was 13.746 GiB free, above the 13.5 GiB hard floor while emergency collection remained active.

## 12:57 UTC, Dec 5 BIM link and repeated growth retry

WGPU's current `warWpLI/prototype-01` pass exited successfully after linking BIM. The current component file is 60,443,322 bytes with Wasm component header and SHA-256 `a62965816558e8312d8d2525894fbbcda7dc9b2039aac5d97f631d4cf8caaca0`, mtime 12:53:20 UTC. I independently rehashed the staged copy in `w/213dd839a0f7f1c82a0a7794` and matched it to the BIM source owner. Four native components have linked. The React Procedural pass reached 1,049 wrapper-invoked records with no observed Cargo error. The same launch and watcher handles stayed live. Host free space was 13.591 GiB while the automatic hard-pressure collector remained active.

The component scheduler now uses a fresh 30-second fair-queue probe after a confirmed timed-out request with the same authenticated parent allowance and supplemental amount. The real port decides after rebooking and recalculating the request. A changed parent or request keeps the original remaining budget, while cancellation, authentication failures and ordinary refusals cannot train the hint. The existing run-alone fallback, fleet selection and memory guards still apply. The actual host gate and SQLite-checked multi-pass fixture passed 22 tests with 115 assertions. This applies to newly loaded schedulers; it did not change the in-flight launches.

## 13:03 UTC, Dec 5 retired requester cache reclaimed

The canonical cache ledger and retirement audit found no meaningful safe managed-retirement candidate outside the active caches. I identified the older task-owned `.cache/g3d-native/prototype-requester` as a distinct November 29 build cache. Its closed roster contained seven old Cargo output and lock files totaling 228,873,894 logical bytes. Open-file and command-line checks found no owner. The scoped removal used the repo tool wrapper, refused symlinks or an unexpected roster, and retained the live held source and separate `wasm-dev` renderer assets. Within that command host free space moved from 14.333 to 14.546 GiB. Subsequent host pressure collection remained active.

WGPU's same driver reports four of thirteen components staged. The next pass is in another 6,432 MiB supplemental growth wait under the original scheduler. That repeated live request corroborates the retry fix's motivating case. React Procedural reached 1,104 wrapper-invoked records with no observed Cargo error. No build owner was restarted or cancelled.

## 13:12 UTC, Dec 5 List fallback and React watcher reattachment

The same WGPU owner again exhausted its original growth wait, then logged the `prototype-02` run-alone fallback and started current Cargo PID 45097 for `semio-s-plugin-flow-list-component`. The current List pass emitted 566 Cargo-fresh and 79 wrapper-invoked records with no root cdylib or Cargo error. React Procedural reached 1,214 wrapper-invoked records. Neither dev listener was ready. Host space was still near the hard floor.

The React acceptance-only process reached its six-hour deadline and exited with its expected readiness timeout. The original managed dev launch PID 69310, child 91510 and Procedural Cargo PID 17023 were independently confirmed live on the same held cut. I reattached the independent watcher as run `react-retry-33-prepared-reattach-1`, managed session 87123. Its startup log and process arguments confirm the original server owner PID 69310 and the same original run log and lower bound. No dev build was restarted or duplicated.

## 13:20 UTC, Dec 5 live build and recovery poll

Eight bounded polls confirmed both original dev owners, their active Cargo children and the reattached React acceptance watcher 87123. React Procedural reached 1,249 wrapper-invoked records. WGPU List reached 666 Cargo-fresh and 131 wrapper-invoked records. Neither pass emitted a root component artifact or Cargo error. The automatic collector continued without interrupting either native build. Host free space dipped to 12.701 GiB and later recovered to 14.197 GiB while the collector was still active. Both dev ports continued refusing connections.

## 13:28 UTC, Dec 5 React Procedural link and WGPU List admission

React's `w1NxCiL` Cargo pass emitted its `semio_hub_procedural_component` cdylib and `build-finished success=true`. The current raw and staged Wasm are 233,474,116 bytes and independently hash to `37f46d5640c2df64b1c42920ba69dae520a8b4a4f2e07e1e4cd9a70838e238c0`; the raw component header and stable-file identity were verified. The raw artifact mtime was 13:28:08 UTC, and the staged copy is in `w1NxCiL/w/49a7ce43f6ddde224c9945f8`. Native provenance and browser package receipts were still pending.

WGPU's List library arrived, and its actual primary WASI cdylib scheduler was waiting for a supplemental 2,560 MiB above the 3,584 MiB parent. The 6,144 MiB is a strict linker forecast, not an observed List peak. A read-only audit did not find a retained List-final peak. The current broker guards strict WASI finals against a too-small parent grant; a denied unit can still use the normal wrapper retry or fleet path before Cargo reports capacity exhaustion. The original owner remained live, and I did not override its reservation or restart it. All three live session handles persisted. Host free space was approximately 13.06 GiB during active emergency collection.

## 13:38 UTC, Dec 5 React Procedural provenance and WGPU reservation

The React Procedural native driver sealed `cargo-unit-provenance-release-7bf38b3f9d4a57bc0936f129c17f3aaf.json`. Its independently computed SHA-256 is `a8c9d5a148cd163352257d058534ced448cc3d54b27518ea40311236d9c64af1`, with exit status 0, 1,257 units, 17 build scripts, and the exact held-root manifest. React browser receipt and prepared completion were still absent at the final check.

The capacity gate admitted WGPU's actual 2,560 MiB supplemental grant, raising its List unit allowance to 6,144 MiB. The unit then reported a separate bounded growth request for current controller overhead and remained queued under the memory guard. Latest evidence shows no List cdylib or Cargo error. Fleet reported 15 ready, one working and zero idle workers. All three live session handles persisted through polling.

Host free space reached 12.742 GiB at 13:38 UTC. The existing hard-pressure collector advanced from snapshot and native-cache stages into its deduplication pass. An independent audit verified the collector process and log were active. The ongoing run has not produced a terminal reclamation result, and I did not start a competing collector.

## 13:48 UTC, Dec 5 WGPU List linked and React Procedural model verified

WGPU's same `warWpLI/prototype-02` pass finished successfully after the List final obtained its normal 6,144 MiB guarded route. I observed the genuine `rustc` cdylib process active and then Cargo's final component artifact and success record. The current List raw and staged Wasm are both 60,413,025 bytes and independently hash to `68a104148f5ea0ef0b3b356b5baf85dda841a17a349cf7efd6ccb84817fbd043`. The staged artifact is `w/f8f0084b67fe0cbf6c4aeac7/component.wasm`. The raw component header, stable file identity during hashing and mtime of 13:47:25 UTC were verified. Five components now have linked and staged bytes in the original native generation.

React Procedural's retained model is `component-models/237f425bf9a15f70edc9e1ea/8b4bf7b092438c885bcfc7f2` under the exact held browser cut. I verified the model head, rehashed its component bytes to match the verified linked output, matched semantic descriptor SHA-256 `e23bd2a88600eb21634590c8551c556fdcbebafff7f1b37595f332fc478222c9`, and checked the exact common pinned emitter tuple. Browser byte receipt and prepared completion remained pending.

All original build and reattached React watcher handles remained live. Emergency disk collection was still active and host free space was approximately 13.28 GiB at the link observation.

## 13:49 UTC, Dec 5 exact List link resource measurement

The native unit history contains one exact List-final record keyed by `semio-s-plugin-flow-list-component@semio_s_plugin_flow_list_component|wasm32-wasip2|prototype+cgu-16|cdylib`. It recorded peak RSS 2,734,312,208 bytes (about 2,608 MiB), wall 446,609 ms and CPU 379,221 ms at 13:47:27.520 UTC, consistent with the currently verified List link. This is measured usage for that exact unit. The 6,144 MiB was the admission forecast before an exact measured row existed. The measurement does not authorize applying the same peak to other extensions. Host free space then reached 13.674 GiB during active collection and both owned dev ports still refused connections.

## 13:58 UTC, Dec 5 React Procedural browser publication complete

The Procedural browser package receipt SHA-256 is `65463980351f62226947c2969acbfa00c21a5b52e66b521e24b1eabea8703b29`. I independently rehashed all 41 physical outputs, checked their lengths and verified that the package's component receipt and source/provenance association match retained model `8b4bf7b092438c885bcfc7f2`. The final prepared completion SHA-256 is `7d031bc89a939fe38b2b37d50747b85af41e4ec85e18eec1902a15160e85bcea`. It binds the same exact held cut, emitter, model generation and browser byte receipt. React now has complete prepared publications for Flow, Playbook and Procedural.

The WGPU owner still has five linked components. It was waiting on another 6,432 MiB growth request while the Brep graph exists and no Brep Cargo child had started. No Brep-final peak was found in the current history. The hard disk collector remained in the safe capacity queue. Its earlier log shows an interactive 512 MiB request waiting behind larger requests even with 824 MiB spare; later samples show a genuine negative memory headroom. The disk relief authority document names the current enforcing warden and reclaim operation, but is a disk-demand mailbox, not an admission bypass. No active launch was altered.


## 14:02 UTC, Dec 5 React starts the next native generation

The React owner closed its authentic Procedural singleton with 11 completed stages in 7,347 seconds and opened the next warm native generation `whCiMF8` for one component. The component identity and actual Cargo start are pending direct observation. Host free space recovered to 17.21 GiB during ongoing hard collection. WGPU still showed five staged components and no Brep Cargo child at this observation. Both catalogued ports, React 6018 and WGPU 6118, refused connections, so browser verification has not started.


WGPU Brep Cargo PID 67196 started around 14:02:47 UTC as a direct child of the owning native stage PID 31369. The `prototype-03` log reached 415 fresh records and one wrapper-invoked record without an error or final link by 14:03:15. The mounted owner’s readiness deadline remains about 14:57 UTC, at which point its launch owns shutdown. The separate readiness budget tested in the ticket is available for the next launch if that deadline is reached. The eight unfinished WGPU components and ten unpublished React packages make a finish within the next hour unlikely. Durations for remaining measured links and component publication vary, so there is no reliable full completion time yet.

The local machine has 10 logical cores and 16 GiB RAM. Both attested builds are active with one Cargo job each, and the 14:03 capacity observation reported warning pressure, 3,139 MiB of swap used, ongoing swap-out, and approximately −3,967 MiB of managed headroom. Starting more local compilers at that point would put the active links at risk. Native builds are the current fallback while there is no verified spare fleet slot. The delegated read-only collector audit established that the current gate has no namespace-neutral, trustworthy collector identity contract, so current queue policy was left intact.

At 14:04 UTC the React `whCiMF8` graph resolved to BIM from the exact held cut. Cargo PID 70491 was observed under owner PID 91510 for `semio-s-plugin-flow-bim-component`. WGPU Brep Cargo was still advancing, with 422 fresh records and five wrapper invocations. Host free space was 17.66 GiB. Fresh fleet status confirmed 15 ready, one working and zero idle. The current native build fallback remains active on both renderer owners.


## WGPU owner timeout recovery audit

The active WGPU build's 5 verified stages still reside privately under generation `warWpLI/w`. Its native provenance directory contained a 16,041,370 byte temporary file last written at 12:06:39 UTC and no sealed receipt. A replacement owner launched only after this owner ends can use `🔍️mounted-acceptance.ts 21600 --wgpu-only --keep-serving --wgpu-build-seconds=86400` inside the normal admitted command, with matching outer lifetime. That preserves live source witness checks and permits a 24-hour build followed by up to 6 hours of acceptance. The current lane's workspace key is `3f08bbea4d32` and 13-crate set key is `17953690c17e` in `p2cc2aa/lane.json`. Compatible warm-lane and unit CAS reuse depend on toolchain, normalized args, source, extern digests, selected environment and continued lane retention. A new owner has no established adoption path for the five private staging files as completed browser packages. Choosing a prepared source cut also changes the accepted source identity. The existing owner stays in place while it makes progress.


## 14:11 UTC, Dec 5 current build throughput and tested readiness improvements

React BIM Cargo PID 70491 was live after about seven minutes, with 48 compiler-artifact records and no reported build finish. WGPU Brep Cargo PID 67196 was live after about eight minutes, with 534 Cargo-fresh records and 35 wrapper-invoked records, no final link and no errors. Both dev ports were still closed at the 14:10 check. The React and WGPU launch handles and the attached React watch remained live during the 50-second check. Host free space reached 19.0 GiB.

Two verified changes reduce work on subsequent launches. [WGPU readiness log polling](mounted-readiness-log.md) replaces full-log reads with incremental owned-descriptor reads. The combined polling, ownership and cleanup suites passed 17 tests with 108 assertions. [Browser inspection receipt comparison](browser-inspection-receipt.md) avoids one full browser bundle rehash and preserves existing custody rechecks. I independently verified the fixture and completion tests (3 tests and 31 assertions) and the real custody test for in-place mutation and same-bytes replacement (1 test and 9 assertions). These are focused checks. The currently running owners continue executing their loaded code, and neither change has been exercised in a full new renderer build yet.
