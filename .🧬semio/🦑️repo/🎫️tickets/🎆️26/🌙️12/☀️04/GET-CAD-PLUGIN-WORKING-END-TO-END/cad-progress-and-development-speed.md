# CAD progress and development speed

## What works today

- The local React CAD playground passed 52 interaction verdicts across English and German. The run covered the Shape, Building, Energy and Structure surfaces and exercised previews, pointer placement, committed geometry and undo. It used a previously published compatible app host with fresh extension components and the persistent development state.
- The scoped CAD engine and renderer suites passed 227 TypeScript tests. The native CAD interaction suite passed 24 Rust tests. Hub convergence passed 19 tests. The authenticated request and CAD ingress contracts passed targeted checks.
- The new spatial Wasm producer passed its nine build tasks. Node, Bun and a real Vite-built Chromium page loaded its published module and returned box volumes 24 and 60. Each geometry session completed cancellation, resumption and retirement in 2,423 bounded steps. Chromium fetched the exact published Wasm SHA-256 without uncaught page errors.
- The compiler now resolves the declaration from the same verified package. The focused compiler and graph suites passed 6 tests with 48 assertions and 3 tests with 81 assertions. A strict TypeScript 5.9.3 program compiled the real spatial session against the published declaration with zero diagnostics.

[Acceptance evidence and run identifiers](cad-verification-2026-12-08.md) · [Chromium package evidence](spatial-session-staged-runtime.md) · [Compiler checks](managed-wasm-declarations.md)

## Remaining acceptance and estimates

| Check | Current state | Planning estimate |
| --- | --- | --- |
| Fresh stateful browser journey | The current fresh build published its descriptor and entered the native host pass. That pass reached 1,089 of 1,119 planned units at 15:39 UTC, with host staging still pending. | Component compilation and current host memory pressure prevent a reliable clock time. The 52-verdict browser replay starts when the current host and extensions are served. |
| Full managed CAD typecheck | Passed, exit 0, on snapshot `bfee745738b2`. TypeScript checked 10 files and repository verification found all 414 used files unchanged in the live workspace. | Complete. |
| Authenticated CAD root across a disconnect | The owned import preflight passed. The current attempt cleared graph, dependency and snapshot admission and has been compiling optimized Rust against retained cut `604765aaacf9` since about 14:44 UTC. It selects the authenticated SQLite case with one compiler job. | Allow roughly 2–5 hours after build admission. Release linking, catalog production and memory waits can extend that range. |

Completion requires the current browser journey, the full managed compiler verdict and one genuine authenticated scenario completion marker with terminal success. The separate live-release ingress has its own acceptance scope.

[Full verification notes](cad-verification-2026-12-08.md) · [Private release qualification](authenticated-cad-live-origin-mismatch.md)

## Problems and changes

| Problem observed | Change and current state |
| --- | --- |
| Browser runtime and TypeScript pointed at an older checkout Wasm binding after a successful managed build. | The CAD variant now selects the published mode-specific package. Vite resolves the runtime from that package and Typecheck verifies the exact declaration and receipt. Confirmed in real Chromium and strict TypeScript. |
| Task selection with excluded dependency execution removed owners whose files were still declared inputs. | Graph admission retains these owners for input evaluation. Neutral regression and graph suites passed. |
| Typecheck's outer ten-minute grant expired before required generators finished. | The managed workflow has a separate composite lease and preserves the per-compiler time limit. Its grant boundary tests passed. |
| Rust disk admission treated repeated hard-linked paths and interrupted history as independent successful output sizes. | Forecasting counts physical files and learns from successful clean-start results. Managed cleanup can retire an exact unproduced idle lane with ownership checks. Actual retries crossed the corrected admission gate. |
| The authenticated run lost the long-lived Vitest worker to its memory cap and reused the same enclosing lifetime for several heavyweight phases. | The narrowly selected SQLite case now runs in the original Bun owner with explicit deadlines, isolated SQLite and a success-only marker. The direct route advanced into real Cargo. |
| A compiled shared Rust source changed under the first Bun-owned auth attempt. | The live-origin producer detected the mismatch correctly after about 50 minutes of Cargo work. A separate private release route now retains and rechecks the same captured source through Hub and catalog production. Focused source-custody tests passed. Real release execution remains pending. |
| The Hub package was declared in its own workspace lock but absent from the root workspace's dependency generation. | The authenticated entry provisions and retains the Hub dependency scope before it imports CAD. The native installer and exact managed import preflight passed. |

