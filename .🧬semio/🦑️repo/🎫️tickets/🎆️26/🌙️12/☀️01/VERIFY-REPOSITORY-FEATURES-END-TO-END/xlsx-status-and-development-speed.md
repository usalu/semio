# XLSX status and development speed

## December 3, 17:20 CET checkpoint

### Verified progress

- Native mounted Strict and Transitional each passed the registered scalar edit, undo and redo, workbook reopen, and persisted Store history reopen and undo on seal `119a6ae70a12`. The two test bodies took 3.20 and 2.30 seconds. The earlier mounted Base scalar smoke passed on seal `43e7cd036c62`, including six scalar and row mutation history scenarios, a Calamine reopen, and untouched archive bytes. All three profiles still use the registered cold-replay owner path.
- Central native seal `27904ea4a357` ran 14 cases. Thirteen passed, and the repeated metadata refusal case failed its fixture's retirement accounting. The fixture now reconciles the caller's returned recovery progress with any already-native debits, follows the caller's Work grant, and asserts exact release of the original owned diagnostic. Source review verified that the production caller already reconciles the reported progress. Focused native seal `abe2229f1dd6` was queued at the last log check.
- Relationship inverse selection, frame production, staging and refusal now live in their own XLSX workspace member. All four actual-source shaped checks passed after the move, including a separate OpenPyXL round trip. The package limits check passed. The audit found the workspace and lockfile entries consistent and all cross-package calls public. The controller and whole-owner native insertion bridge still need mounting and end-to-end verification.
- Running the shaped checks together exposed that nested runners reused the same temporary executable. Each invocation now owns a unique temporary directory inside the ticket. All four checks then passed in parallel.

### Forecast and remaining risks

| Check | State at this checkpoint |
| --- | --- |
| Central worksheet and OPC owners, seal `297ba5e97f6d` | 566 compile announcements, about 34 minutes after command admission |
| Store pending preflight cancellation | 85 compile announcements, about 7 minutes after command admission |
| Repeated metadata refusal regression | Sealed, waiting for admission at the latest log check |
| Registered retained relationship publication | Controller, native whole-owner insertion, and canonical factory wiring pending |

The current gates should give the next verdicts in tens of minutes if admission and compiler throughput hold. The logs do not expose a dependable remaining-work denominator. A full XLSX finish date is still unverified because retained publication and mounted verification must follow the gates. The release acceptance should cover refusal and cancellation, atomic publication, undo and redo, archive save, independent reopen, and unchanged unrelated parts. The broader repository goal remains active with no reliable finish date.

### Resources

I used all four agent slots for coordination, two implementation streams, and an independent package and integration audit. The Strict and Transitional run recorded 421 local compilations, 195 local cache hits, and 196 offloaded compilations. The preceding central native run recorded 421 local compilations, 161 local cache hits, and 201 offloaded compilations. Both sealed runs recorded zero fetched fleet units. Local verification and shaped tests continued while the fleet ran. The host broker sampled 4,895 MiB available on 16 GiB RAM, 1,709 MiB swap, load 5.27 on the previously measured 10 logical CPUs, and two 1,536 MiB Cargo reservations. The broker reported 139 MiB below its spare-memory target at that instant. Memory admission is the current limit on adding local native work.

### Long-term development speed

1. Create small native acceptance targets that exercise the real Store and retained owners using the same language-neutral contracts as the mounted profile matrix. Give every test invocation isolated temporary outputs so local, replica, and fleet checks can overlap.
2. Deduplicate identical native compilation across profile, Store and central runs using the compiler, target, flags and transitive content. Seal only the exact target dependency inputs. Expose which source or dependency edge invalidated reuse.
3. Put admission waits, memory holds, compilation phases and tests in one fast ledger-backed view. Include peak versus reserved memory, distinct units, local and fleet cache hits, offloads and verified final receipts.
4. Use a bounded fleet queue with fallback to local work on the same seal. Tune reservations using observed peaks and preserve the tests already executed and outputs already cached.

## December 2, 19:25 CET checkpoint

### Verified progress

- The native mounted Store passed the 64-sheet scalar edit case. It edited Sheet63 A1 through the actual editor command registry, settled the mutation, added one history entry, and agreed with Calamine. The complete managed build took about 100 minutes. Its 810 compiler units included 101 local cache hits, 196 fleet cache hits, 399 local compilations and 114 offloaded compilations. [Mounted Store result](xlsx-mounted-store-live-result.md)
- Office published an identified guest. The initial sealed browser replay passed 18 of 21 Strict and Transitional cases. Five targeted cases, including all three original failures, passed on the same guest after frontend fixes. Those targeted browser runs validated the ECMA schemas and independently compared the workbook cells. Together the runs cover all 21 cases, with different frontend revisions across the two runs. Earlier native snapshots passed 63 tests across seven targets. [Browser recovery](xlsx-sealed-replay-recovery.md)
- The live address cursor now transfers the same boxed cursor and original source across one-unit revision polls, with separate reservations for startup, traversal, final return and retirement. A source-level harness passed success, cancellation and source identity boundaries. The expanded registered law adds pointer identity, balanced frame accounting, and exact scratch and binding retirement. It parsed and passed scoped diff checks. Its managed run must capture a later snapshot to execute those new assertions. [Retained revision](xlsx-worksheet-retained-revision-live.md)

### Problems encountered and fixes

- A cleanup command I ran removed shared generated fixtures during a replay and unlinked logs from concurrent runs. I restored the pinned ECMA schemas and regenerated the workbook inputs, then changed the wrapper to retain per-attempt inputs and logs. A separate interrupted native attempt has a generic failure status, with its precise terminal diagnostics unavailable after the log loss. [Input custody](xlsx-sealed-replay-recovery.md)
- Browser verification exposed a stale first read after a save acknowledgement, a transient local Vite import failure, and a fallback case with no observed terminal notice. The renderer now retries verified reads within a bounded deadline, the browser runner retries the local startup failure once, and the targeted replay covered all three affected paths. The two renderer suites passed 15 tests. [Save readback](xlsx-marketplace-save-readback-audit.md)
- The Hub path previously lost the useful cause of native build termination. The managed runner now reports the actionable compiler message or process status and the affected file when sealed-source verification detects drift. The ongoing authenticated run still needs its terminal result and publication receipt. [Hub diagnosis](HUB-XLSX-RELEASE-DIAGNOSIS.md)

### Expected finish and dependencies

The worksheet and Base UI native suites and the authenticated Hub matrix are running. The Base UI run had spent roughly 49 minutes overall with no selected-test result. The latest capacity sample shows compiler growth requests waiting for memory; the Hub also competes for the serialized graph planning stage. These are the next expected receipts once scheduling admits their remaining phases.

The production array command is the critical path. It still needs to route through the actual Store-owned job and complete preview, overlap/diff, recalculation, atomic publication and paid retirement. On cancellation, a mounted test must prove that the original snapshot and history remain intact. Success must commit exactly once and reopen with the independent oracle agreeing. The staged control-Arc draft exposed a framework split needed for a one-work-unit grant: its existing publication operation consumes three work units together. It needs a tested split before that claim is valid. The retained worker also needs to reserve future storage before moving the original cursor, read and control into it. A staged allocation-first design keeps those owners recoverable on denial and cancellation. [Production cancellation seam](xlsx-array-production-cancellation-seam.md)

After the last production change, budget at least one fresh managed integration and publication cycle plus the consolidated browser replay and authenticated Hub receipt. The previous Office publication took about 40 minutes, and the cold mounted Store test took about 100 minutes. These are planning references for the verification phases. Queue time and the unfinished Store integration make an overall finish time unreliable today.