[Build graph regression](exclude-dependencies-input-slice.md) · [Cargo storage forecast](lane-growth-physical-forecast.md) · [Authenticated owner and SQLite](authenticated-cad-owned-run.md) · [Source mismatch and private release](authenticated-cad-live-origin-mismatch.md)

## Use of parallel resources

The main agent is coordinating and validating the actual playground and Cargo runs. Two GPT-6.1 Terra High agents own the spatial/browser and authenticated Hub execution tracks. GPT-6.1 Terra Low agents did independent build and host audits. The playground and authenticated Cargo are active together. The managed session laws, native installer and Typecheck have finished. One observed load sample reached about 18, and multiple requests queued for memory or while the host was swapping.

Fleet capabilities were tried. The exact authenticated scenario could not be dispatched as a signed remote operation, and earlier full Typecheck requests found no eligible idle worker. The real local Cargo attempt still restored 80 compiler units from the fleet. Native execution is the fallback where the fleet admission contract cannot carry the requested operation. The two-job authenticated attempt reached Vitest's 9,830 MB process-class cap. Its replacement keeps Cargo at one job while separate verification work uses independently admitted capacity. This is the fastest stable configuration established so far.

[Owned authenticated runs](authenticated-cad-owned-run.md) · [Two-job failure evidence](hub-two-job-kill.md)

## Long-term improvements, in priority order

1. **Capture only the selected source and dependency closure.** The fresh playground captured about 178,000 files and 1.7 GiB after three observations. Preserve graph/input provenance, but compute and retain a content-addressed cut for the selected operation, including its transitive compiler inputs and lockfiles. Subscribe to workspace change events to invalidate affected owners, and keep bounded filesystem verification as the correctness fallback. A private acceptance run should use that same held cut for the host, generated code and catalog, with its source identity on the result. Track median and p95 files, bytes and time captured per scoped check.
2. **Make artifact receipts the build-to-test interface.** Each producer should publish one explicit manifest containing its authorized input fingerprint, build mode, toolchain, file digests and logical exports. Have Vite, TypeScript, native law runners and the catalog consume that same contract. This eliminates the current split between stale generated checkout files and the real Products store. Reuse artifacts across jobs and machines only when these fields match. Track verified cache hits and owner executions per check.
3. **Provide a small genuine vertical acceptance target.** Keep a CAD-only Chromium journey and a real SQLite two-client Hub/root exchange that use exactly the plugin and host features their assertions need. Preserve the full suite as a separate gate for the production integration surface. Run deterministic geometry, API and state-transition laws early while the costly native host is compiling. Record phase-specific completion so a retry can reuse a verified executable or catalog stage instead of recompiling both. Track time to first useful failure and release-gate elapsed time.
4. **Give the scheduler accurate custody, footprint and phase data.** Put all compiler, browser and harness children under the same owned admission and propagate cancellation. Size grants from host-observed process trees and per-phase measurements. Use inode-aware storage accounting, atomic publication and live lease-aware eviction. Expose which phase is waiting, what hard limit it hit and the next admissible action. Use fleet workers for compatible units and remote acceptance once that operation has a signed, reproducible contract. Track queue time, memory cancellations, safe reclaimed bytes and CPU time per accepted result.
5. **Scope dependency preparation and separate bootstrap health from product builds.** A Hub command should request the Hub lock and generation explicitly. Bindings for separate workspaces should have separate publication locks where their ownership permits it. Keep a last verified repo executable available for read-only inspection and preflights while a new executable builds. Check the native launcher and its changed owner APIs with a small atomic compile before promoting them to shared build entry points. Track lock contention and time spent rebuilding tooling before product work can start.

I would prioritize the first two changes. They address the repeated whole-workspace recapture and the repeated Wasm and generated-input owner checks observed on this task, while making the remaining optimizations measurable.

## Later checkpoint

The strict browser reuse attempt identified stale source inputs in the CAD host and all four extensions. It also exposed repeated recapture against the same immutable stale host. That retry classification is now corrected and covered by four focused tests. The one-job fresh playground has since been admitted and entered real locked Cargo preparation. [Existing host verification](cad-existing-host-freshness.md)

The prototype Hub worker detected another real source change after compiling hundreds of units. I stopped its automatic third recapture and confirmed the exit and lease release. The retained release path is now the primary authenticated acceptance route. The scoped Hub dependency synchronization is active, and a tested pre-graph owner hook now invokes that same scoped producer for the exact CAD routes on a fresh machine. [Retained source and release gating](authenticated-cad-live-origin-mismatch.md) · [Dependency preflight](authenticated-cad-dependency-preflight.md)

The current native installer exposed missing installed-generation lock implementations. These have been restored using the standard filesystem advisory locks, and the next owned native run includes both existing generation hold laws and the Wasm declaration discovery regression. Full managed Typecheck remains behind that installer. [Generation hold repair](repository-installer-generation-hold.md)

The dependency sync later reported its fleet manifest published and then showed no new progress for many minutes. The shared-store code continues into manifest announcement and an unbounded prune after that event, so the exact pending await remains unproved. Move shared-store maintenance to a separately admitted, cancellable operation with per-phase progress. A scoped dependency sync should complete when the verified local binding and any required publication settle. The team stopped the stalled sync and switched that one invocation to the supported local-only fleet-fetch mode.

## 12:47 UTC checkpoint

The native launcher installed successfully. The follow-up Rust unit run explicitly requests one job, but the Cargo gate still charges a 3,584 MB minimum for this test invocation. It is queued behind the independent playground, managed Typecheck and Wasm work. Hub's local dependency synchronization completed successfully and the missing workspace imports now resolve. The managed import-only invocation is rechecking the complete Hub producer closure before it imports the scenario. The playground linked its native descriptor helper and moved into provenance checks for the component phase. The spatial Wasm build is compiling, and full CAD Typecheck admitted its generated-owner run.

The next checkpoint is the managed Hub import verdict. The earlier real Hub attempts spent roughly an hour in native work before source drift invalidated them. Treat that as a measured lower planning reference for a cold, retained release run on this shared host. Release optimization, catalog publication and queueing can add time. The fresh browser and full Typecheck completion times depend on their native producers. I do not have a reliable clock time for all three acceptance gates yet.

The fleet-stall audit confirmed three post-publication waits that need separate progress and cancellation evidence. Instrument those waits before changing them, then move independently retryable cleanup outside the dependency installer’s critical path with explicit ownership. [Fleet publication audit](fleet-install-publish-stall-audit.md)

## 13:06 UTC checkpoint

The managed spatial run completed all 10 planned tasks with exit 0. Its graph recorded live drift after capturing source, so this is a retained-snapshot result. The ordinary CAD playground retry entered Cargo preparation. The actual macOS descriptor bundle from the previous failure was independently republished in full under an owned test destination and kept its binary, receipt and index digests. The product retry still has to publish its current artifacts and run the complete browser journey. [Descriptor publication investigation](cad-descriptor-publication.md)

Full CAD Typecheck admitted its generated-owner phase at one job and 2,786 MB after 742 seconds in the queue. I canceled the separately queued 3,584 MB supplemental native installer test before it started Cargo so it would stop delaying product checks. The installer itself had already succeeded. The real Hub preflight verified its graph and reached its own task. That task is still checking the Hub dependency generation under the original invocation before it imports CAD.

The detailed fleet view reported 13 working, one ready, zero idle and four offline workers, with an incomplete reader result. The single ready record showed low disk and memory guard activity. The local scheduler has kept the major checks live whenever their memory grants fit. Adding more heavy local compilers at the measured footprint would increase suspension and retry costs.

The owned Hub preflight exited 0 with `authenticated-cad-import-preflight: ready` in `20261209T124104340Z-58676-d9q5iy`. The real retained-source release started in `20261209T130720394Z-4421-f250ms`. It must still produce its candidate, bind the trusted catalog, run the two-client interaction and report the completion marker with terminal success. The fresh browser retry acquired cut `35bda3cffb20` with 177,989 files and 1,756 MiB in 111 seconds. It refreshed the root Cargo lock only in the captured checkout, through its normal snapshot command.

## 13:40 UTC checkpoint

The fresh playground published the real descriptor product and admitted its 1,049-unit component source plan. The main Rust cache image then refused the first pass before compiling. The graph-independent grow path and size-aware host reserve passed their focused tests. The live size diagnostic showed the required image would exceed the 32 GiB macOS per-image ceiling. I preserved that ceiling, avoided broad eviction and started the playground in its supported fresh compiler lane with one compiler job. The host pass can use a separate lane image. [Storage recovery](cad-component-storage-recovery.md) · [Platform ceiling and relayout](rust-image-growth-ceiling-and-relayout.md)

Full managed Typecheck timed out at its 60-minute workflow lease during the nested Wasm owner. It did not reach TypeScript. The observed one-hour preparation, previously measured 22-minute spatial Wasm build and separate ten-minute compiler limit justify a bounded 120-minute outer workflow. The neutral timing regression passed, the implementation promoted, and the warm retry started as `20261209T133801922Z-37351-f67hpg`.