### Resource use

All four agent slots are assigned. Two execution workers own distinct retained-job and overlap boundaries, one audit worker is mapping the mounted Store test, and the coordinator owns integration and live verification. Three managed runs are in flight. The machine has 10 logical CPUs and about 42 GB free disk. Sampled one-minute load ranged from 7.3 to 11.0. The scheduler denied a roughly 107 MB growth request while carrying prior memory reservations. Recent samples showed about 2.8 GB of swap. A second heavy build beside the current jobs would compete for the same memory and has no independent verification value. The fleet has already contributed real compiler work; current availability depends on the stage, so the existing jobs use local fallback as available.

## Long-term priorities

1. **Start from a persistent, incremental owner index.** Resolve one target and its prerequisites from a sealed generation. Admit independent graph slices under an explicit budget. Measure time to first executable phase, slice queue time, and invalidations by cause.
2. **Make exact, cached stage outputs first-class.** Content-address the source, dependencies, generators, and toolchain used by each stage. Publish separate build, component, transpile, and replay receipts. Browser-only edits can then reuse a proven guest. Measure rebuilds due to source drift and the percentage of runs that resume from a cached stage.
3. **Schedule by measured peak memory and account for each process tree once.** Release capacity at phase boundaries and send large links to workers with enough RAM. Expose active placement, prediction error, queue time, and idle CPU caused by memory waits. Verify accounting before increasing the worker count.
4. **Give each artifact one official mounted contract target.** Use language-neutral fixtures, the real Store and public editor entry points, and an independent file implementation. Make edit, cancel, save, reopen, authorization, and history individually replayable. Run the smallest affected contracts early, then the full acceptance matrix against a single identified build.
5. **Keep run inputs, diagnostics and terminal receipts in per-run custody.** Persist the first actionable error category, exit status, input identity, and output identity. Support targeted retries by stage. Keep active attempts outside any shared cleanup scope and expose their state by run ID.

## Earlier checkpoint and publication history
# XLSX Status and Development Speed

## Current acceptance

| Check | Result | Remaining |
| --- | --- | --- |
| Native Rust | 63 passed across seven integration targets. The first run passed 15 on 39cffea91d7d. The second passed 48 on e700cf2c0a19, including 7 array creation, 17 clipboard, 11 worksheet cursor and 13 calculation tests. | The mounted cancellation and history admission regressions are separate from these targets. |
| Office publication | Core f4ad4203f583fde1840f1c874fa3b38b73a8c40fc14aeda63eca8e56ccf65c6d published with 20 registered apps. The live guard observed 158 XLSX Rust sources, 10 Office assembly sources and zero omissions, changes or missing files. | Reissue the source witness if a product fix changes the covered source. |
| Chromium | All 21 distinct journeys now have passing evidence across the original and targeted runs against the same Office core. Both profiles passed the shared-formula and array clipboard cases. | The fresh full-suite run is live and awaits a new Office publication with its durable receipt. |
| Independent workbook reader | LibreOffice preserved the exact padded escaped value in all four real browser outputs from Strict and Transitional, covering both initially inline and shared-string storage. | Repeat if the text path changes. |
| Authenticated Hub | The release command reached graph dispatch and then failed building the native Hub Cargo artifact. | Isolate its primary failure, fix it, and execute the authenticated release matrix. |
| Mounted cancellation and history | Neutral fixtures, syntax-checked Rust inputs and a retained lookup and preview draft are in the ticket. | Integrate the actual captured Store read, grant enforcement, phased preparation, recalculation and retirement, then execute mounted cancellation and history admission regressions. |

## Fixed during this run

- Shared-formula clear records one typed inverse that restores the master and exact followers. Native tests cover shifted rows, implicit addresses and redo. Chromium exposed a separate Undo behavior after save.
- Array edits preserve supported cache recalculation and invalidate caches on unsupported fallback. Native and browser calculation and creation checks passed.
- Canonical save preserves escaped text and intentional padding across both profiles. Independently opening the actual output in LibreOffice confirmed this result.
- Two Store source closures exceeded their configured limits. Code moved into its existing canonical owner and repeated durable owner bounds were consolidated. The current build compiled those owners and published with the original limits.
- The Hub matrix now requests the release profile required by trusted component production and the release browser shell. Reaching the native Hub build establishes that the earlier build-mode mismatch was cleared.
- The replay checks the source receipt before launching, runs on one retained capacity grant and records distinct archives around Undo and Redo for full OPC equivalence checks. The four blocked Undo journeys have yet to reach the final archive assertion.

## Timing and resource use

Three parallel agents own shared Undo, array clipboard and the native Hub failure. Earlier agents covered the source admission fixes, independent checks and retained runtime audits. The local host has 10 cores and 16 GiB RAM. The successful Office guest build took 2,413 seconds, averaged 49.8 percent CPU, recorded 52 frozen samples and reached 4.01 GiB swap. The native runs offloaded 124 and 189 units to the fleet, respectively. Wasm final compilation alone took 352.5 seconds, and no fleet slot fit the 7,067 MB predicted final at initial scheduling. The combined Chromium reservation waited about four minutes before starting. The Hub spent over 50 minutes in one graph slice queue before its later work.

A harness correction can be replayed against the same published guest. A product correction needs a fresh build and publication. The most recent Wasm build by itself took about 40 minutes. A full Hub estimate depends on isolating its native failure. The mounted cancellation and history admission work requires implementation and an executed regression.

## Long-term improvements, in priority order

1. **Make owner-scoped execution independent of broad graph construction.** Back the named owner and target with a content-addressed declaration index and an exact prerequisite-producer index. Issue real authority for the owner and selected children from sealed inputs. Verify task identity, child authority, cancellation and outputs against the current route. Measure p50 and p95 to first executable phase for cold and warm runs.
2. **Key incremental rebuilds to exact consumed inputs.** Seal selected sources, generated inputs, toolchain and configuration before execution. Use the same closure and compiler identity for local, fleet and proof paths. Preserve immutable artifacts and separate receipts for compile, component binding, transpile and browser replay. An unrelated shared-worktree edit should leave an existing exact closure reusable.
3. **Schedule for memory peaks with one effective reservation per owned process tree.** Model graph indexing, host build, guest final, Vite and Chromium as phases. Reconcile synthetic and explicit grants by process identity, start and boot. Release reservations as phases end, and schedule Wasm finals directly to qualifying hosts. Track queue time, admission misses, suspended wall time, swap and useful CPU by phase.
4. **Create fast mounted artifact contract tests that use the real runtime.** Give each artifact a focused runner for a published guest, neutral fixtures, Store-issued snapshot reads, exact operation cancellation and publication receipts. Assert save checkpoint semantics and logical cell identity independently of DOM virtualization. Keep focused replay and the authenticated matrix independently runnable so a single red case can be reproduced against a recorded guest.
5. **Expose the actionable failure and keep structured phase history.** Emit one terminal reason with the original compiler, provenance, resource or application cause, target identity and diagnostic record. Distinguish queued, suspended, retrying and terminal states. The failed Hub log is roughly 75 MB and ends with a generic artifact build error.
6. **Make retained artifact operations testable by construction.** Reuse bounded traversal and Store authority primitives across editors. Give expensive phases measured demand, cancellable progress and owned retirement. Exercise the normal mounted path with one-unit grants, validate independent saved output and prove stale or unauthorized writes cannot publish.

Supporting evidence is recorded in [the acceptance log](xlsx-current-acceptance.md), [the graph work audit](owner-only-dispatch-audit.md), [the capacity reconciliation audit](host-capacity-synthetic-grant-audit.md) and [the retained Store preparation audit](xlsx-array-production-cancellation-seam.md).

## Latest follow-up

Both clipboard exports already contain the copied B6:B8 array and the expected 8, 10 and 12 values. The observed failure occurred only after reopen. The journey now waits for the requested row to materialize across the viewport remount and recognizes the expected partial-copy refusal. A coordinated two-profile browser retry is live. Shared Undo remains under investigation.

The previous Hub run emitted a reference to a diagnostic log in a lane that has since been removed. The native builder also drops Cargo stdout JSON compiler-message events from its bounded diagnostics. Repair that reporting gap so the next native Hub run retains its primary cause even if build storage is reclaimed. It does not explain why the prior compiler exited.
## December 2 verification checkpoint

All 21 distinct Chromium journeys have passed across the original and targeted replays, and 63 native tests passed across seven targets. The fixes cover Undo and Redo shortcuts and archive equivalence, a Folder Store stale-read race after persistence, worksheet viewport rebinding during clipboard reopen, and preservation of Cargo compiler errors for Hub diagnosis. LibreOffice independently verified the escaped text outputs. The mounted scalar Store smoke now has its own integration target and has passed Rust syntax parsing. Its managed run has reached repository orchestration.

The fresh Office build admitted 723 of 723 guest units and has begun executing the graph. The latest sample recorded four compiler units on fleet workers and seven fleet cache reuses. The host memory guard briefly held a local compiler unit. A previous full Office guest build took about 40 minutes, which remains the planning baseline for a cold rerun plus browser replay. The authenticated Hub matrix is at the native build and has run for about 16 minutes on its automatic second attempt. An edit to an admitted source invalidated the first attempt. New Hub runs opt into the existing immutable source snapshot path. The current attempt began before that change.

The remaining acceptance work is a durable publication with a single complete Chromium replay, real authenticated Hub execution, and production-mounted cancellable array work with a verified Store outcome. Timing for Hub and mounted cancellation remains uncertain. For development throughput, prioritize immutable owner closures, memory-aware phase scheduling, and focused mounted acceptance that can replay a verified guest without rebuilding it.

## Live checkpoint after the second Hub source invalidation

The XLSX acceptance baseline is 63 passing native tests across seven targets and passing evidence for each of the 21 Chromium journeys across the earlier suite and targeted reruns. LibreOffice independently read the exact padded escaped strings from four real browser outputs. The latest candidate still needs one complete replay against a fresh Office publication with its durable receipt, a passing mounted Store smoke, authenticated Hub execution and a production-mounted cancellation regression. The retained array work remains staged and has standalone tests for traversal, preview transfer, inverse ordering and footprint. The mounted cancellation path still needs implementation and verification.

The Office rebuild reached 279 compiled guest units and 25 reuses, including 15 fleet reuses, around minute 61. The memory warden held its next compiler unit. The mounted smoke compiled from a source snapshot that includes the new test target and neutral fixture. It was still in Cargo execution after roughly 44 minutes. The Hub release matrix invalidated two attempts after admitted framework sources changed during compilation and started attempt three. The new Hub entry path requests an immutable source snapshot, but the live command began before that fix. The Hub log also contains a macOS SDK cache-write warning, with no established terminal failure from it. The previous good Office build took about 40 minutes. Current progress and capacity contention make that a historical baseline, so there is no reliable finish time for the current gate or overall acceptance.

All three additional agent slots are assigned. Two agents are advancing retained cache planning and exact original projection, and a third is auditing verification latency. A local sample on the 10-core, 16 GiB host showed load 9.11 and about 6 GiB swap in use. The fleet has contributed both compilation and cache reuse. The host memory warden is the immediate local limit. Additional overlapping builds would increase pressure on the existing jobs.

The most important long-term change is to make the sealed owner closure the unit of planning, execution and evidence. A task should resolve directly to its exact source and prerequisite outputs, build from that immutable input on any qualified host, and publish stage receipts that permit targeted replay of the same artifact. A capacity scheduler should place memory-heavy final links on qualified workers and release phase reservations promptly. A mounted test harness should use the normal Store and renderer against an existing verified artifact, including cancellation, saved output and independent workbook comparison. Track time to first useful work, time lost to source retries, cache hit rate and reservation wait by phase. These measures distinguish saveable orchestration time from necessary compilation.

## December 2 status after managed Office component staging

### Verified progress

- The real mounted XLSX Store scalar smoke passed on the sealed source snapshot. It loaded a 64-sheet neutral fixture, changed the last sheet, settled the operation and resulting history, and reopened the saved workbook. Calamine independently read Sheet63 A1 as 42. The first successful native build took 99 minutes 56 seconds and recorded 114 fleet compiles and 196 fleet cache hits. See [the mounted Store result](xlsx-mounted-store-live-result.md).
- All 21 distinct Chromium journeys have passing evidence across the original suite and targeted reruns. LibreOffice independently checked four escaped-text exports, and 63 earlier native tests passed across seven targets. The current consolidated browser run is pending.
- The latest Office attempt compiled 429 units, reused 1,004 and staged its only component at minute 39. It advanced to artifact capture. Publication of the retained transpile receipt and the full browser replay were pending at this checkpoint.
- Five focused Rust tests and eight independent XML address cases passed for a staged revision cursor. It walks the original retained tree with one work unit per leaf step. Fixed frame pages grow without copying populated frames and retire child-first under separate storage and release grants. The depth-300 case exercises at least 19 pages and checks that reservation and release bytes balance. A typed Store-boundary harness also passed matching-lease, mismatched-lease, stale and cancellation checks using API stubs. Real framework accounting and mounted array publication still need integration. See [the staged cursor notes](xlsx-revision-frame-pages-stage.md) and [the Store boundary notes](xlsx-store-revision-source-stage.md).

### Problems and fixes

- A stale Folder Store read after persistence could race shared Undo and Redo. The focused Store suite passed all 19 tests after the persistence fix. All four shared-history browser cases subsequently passed. See [the investigation](shared-formula-undo-investigation.md).
- The worksheet viewport could lose its scroll observer during a clipboard reopen. The renderer now rebinds it, and the targeted Transitional replay passed after the Strict replay. Independent archive checks checked the copied array formula and values 8, 10 and 12. See [the clipboard investigation](array-clipboard-browser-investigation.md).
- Shared edits invalidated admitted source closures. The changed Hub entry path requests immutable snapshots. A separately tested Office route now offers the same option for future runs. The current Office run began before that option and automatically retried after a real source drift. The retained-compiler verifier now reports the affected file and changed identity fields, and Cargo failure reporting preserves compiler messages and fallback process status or signal. The ultimate cause of the earlier native Hub termination remains unverified. See [the Hub diagnosis](HUB-XLSX-RELEASE-DIAGNOSIS.md) and [the Office retry evidence](xlsx-office-durable-publication-retry.md).
- Focused staged overlap and original-source work now covers smaller cancellation and storage boundaries. Production array creation still needs the actual Store issuer, funded storage and retirement, retained diff and publication connected together. The scalar smoke exercises a different operation. See [the remaining seam](xlsx-array-production-cancellation-seam.md).

### Forecast and resource use