The retained authenticated release reached the Hub runner. It passed scoped dependency verification and staged snapshot `92811f20a52a`, then timed out acquiring the shared snapshot lease before starting Cargo. A sanctioned read-only borrow of that exact snapshot succeeded afterward. The agent is tracing the lease handoff and preserving the release runner's ability to verify a genuine retained cut. A completion time for the full chain is unavailable until a release build holds that cut.

## 14:30 UTC checkpoint

The full managed CAD engine typecheck passed in `20261209T133801922Z-37351-f67hpg` after 3,079.8 seconds. All 414 observed files remained unchanged on the live tree. The 120-minute composite loan reached the actual compiler after the owned spatial Wasm producer finished.

The browser's native host pass started and reached 254 units after four minutes, including 171 restored from the fleet, despite the separate fresh shard being refused for physical host space. The native driver used its managed fallback and passed the latest storage admission. The browser replay and current extension activation are still pending.

The authenticated runner's smaller retry refused at graph admission because its 512 MB enclosing grant could not carry its own 2,048 MB graph minimum. The next exact invocation uses the documented scheduler-managed 3,584 MB one-job parent. It remains at the head of the queue, with no new refusal and no completion marker.

## 14:45 UTC checkpoint

The 3,584 MB authenticated release invocation `20261209T135615932Z-70010-p577fl` was admitted, cleared the previous graph and shared snapshot lease failures, and completed its 1,604 source admissions. Actual optimized Cargo is compiling from retained cut `604765aaacf9`. Its separate lane image was refused for current host free space; managed native compilation continued in the normal fallback path. The pass still needs a sealed Hub candidate, trusted catalog, client exchange and completion marker.

The CAD playground descriptor published and the native host pass reached 591 units, with 249 restored from the fleet cache. The status has zero staged host components at this checkpoint, so the complete Chromium replay is pending. Local implementation promotion fell back to the existing seal because the separately developed fleet sidecar referenced a physically missing generation module and schema. The running builds retain their valid code and source cuts.

## 15:45 UTC resource and build-graph checkpoint

The browser host has reached 1,102 reported compiler units out of 1,119 planned. Host staging and the current Chromium replay are pending. The authenticated Bun owner kept its retained source cut and crossed an hour of optimized Cargo without the earlier supervisor failure. Its Hub candidate and client test are still pending. The host has 10 cores and 16 GiB of RAM. A spot sample showed 6,836 MB available, 1,074 MB in swap, zero current swap-out and load 5.91. Both managed compilers are running with one job each, and the browser build continued to see brief compiler suspensions. Full CPU use was not observed. More compiler jobs would require enough memory and disk slack on the actual critical path.

The CAD component root has three direct unit dependencies and a 1,119-unit closure. The wasm OS kernel has 398 downstream units within that graph, and 135 nearest-candidate misses in the sampled log named its extern identity. This supports measuring the effect of narrower stable contract packages and separately owned capabilities before changing cache policy. See [the unit graph and cache analysis](cad-host-unit-graph-speed.md).

At 15:48 UTC the component unit graph and Cargo artifact stream agreed that `semio_hub_cad_component` was the last target name missing an artifact event. Its composition library reached 1,993 MB against the 1,536 MB library budget for the 16 GB worker class. Use that measured hotspot when evaluating changes to composition and contract boundaries.

## 16:04 UTC checkpoint

The fresh host pass linked and staged one CAD component with zero failures, sealed compiler provenance, and completed its describe, transpile and probe stages. Transpile forecast 5,423 MB and initially waited for host memory. Normal admission started it after the bounded calm-host wait. The playground retained its source snapshot and began the first fresh extension compilation. The five-component Chromium replay is pending.

The host's emitted descriptor moved Undo, Redo and clipboard entries into app commands. The source trace found the React shortcut route and native artifact-edit command handlers still in place. The repository writer refreshed the checked-in CAD pair from the successful prototype emission after pair verification, independent schema validation and scoped source checks. The already-running Hub cut contains the previous pair and verifies its own release emission against those exact bytes. The release comparison remains open. [History command ownership](cad-history-ownership.md) · [Descriptor refresh and evidence](cad-descriptor-refresh.md)

## 16:40 UTC checkpoint

Building linked and staged on the same captured prototype cut. The next pass is Energy, with 721 planned units. Shape and Structure still need their own qualification before the Chromium run. The available physical backing was 28.76 GiB and the mounted Rust image had 13.14 GiB available when Energy began. Scratch teardown alone does not promise to reclaim the retained build artifacts. The authenticated release was still emitting compiled units at about 117 minutes. The browser's remaining build time depends on how much the remaining extension passes can reuse. [Storage evidence](cad-component-storage-recovery.md)

## 17:44 UTC checkpoint