The next expected result is the Office publication receipt followed by its consolidated Chromium replay. The guest has already staged, so that replay can follow in the same run if capture and memory admission succeed. A fresh guest build has previously taken about 40 minutes. A 15 to 30 minute planning window for receipt and replay assumes this staged guest reaches publication, the runner receives its Chromium reservation, and no new failure demands a rebuild. The authenticated Hub run was still behind its single graph-slice worker, and the native operation-progress regression was waiting for a compiler memory grant. Neither has a dependable finish time. Overall XLSX acceptance also depends on the production-mounted array cancellation integration, so there is no verified end date.

The current machine has 10 logical CPUs and 16 GiB RAM. Samples show load near seven, about 2.9 GiB swap in use and about 34 GB disk free. The Office run averaged about 49 percent CPU through staging. The native run recently requested just 68 MB beyond its existing grant and the scheduler reported a capacity deficit. The local CPU is only partly occupied while work waits on memory and serialized graph planning. Three managed runs are in flight. Two execution agents and one read-only audit agent have received follow-up work for all three available worker slots. The fleet contributed real compiler work and cache hits to the mounted smoke. The latest local Office staging sample reported no active fleet compilers. Parallel lightweight implementation and verification can proceed while the managed runs hold their existing reservations.

### Development speed priorities

1. **Resolve the requested owner from a sealed, incremental index.** Persist owner declarations and exact prerequisite producers by digest. Serve independent graph slices concurrently within separate capacity budgets. Measure time to first executable phase and time waiting for the slice worker.
2. **Make immutable closures and real stage receipts normal.** Select the exact consumed source, generators, tools and prerequisite outputs at dispatch. Share the same digest across local and fleet execution. Publish separate attestations for compile, component binding, transpile and browser replay so a browser-only change can reuse a verified guest. Measure drift-driven recompiles and successful stage restores.
3. **Schedule expensive phases by measured peak memory.** Reserve each owned process tree once and release reservations at phase boundaries. Route guest final links and browser runs to workers that fit their measured peaks. Surface those predictions and placement decisions in fleet status. Compare useful CPU, queue time, memory holds and swap before increasing concurrency.
4. **Add a normal-path mounted contract runner for each artifact.** Run it against a known publication with neutral fixtures, real Store authority and independent workbook comparison. Assert edit, cancellation, save, reopen and history in isolated cases. The native scalar smoke and focused browser replays show where to split first.
5. **Make the terminal cause queryable.** Preserve the decisive compiler, admission, source, application or publication event with the run ID and durable log identity. Expose active phases and elapsed time independently of raw logs. This would let agents choose between waiting, fixing source, and rerunning a stage without scanning multi-megabyte logs.

## Office publication completed after the checkpoint

The managed Office iteration exited its publication phase successfully. The verification wrapper recorded core digest `b7f82b15ca1a496140476b62c1207ca53fea49f4613a72ab55ff271905d5a338` and confirmed source coverage. The consolidated Chromium replay is still in flight. Its terminal report is required for the browser gate.

## December 2 checkpoint after worksheet cursor ownership verification

### Progress and forecast

- The real mounted Store scalar edit, history settlement, save and independent Calamine reopen passed on a sealed revision. The registered worksheet cursor run passed 26 tests. A broader earlier native run passed 63 tests across seven targets. These counts describe separate source snapshots and can overlap.
- An Office guest was published with a durable transpile receipt. All 21 distinct Strict and Transitional Chromium journeys have passing evidence across the original suite and targeted reruns on that guest. The full run initially passed 18 of 21. The subsequent frontend revision passed five targeted cases, including all three failures. The same 21 cases still need one consolidated run on the final candidate.
- The production retained array worker is still being assembled. The commands package contains paid typed input and incremental validation, Store read capture, original worksheet lookup and boxed cursor birth and retirement. Both worksheet and shared-string revision frontiers are present. The focused cursor test compiles the live cursor adapter and actual native storage primitive with a shaped host. Both laws passed. They exercised each allocation, seed and publication cancellation cut, refusal of a one-byte-short grant, exact original pointer, weak-binding release and preserved backing after receipt refusal. The mounted test source uses the real typed input, lookup and cursor lifecycle, with fixture-funded scratch and control. A fresh native run is needed for those additions.
- The factory for each profile still needs to select the retained array worker. Its acceptance chain is paid scratch and control, revision worker settlement, overlap and recalculation, atomic Store publication, and complete retirement under cancellation. Then the registered operation must pass normal-path mounted cancellation, recovery, save and reopen against an independent workbook reader. The exact mounted scalar success does not exercise this route.
- The current locked Base, commands and I/O native run reached the compiler approximately 30 minutes into the invocation. Its seal predates the latest cursor and worker changes. The authenticated Hub matrix was still active after more than three hours with no matrix receipt. Earlier diagnostics showed a serialized graph-slice worker and real memory-admission contention, whose direct relationship to the entire Hub delay remains unverified. These are the next managed results. Plan for integration, an additional native verification, and a final browser replay after them. Similar builds have taken roughly 39 minutes for the Office guest and 100 minutes for the mounted native run. Those are historical run durations. A same-day finish or a specific completion time is unsupported while the live factory integration and Hub gate remain open.

### Problems and fixes

- Shared edits invalidated admitted source closures. The Hub entry now requests an immutable snapshot. The build wrapper preserves the compiler error or exit signal and the exact changed source path for drift diagnosis.
- The Base package exceeded its 32-file cap, stopping the build before Cargo compiled XLSX. The I/O and command packages now own independent source closures. The locked test is through source admission and compiling. The inference test closure reached 3,995 of 4,000 active lines. Splitting scratch growth into its own local owner lowered that count to 3,796. The isolated scratch laws passed and all eight consuming lockfiles parse with the new edge. The live dispatcher is underway and the split needs a current managed compile.
- A cancellation UI test tried to unwrap a value whose error lacked Rust Debug. The fixture now handles that failure explicitly. The current native run contains the correction.
- A stale catalog read could follow acknowledged persistence, and one clipboard case lost the worksheet scroll observer after reopen. The catalog now waits for exact verified readback, and the renderer rebinds its observer. Targeted Chromium replay passed. Replay attempts now hold private copies of input workbooks and their own logs after an earlier cleanup interrupted a consolidated run.
- Scratch growth, source leases and cursor ownership can otherwise overrun the smallest host grant or strand an allocation. Current isolated laws preserve original backing on refusal and prove paid early retirement. The remaining production risk is the funded handoff between those pieces, including revision poll returns that can request up to three retained items.

### Resource use

The coordinator dispatched two implementation agents for funded scratch and poll control and one read-only agent for the crate limits, integration and speed audit. This uses all three available worker slots when independent work is available. The read-only audit finished during this checkpoint. The managed fleet previously supplied 114 actual compiler executions and 196 cache hits for the mounted native run. That establishes working fleet contribution on that run. It does not report current fleet-wide utilization.

A local sample on the 10-core, 16 GiB host showed roughly 77 percent non-idle CPU, load around 12, 15 GiB memory in use, 2.7 GiB swap in use and 41 GiB disk available. The samples are instantaneous. Work is advancing in small local tests while the native and authenticated Hub jobs consume their managed capacity. The latest fleet queue snapshot showed five active local grants and 736 MB spare above the 2,048 MB safety floor. The graph builder had reached its displayed expansion count but remained active, and no Hub matrix receipt had been emitted. Additional large builds against the same dependency tree would compete for memory and graph planning. Use idle capacity for lightweight independent editing, laws and review.

### Long-term changes, in order

1. **Resolve exact targets from an incremental sealed owner index.** Persist owner and producer edges keyed by content. Serve narrow graph slices concurrently within separate capacity budgets. Preserve complete registration and dependency checks for the selected closure. The Hub request demonstrates why this precedes compiler optimization. Track time to first executable phase, slice cache hit rate and per-request queue delay.
2. **Make stage outputs independently restorable.** Retain immutable sources, exact generator and tool identities, and verified output receipts for native compilation, guest compilation, component binding, transpile, and acceptance replay. A frontend-only change should replay its cases against a verified guest, with inputs and logs owned by that attempt. Separate source invalidation, reservation time, compiler time and replay time in measurements.
3. **Schedule the fleet by measured phase capacity and actual producer ownership.** Record peak process-tree memory, CPU demand and disk I/O. Assign large links, planner loads and Chromium runs to qualified hosts. Coalesce equal digest requests, share their outputs, and reserve each process tree once. Publish placement, wait reasons and useful work separately. The Office run’s 429 compiled and 1,004 reused units and the mounted run’s fleet counts establish reuse opportunities. They do not measure a paired speedup.
4. **Give each artifact one mounted contract exercised by every profile.** Define schema-first cases for load, edit, cancel, undo and redo, save, reopen and independent document comparison. Run focused contracts on sealed artifacts during development and the full profile matrix on candidates. Provide a host-owned retained-operation harness for one-item grants, partial settlement, exact owner return, deterministic cancellation and reclamation. Product agents should write artifact laws against that harness instead of reconstructing each ownership protocol.
5. **Make a run's decisive event durable and queryable.** Return the run ID, source identity, current owner and phase, last meaningful progress, resource wait reason and terminal cause as structured status. Use that status to distinguish retryable source drift, capacity wait, test failure and worker failure without rescanning large logs or duplicating in-flight commands.

Details and source limits are recorded in [the native verification](xlsx-native-current-verification.md), [the worksheet lifecycle evidence](xlsx-worksheet-retained-revision-live.md), [the revision integration report](xlsx-live-revision-execution.md), [the mounted Store proof](xlsx-mounted-store-live-result.md), [the catalog readback audit](xlsx-marketplace-save-readback-audit.md), and [the Hub queue audit](xlsx-hub-live-queue-audit.md).

## December 2 status at 21:51 CET

### Verified progress and what remains

- The previously sealed mounted Store smoke edited cell A1 on the last sheet of a 64-sheet workbook, recorded one history entry, saved the workbook and reopened it. Calamine independently read the value 42. A separate sealed run passed 26 worksheet tests. An earlier, broader run passed 63 native tests across seven targets. The counts come from separate snapshots and may overlap.
- The Office guest published with a durable receipt. Each of the 21 Strict and Transitional Chromium journeys has passing evidence across the original suite and targeted reruns. The initial full run passed 18 of 21. The subsequent revision passed five targeted cases, including all three failures. The current candidate still needs a single complete replay. The authenticated Hub matrix also needs a terminal result with a durable receipt.
- For retained array creation, the original-source worksheet traversal, paid cursor lifetime, preview handoff, incremental numeric parser storage and ordered mutation page producer exist in source. Focused harnesses passed cancellation, exact capacity and pointer-identity laws. The seven-test page harness used actual Store page and footprint primitives with a simulated host. The five-test input harness and parser storage harness also used simulated host interfaces. The mounted array cancellation/identical-retry regression is authored and awaits the production path.
- The real Store refuses paged batches without a typed preparation factory. XLSX currently supplies none. The next production work is a funded calculation and reversible diff implementation, a typed preparation and retirement factory, and registration of the worker for the three XLSX profiles. A final run must prove cancel, identical retry, one history entry, correct cached values, save and independent reopen through the registered editor.

### Problems encountered and fixes

- The most recent completed native build exposed two test compilation failures. The mounted test referenced the wrong copied-byte variable and imported a private test module. Both were corrected in source. The current sealed run includes those corrections and the worksheet-source split. Its source seal predates later parser storage and vocabulary changes, so another run is required for those changes.
- The shared Base owner hit its file limit and the inference owner approached its active-line limit. I/O, commands, worksheet-source and scratch growth now have narrower owned closures. The scoped lockfiles and focused laws were checked. The current managed run is the next compile check on a subset of those changes.
- Earlier browser failures involved a stale catalog read after save and a worksheet scroll observer lost on reopen. The fixes wait for exact persisted readback and rebind the observer. The targeted replays passed.
- Shared edits invalidated some early build inputs. Current native work uses a sealed source closure. Build diagnostics now preserve compiler failure details and changed source identity fields. An earlier Hub attempt exited without a recoverable decisive event after its active log path was removed. Its cause is still unknown.

### Forecast

The next checkpoint is the native run on seal `f5887c47e6f4`. Its last log moved beyond the bounded shared edit-health wait to source serving and workspace entry. The run is active and waiting for memory or shared workspace capacity. It can provide compile and focused test feedback as soon as those phases clear. Treat the next few hours as an observation window. The previous mounted native pass took about 100 minutes, and a previous Office guest build took about 40 minutes. Neither duration includes all current queue and integration risks.

End-to-end acceptance still spans multiple implementation and verification cycles. Budget multiple working days as a low-confidence planning estimate, contingent on the retained diff, Store factory and cross-profile verification. The first useful date revision follows a passing registered native array operation. A repository-wide all-features forecast requires the remaining artifact gates and their dependencies.

### Resource use

All three worker slots are assigned. Two implementation agents are working on paid evaluator and overlap-storage stages. One read-only agent is tracing the typed Store factory contract. The coordinator is handling publication and managed verification. The previous sealed native smoke recorded 114 fleet compiles and 196 fleet cache hits. Current fleet-wide utilization is unknown.

The local machine has 10 logical CPUs and 16 GiB RAM. The 21:51 sample showed load 8.45, 1.9 GiB swap in use and 38 GiB free disk space. The native scheduler reported four active reservations and a memory deficit above its 2 GiB floor. Additional heavy builds would compete for the same memory and graph capacity, so independent work is proceeding through source integration and lightweight laws while the managed job holds its place. The point sample establishes contention and available disk, with no evidence of fully occupied CPUs or a reason to clear shared files.

### Highest-leverage development improvements

1. **Serve exact target closures from an incremental owner index.** Cache owner and producer edges by digest. Allow concurrent narrow reads against sealed indexes. Track time to first useful work, queue wait and slice cache hits.
2. **Publish independently restorable stage receipts.** Key source snapshots, generated inputs, compiler units, guest components, transpile outputs and replays by their actual dependencies. Give each run immutable test inputs and a durable decisive event. Measure rework caused by drift and the proportion of targeted replays that can reuse a prior artifact.
3. **Place work by phase resource measurements.** Record peak process-tree memory, CPU and I/O by stage, coalesce equivalent jobs and release reservations as phases finish. Route heavy links to workers with measured headroom. Report actual fleet work separately from reservation, reuse and local execution.
4. **Build a shared mounted artifact contract.** Let each profile exercise normal authority for load, edit, cancel, undo, redo, save and reopen from schema-first fixtures with independent readers. Give retained operations one reusable harness for exact grants, partial-work receipts, stale sources and cancellation. This removes repeated harness work while keeping one full route as the release gate.
5. **Expose structured execution state to agents.** A stable run ID should identify immutable inputs, current phase, wait reason, last useful progress, and terminal cause. Agent handoffs should point to the owning source, current evidence and the next unresolved contract. This reduces duplicate runs and broad rescans.

## December 3 status

### Progress and fixes