The normal playground rebuilt and staged all five fresh prototype CAD components on cut `32e77b85f899`. Live activation then refused each one because the shared `StepContext` contract source changed during compilation. The original process automatically captured `2cd9334db795` and started a new descriptor producer. Newly started React CAD launches now require and verify the full five-component boot set. The managed routing and activation regression suite passed all six tests. The explicit held-cut route is being extended through the CAD spatial package and emitter owners so the browser can run with a consistent build despite live edits. The authenticated release remains in optimized Cargo from its own immutable cut. At 17:37 UTC its log showed 1,243 `Compiling` starts with no reliable release-plan denominator. [Activation drift and verification](cad-activation-source-drift.md)

## 18:02 UTC checkpoint

I stopped the older host-only retry with SIGINT after the held-cut implementation passed its focused checks. The command returned 130 and released its leases. A new held-cut launch held its preparation and entered actual renderer Cargo. It failed after about nine minutes when four retained-value macro expansions called a three-argument signature for a four-argument Rust API. The exact compiler diagnostics survived in Cargo’s fingerprint output, even though the direct launcher did not create an outer run log. The renderer never reached Vite. At this checkpoint the mounted Rust cache had 14.86 GiB available and its backing filesystem 29.66 GiB. [Held-cut implementation](cad-retained-cut.md)

## 18:14 UTC checkpoint

The seed identity call sites were repaired and the focused fixture checks passed. The next held-cut compile still reported the old macro errors because Cargo reused a macro artifact whose fingerprint points at paths in the previous retained checkout. The failed consumer was newly compiled, and the new checkout contains the corrected calls. The build directory now needs an identity that binds its Cargo fingerprints to the actual held cut. The Hub is still compiling its original unchanged cut. [Compiler evidence and cache diagnosis](cad-held-cut-real-launch.md)

## 19:37 UTC checkpoint

The held browser attempt reused no old Cargo fingerprints and passed the earlier retained-clone and store compile failures. Surface, Editor and Graph published in cut `bd2cf1288883`. The CAD spatial package reached planning and was refused because the prepared wrapper selected the Canvas producer. The actual spatial owner uses the browser-module producer. Replaying the exact manifest confirmed 519 arguments for the wrong choice and 495 for the declared one, against the planner's limit of 512. The next launch will reopen that cut, verify its published renderer packages and rerun the missing spatial step. [Held launch evidence](cad-held-cut-real-launch.md)

The first Hub Cargo release exhausted its four-hour scenario budget after 14,079.534 seconds of Cargo and 1,743 compiler-unit publications. It exited 1 before linking and the client test never ran. The exact case now has an eight-hour scenario allowance inside an eight-hour-fifteen-minute phase. Testing confirmed that a shorter caller deadline still takes precedence. The new managed run `20261209T184458343Z-19741-gygov4` admitted into optimized Cargo on independent cut `41efb14ab07d`, which contains the refreshed CAD descriptor and amended budget. Release linking, verified catalog publication and the authorized client scenario remain. [Hub release evidence](authenticated-cad-dependency-preflight.md) · [Retained Cargo custody check](hub-retained-cargo-lane.md)

A capacity sample showed ten cores, 16 GiB RAM, 6,790 MB available, 1,521 MB swap occupancy, zero current swap-out and load 5.5. The running authenticated command held 3,584 MB, with 3,213 MB observed. Some cores were idle. The scheduler has to admit peak-memory and disk reservations as well as cores; the earlier watchdog, memory freezes and image admission failures show where extra concurrency would be counterproductive on this machine.

## 20:56 UTC checkpoint

The fifth CAD launch reopened `bd2cf1288883`, verified and reused the three published renderer packages for that same cut, and built the spatial-session package in 18 minutes 29 seconds. The descriptor emitter then compiled on the same held cut. Its live stream had 314 compiler artifact events at 20:55 UTC, after approximately 45 minutes. The full component build and current Chromium replay are still ahead. The product reuse reader hashes the bytes it holds during the read. The existing publication marker does not store a historical content digest. [Reuse evidence](retained-renderer-package-reuse.md) · [Held launch evidence](cad-held-cut-real-launch.md)

The authenticated Hub retry has a fresh admitted cut, `41efb14ab07d`, with the updated descriptor and workflow budget. Several of its largest Rust units waited for fleet or local memory admission and subsequently produced real artifacts. One low-memory wait used a temporary 5,648 MB grant and its local fallback completed. The Hub binary, trusted catalog and authenticated client exchange are still pending. The current native phase of both tracks is still producing artifacts, so a precise completion time remains unavailable.