- The retained worksheet path now validates the exact authored worksheet part and XML identity, stages an indexed insertion, swaps the owned snapshot children, and hands the displaced children back for paid retirement. Focused sparse undo and close-handback laws passed, including original Post refusal.
- Store now supports a distinct paid commit acknowledgement and keeps the original action and refused Post in the original receiving frame. An older native suite passed the new refused-Post preservation cases and exposed a separate unwind failure. An RAII guard now preserves the producer action across callback panic. Focused unwind and scheduling checks passed. The native regression still needs a fresh seal containing the guard.
- Independent OpenPyXL checks covered structured and external references and empty formula caches. A separate five-case differential check reproduced and verified the fix for an empty numeric cell that previously rejected the workbook. Numeric zero remains zero. Both fixes have native regression cases newer than the running seal. The closure containing the inference tests is at 3,982 of 4,000 active lines. The model closure is at 3,947 of 4,000.
- The generic shared semantic codec owner is now used by IDML. The existing IDML issuer test now also compares the codec reservation with the explicit zero-child quote. All three touched package scopes passed the repository limits check. The change needs a native compile and is not included in the running XLSX seal.

### Forecast and remaining risks

- The fresh mounted seal `0cdde0cc07b1` passed source admission after the XLSX model closure was reduced to 31 files. As of the latest sample it was still compiling after about 25 minutes and had reached the XLSX dependency stack. No test result had been emitted. It measures the code at that seal.
- The next implementation milestone is a source-bound XLSX clone-capture receiver that preserves native acknowledgements, failures and producer custody through cancellation. The retained diff and mutation must then use it and register the semantic factory for Base, Strict and Transitional. The initial receiver now owns the capture producer and authenticated completion marker in live source. Its compile and behavior checks remain underway. A fresh mounted test must exercise that path through edit, cancellation, recovery, save and independent reopen. Previous mounted passes prove earlier routes. The full XLSX gate and the broader all-feature goal remain open.
- Expect compiler or test feedback on the current seal before end-to-end acceptance. Implementation plus fresh native and browser gates remain on the critical path. Multiple working days remain a low-confidence XLSX planning estimate. A repository-wide date needs terminal evidence and an inventory of the remaining artifact gates.

### Resource use

The coordinator dispatched all three available worker slots. A Terra High worker owns native capture, a second Terra High worker owns independent XLSX reader compatibility, and a Terra Low worker is auditing build performance. The prior Terra Low registration audit completed. A point sample from the 16 GiB host reported about 4.4 GiB available, about 2.1 GiB swap, load 4.82, five live grants and one waiter. Reservations left the scheduler about 2.1 GiB short of its spare-capacity target. One managed heavy XLSX build is active here while the other threads advance source inspection and targeted tests. Previous fleet compiler counts are recorded above. Current fleet-wide CPU and memory saturation is unverified.

### Long-term changes

1. **Keep exact graph queries and test launches incremental.** Persist owner and producer edges by digest. Give narrow queries distinct admission so they can serve a focused edit while a global graph request expands. Measure p50 and p95 time to first useful work.
2. **Use one mounted conformance contract with independent workbook readers.** Expose round-trip, recovery and cancellation vectors for every profile. Provide a host-owned law suite for receipts, alias custody, exact grants and paid cleanup. The localized laws in this task are fast, but only mounted tests can prove the normal registrations.
3. **Coalesce identical sealed work and report reservation separately from execution.** Reuse exact compiler and guest receipts, make stage output independently restorable, and put the run's source hash, stage, last progress, capacity wait and terminal cause behind a durable ID. Use actual process-tree memory to size and release stage reservations.

The performance audit found no waiting repository leases or deadlocks in its sample. The graph planner itself held about 2.7 GiB while a Cargo reservation waited. Older ticket evidence records a broad 176,552-file capture in roughly 26 seconds and a separate graph expansion still in progress at 576 of 621 after roughly nine hours. These measurements describe different phases. Use matched cold and warm runs to measure the benefit of changing either phase.

## December 3 update after native allocation-unwind

### Progress and fixes

- Managed native run `f2b22408e338` passed all four allocation-unwind tests. It compiled the new recipient package, the native decoding library and the effect bank. Keeping the lower-level recipient cursor in its own package and registering the public unwind cases in the existing companion resolved the source-size admission failure.
- The previous central XLSX run compiled 587 units and reused 108 local units. Six nonempty cases reached the preflight turn limit. The empty case exposed a fixture that omitted the authenticated Post witness. The revised fixture passes through that witness, and the standalone native Post handback test passed.
- Current worksheet code preserves a failed metadata outcome during cancellation and retires its original paid construction. It handles a refused payout grant using the original reservations and returns a refused payout Post through the original metadata retry owner. The focused harness passed the grant and Post paths, including recovery of the original worksheet clone. These changes still need mounted native verification.
- The physical worksheet foundation now owns the sparse diff source. The worksheet-edit crate is at 251,179 of 262,144 source bytes. The earlier mounted seal crossed that ceiling. The new mounted seal cleared admission.

### Forecast and remaining risks

- Central seal `1002baf8d8be` and mounted replacement seal `3fb2a3f3bf35` were still active at the latest sample. The central run resumed compiling after cache waits and then reported a temporary host memory admission hold around 21 minutes into Cargo. It had no test output. The mounted run passed deflate-schema and compiled the actual XLSX base model. The XLSX inferences were compiling in its latest update. Both seals predate the latest refusal fixes.
- The next milestone is a terminal result from both runs, followed by one fresh native central run containing the refusal and cleanup changes. The final XLSX gate still needs mounted load, edit, undo, redo, save and independent reopen for the supported profiles. Repeated payout refusal and interrupted Effect and Work boundaries still need verification. The current runs could yield useful results today, but current evidence does not support a reliable completion date for XLSX or a date for the broader goal.
- The older central failure can provide a useful diagnosis even if this seal fails. Its actual receiving-outcome transfer needs 8,848 bytes. The current source gives that atomic transfer its original physical copy grant. The 4,096-byte body still governs the incremental poll. The old failure alone cannot establish that this difference caused all six stalls.

### Resource use

The coordinator used all three worker slots during this update. The High worker on mounted replacement is still monitoring it. The second High worker passed allocation-unwind and measured the retained replication native test closure at 357,219 bytes, 95,075 above the limit. The closure needs a production boundary split and a migration of test fixtures to the current reply protocol. The Low worker completed the Post failure injection and build feedback audit. The latest host sample showed 4,445 MB available on a 16,384 MB machine, 1,341 MB of scheduler spare capacity, 1,075 MB swap, load 3.16, five grants and zero waiters. The repository reported no wait-for cycles. The two heavy XLSX runs share build state, making focused checks and source work the higher-value use of the remaining headroom. There is no fleet-wide saturation measurement. Nine reported Fonts/CPU lease-order events are historical. The current sample also showed a separate bounded optional-graph collector lease refusal.

### Long-term development speed

1. **Make exact target selection incremental through native launch.** Persist owner and producer edges and immutable inputs by digest. Narrow source capture, admission and test planning to the selected target. Use paired cold and warm runs to measure planning, admission, compile, link and execution separately.
2. **Share compile and verification results across equivalent runs.** Coalesce requests by source, target, toolchain and configuration. Let independent stages restore their own cached receipts. Record remote execution, cache reuse, reservations and local work separately. The previous central run built 587 units and reported zero remote hits.
3. **Mount small native contract crates below source ceilings.** Keep paid Work, grant and Post refusal, original custody and interruption laws in owning layers. Reuse typed fixtures across formats and keep the mounted route as the final gate. This would make individual lifecycle regressions executable without compiling the entire artifact feature graph for every edit.
4. **Give each run a durable ID and meaningful progress.** Report the current unit, phase duration, lease or admission reason, last completed work, exact source seal and terminal cause. The central run currently emits elapsed-time heartbeats while the actionable phase is hard to distinguish. Carry that same state into agent handoffs and drive admission from measured process-tree memory. Detect repeated test turns without measured progress and print the phase, demand, grant and receipt status before the 200,000-turn fixture cap.

### Native verification follow-up

Mounted replacement seal `3fb2a3f3bf35` terminated with managed execution cancellation after compiling 586 units. No test ran. Central seal `1002baf8d8be` remained live and resumed compilation while the broker worked through several memory-grant increases. The new central Post-refusal case is beyond that seal. It binds the completion grant to the physical receipt by action identity and checks the exact original worksheet metadata retry quote before closing. Its source passed the Rust parser and repository limits.

## December 3 central native result

### Progress and fixes

- Central native seal `1002baf8d8be` ran all eight tests. Empty diff commit and cancellation with a pending preflight passed. The six edit cases all stalled at the same indexed insertion birth. Its full Source quote is 4,345 bytes and three Work units. The fixture supplied that physical quote, but two XLSX body checks compared it to the incremental 4,096-byte body. A no-link check with the actual cached Rust metadata confirmed the quote's platform-specific size. The live indexed route now admits the full physical quote and Work without using the body as a cap. The traversal routes still select their incremental work with the caller's body. A new native run must verify the live fix.
- Focused tests passed for repeated payout grant refusal, receipt refusal after completed release, and payout Work refusal after accepted physical receipt. The latest Work test preserved both independently refused callbacks while returning the original unpublished clone. Native coverage is pending for these changes.
- Mounted continuation seal `2a83143f6af4` reached worksheet compilation and failed because the receiving-frame dependency lacked two methods that the pinned source itself contained. No mounted test executed. The agent is tracing synthetic package source selection and reuse keys. An earlier mounted seal ended in cancellation after the replacement revision library compiled.

### Forecast and risks

The next result is a fresh central native seal that passes the previously stalled handoff and reports the next actual commit or worksheet result. The immediate prerequisite is establishing that the managed test consumes the intended receiving-frame source. That will also determine whether the mounted run can use the completed build artifacts. The last central gate spent roughly 50 minutes building and about three seconds running tests. A new result could arrive after another build cycle once source selection is resolved. There is no reliable end-to-end date yet. XLSX still needs the mounted edit and save route, undo/redo and independent reopen for the supported profiles. The broader repository goal remains open.

### Resources

Three workers supported the diagnosis in parallel with coordination. One measured the exact Rust quote, one traced both body guards and the accepted Work proof, and one investigated mounted package selection. The completed central run planned 781 units, reused 193 locally, compiled 563 locally and offloaded 25. The latest host sample showed 4,987 MB available out of 16,384 MB, 2,896 MB scheduler spare, 1,417 MB swap, load 4.14, three grants and zero waiters. The repository reported no wait-for cycles. Fleet-wide CPU and memory utilization is unverified. A new heavyweight build should start with the correct source selection so the available headroom produces usable evidence.

### Long-term changes

1. **Separate traversal quotas from native physical grants in the contracts.** Give the body limit and exact physical quote distinct types or entry points. Add a reusable law that varies body, physical grant and Work independently. Include the selected owner and measured progress in stall diagnostics.
2. **Make source provenance part of every native unit receipt.** Key package and unit reuse on the actual source tree, overlay and dependency artifacts passed to the compiler. Compare compiler-visible source digests with the requested seal before expensive analysis or linking. Report the first divergent file and owner when they differ.
3. **Run lifecycle laws close to their owners.** Keep authored fixtures, reply-driven Source tests and independent readers reusable across artifact types. Run small laws during edits. Use current-source central, mounted and independent reopen gates for acceptance.
4. **Report progress and reuse by phase.** Persist source admission, held leases, compile units, cache hits, local work, offload and test status behind one durable run ID. Coalesce identical requests and place expensive units using measured host and worker headroom.

## December 3 capture drain and editor routing

### Progress

- The native construction payout suite passed all three tests on seal `cc9710eaeb57`. It covers retaining completion identity across repeated grant refusal, direct proof and undergrant, and interrupted payout. The source changed during the run, so the receipt applies to that snapshot.
- The previous central XLSX run passed empty commit and pending-preflight cancellation. It got through the indexed construction grant that had stalled the edits and exposed a second bug: the parser still owned its Source cursor and alias when indexed insertion requested the captured output. The live path now schedules a typed capture drain with the original close loan and retains its exact reply route. Focused selector, sparse-plan and receipt checks passed. The central native run on seal `0e0ba1ada2ac` is compiling this path. Later capture-start quota and applied-release receipt fixes still need native coverage.
- The mounted scalar run on seal `b2f4ecc529f8` is compiling. The test checks a 64-sheet package through edit, undo and redo with independent Calamine reopen, and compares untouched ZIP members byte for byte. The independent XlsxWriter and OpenPyXL fixture check passed.
- A source audit found that all three installed XLSX profiles construct cold-replay Store owners. The canonical mutation still needs a retained dispatcher, real preparation for non-scalar operations, and a shared semantic factory for both publication and replay before mounted success can verify the repaired retained path.

### Forecast

The mounted run is further through compilation than the central run. Compilation counts measure work reached, and the remaining heavy units and link can dominate wall time. The next estimates can be anchored after the mounted run links and the central path returns its first result. The prior full native build took about 50 minutes, with a much shorter test phase. A reliable delivery time for all three mounted profiles depends on the dispatcher and factory work. Acceptance requires edit, undo, redo, save, independent reopen and replay through the installed semantic path, including a non-scalar operation.

### Resource use

All four local agent slots are active, with two native lanes and focused tests and audits alongside them. The host exposes ten logical CPUs and had load 5.56 and 39.8 GiB free disk at sampling. CPU and memory are not proven saturated, and fleet utilization remains unverified. Run placement should be driven by dependency readiness and memory grants, since duplicate clean builds spend disk and compiler memory without shortening the same critical path.

### Development speed priorities

1. Give each artifact a schema-driven lifecycle contract shared across profiles. Verify that installed editor and codec declarations select the same publication and replay factory, then test scalar and structural edits through the real routes. This catches registration gaps before a long mounted compile.
2. Run focused, stateful ownership-protocol tests under the native compiler and share an independent workbook oracle. Include staged progress, refusal, retry, cancellation and close. Reserve expensive mounted gates for representative route acceptance.
3. Stabilize unit reuse across workers with content-addressed dependency closure and explicit toolchain and feature identity. Give each run a durable snapshot receipt and surface the first unexpected reuse miss, admission wait or input mismatch.
4. Schedule by measured CPU, memory, I/O and link pressure, prioritizing units on the critical path. Coalesce identical requests and visibly track cache hits, offloads and executed tests. Use recent phase durations for time estimates.

### Additional focused verification

The capture drain test now drives the actual adapter, routing macro and Flight guard. It rejects changed body, Work bound, loan presence, invocation identity and callback mode while preserving the original pending action, then completes the matching recovery. The sparse plan test also runs its prior scenarios using the relocated framework routing macro through the current crate-root export. Both tests compile the extracted actual Rust implementation. Recipient and grant objects for these tests are shaped, so results do not replace the live central native run.

### Mounted compile result and formula fix

Mounted seal `b2f4ecc529f8` exited 101 during worksheet compilation after 590 compile announcements. Its worksheet called `restage_refused_payout`, while the sealed framework exported `restamp_refused_payout`. The current worksheet uses `restamp_refused_payout`, and the central seal includes that fix. The mounted run executed zero tests. A fresh mounted gate is being prepared with current provenance.

The defined-name reader previously omitted CDATA. An OpenPyXL fixture and a focused test of the actual XLSX projection reproduced truncated formula text and passed after the parser included CDATA nodes. The failure and correction are recorded in `xlsx-defined-name-cdata.md`. The installed retained-path design and its remaining non-worksheet work are recorded in `xlsx-nonworksheet-retained-diff-design.md`.

### Current mounted restart and measured capacity

The mounted retry is running on a fresh lane with unit cache disabled. It uses the current `restamp_refused_payout` source. The unused prior attempt illustrates the cost of verifying pinned API provenance only when compilation reaches the dependent crate.

The host had 5,117 MB free out of 16,384 MB with normal pressure and 1,345 MB swap. The measured Cargo compiler held 534 of its 535 MB unit budget while 13 units requiring 256–282 MB waited. The recorded fabric sample had 41 suspensions, 52 resumes and one cancellation. This points to testing adaptive broker headroom and backfill against real per-unit limits before increasing worker count. An older run scanned 177,463 files in 14.16 seconds to copy five changes. An authenticated incremental manifest could eliminate most unchanged-file work. The cache-status command did not return usable numbers on this launcher. Details and sample scope are in `repo-capacity-speed-observation.md`.

### Next checkpoint estimate

Recent uncached attempts took roughly 20–50 minutes to produce a compiler or test result. Use that as a planning range from the mounted restart under comparable admission and memory conditions. It is an estimate for the next native checkpoint and can shift with lease waits or links. Full XLSX completion has no reliable ETA until the semantic factory can handle the non-scalar routes and the installed profile gates have executed.

### Profile XML snapshot and current runs

Strict and Transitional seal `2c220db5a4c8` exited 101 during XML compilation with the same missing schema-leaf import as the earlier central attempt. It ran zero profile tests. Live XML defines the constant locally and all five included leaves are present. The profile retry started from a fresh snapshot with cache reuse. Central worksheet seal `27904ea4a357` and Store cancellation seal `f07e1e3778f0` remain live. Both older seals predate the final tracked content-type move work and newer fixture assertions.


# XLSX Progress and Development Speed

**Checkpoint.** December 3, 2026, 15:53 CET.

## Progress

- The mounted Base scalar/history smoke test passed on source seal `43e7cd036c62`. It covered six scalar and row scenarios, undo and redo, values reopened with Calamine, and untouched ZIP entries. This establishes that path on the tested seal. The installed Base, Strict, and Transitional adapters still use the cold-replay owner factory.
- Pure retained OPC content-type Move now authenticates the affected rows in the original Store Post, uses paid adjacent swaps on a private candidate, and settles the tracked original-Post receipt on recovery. Focused Rust tests passed for identity preservation, invalid original Post data, foreign receipts, denied grants, and accepted/refused recovery. The native Move regression is in source and postdates the active central seal.
- ZIP now owns the shared paid authored-row projection for Insert and Modify. Its shaped Rust audit passed after relocation, including exact source identities and copy/Work budgets. The physical owned row and reversible vector application are the next implementation steps. The removed-row retirement and the remaining semantic routes still precede switching the mounted factory.
- The ZIP codec suite is now a separate integration test target. Its manifest path resolves, and the repository limit check reported zero violations and 3,387 of 4,000 active lines for the OPC library test closure. The integration target still needs a native run.

## Problems encountered and fixes

- The first central native run had 4 passes and 10 failures. Candidate readiness tried to reuse an active Flight and nested work attempted to reserve an active parent Work control. The route now separates the capture drain steps and lets a retry settle its staged payout before reserving another action. Focused accounting tests passed. A sealed central rerun is compiling.
- Several newer native attempts stopped during compilation because the XML schema descriptor imported a symbol missing from the snapshot crate. Live XML now owns the schema-leaf descriptor. The newer central and profile runs are compiling.
- The first Store cancellation test reached fixture teardown and failed a root-uniqueness assertion. The fixture now drains the test-owned read registry, verifies the returned allocation identity, and retires the empty registry before checking root uniqueness again. The native rerun is compiling.

## Expected finish and remaining risk

| Native checkpoint | Seal | Latest observed state |
| --- | --- | --- |
| Central worksheet owner | `27904ea4a357` | 137 compile announcements, 23 minutes into the command, no result yet |
| Store cancellation | `f07e1e3778f0` | 11 compile announcements after a capacity wait, 18 minutes into the command, no result yet |
| Strict and Transitional mounted history | `119a6ae70a12` | 25 compile announcements, about 3 minutes into the command, no result yet |

The next native verdict could arrive within tens of minutes if admission stays stable. Build progress is reported as compile announcements and elapsed time because the logs have no reliable remaining-work denominator. A separate fresh seal must include the tracked Move regression and ZIP test split. Full XLSX completion has no defensible date until the retained owner routes and factory registration are in place and all three mounted profiles pass edit, undo, redo, save, and independent reopen. The broader repository goal has no verified completion estimate.

## Machine and agent use

At 15:52:53 CET, the broker reported 10 logical CPUs, 16 GiB RAM, 3,520 MiB available, 1,900 MiB swap, 6,495 MiB compressed memory, and a load average of 5.72. Four Cargo grants reserved 1,536 MiB each. A near-contemporaneous Warden sample was on hold due to compressed memory. One separate reserved command had 0 MiB observed at the sample. Its ownership and future demand are unverified. These samples indicate that launching more large native jobs would compete for memory even with CPU capacity still available.

The four agent slots were used for coordination, profile verification, candidate preparation, and an independent capacity/cache audit. The audit returned its measurements and findings. The active native gates use local repository orchestration with unit-cache reuse enabled. Current fleet hit totals are unverified.

## Long-term improvements

1. **Make real-owner tests fast to run.** Build small native targets against the real Work, Post, and Store owners and cover pending receipts, exact handback, refusal, cancellation, and recovery. Use the same language-neutral contracts in the focused gate and mounted profile lanes. Keep codec tests as distinct Cargo targets so contract work does not run into the production package closure cap.
2. **Coalesce identical sealed build work.** Key unit reuse on the exact compiler, target, flags, and transitive content. Give simultaneous central, Store, and profile runs shared receipts for matching units. Publish per-phase timing, distinct unit counts, local and fleet cache outcomes, and the dependency edge behind each invalidation. The current central seal captured 177,526 files and took 38.21 seconds to seal. Exact target-scoped immutable inputs could reduce startup work while preserving reproducibility.
3. **Report why a build is waiting.** Put scheduler phase, Warden hold and trigger, actual and peak reservation, age of idle grants, memory compression, and swap on one status surface. The audited cache-status invocation was still in source inventory after ten seconds. Serve read-only status from the sealed broker ledger so it can quickly distinguish admission, scheduler, compiler, and test delays.
4. **Give fleet runs a bounded fallback.** Use a short queue deadline and continue on the same seal with native execution and any already cached units. Instrument local and fleet paths with the same phase and cache counters so agent decisions can use measured throughput.
5. **Catch package boundaries and fixture gaps before broad builds.** Preview the closure and memory limits for the exact target, validate its member and lock edges before sealing, and run independent workbook/ZIP reader checks on a small profile matrix. Record the seal and which acceptance cases actually executed so future agents can distinguish source review, shaped checks, compilation, and mounted verification.
