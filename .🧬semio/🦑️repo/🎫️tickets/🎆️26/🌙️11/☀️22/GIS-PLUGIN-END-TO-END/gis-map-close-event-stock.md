# GIS Map Close Event Stock

The native v13 run reached 81 passes and one failure. After 30,717 active close turns and 4,096 idle turns, StoreReplacement operation 576 required 297 copy bytes while its bound Source had 267 bytes remaining. Renewing a turn restored fuel but did not reissue Source lifetime stock. Cumulative retained progress (530,612,716 copied bytes) spans multiple events and is not the remaining stock of a single event.

The fixture represents two separate instance close events: reopened instance 87 and original instance 86. Each event now settles the preceding receiving scope and issues one authored event stock; when the return Source is bound it succeeds that Source once, carrying its live claims. The existing close loop is unchanged and remains bounded by one event stock and the exact terminal-empty witness.

The Map law checks the original recipient, successor stock, zero successor spend, and conservation of all live claim and held-currency counters. The existing Source budget successor law checks refusal for overheld and failed Sources without mutation. The runtime failure predates this change; no compilation or runtime test has been run for this edit yet.

## V14 Follow-Up

The v14 native run compiled the event-boundary change and still failed after 30,790 active and 4,096 idle turns. Source copy stock had 32 bytes remaining against a 297-byte demand, at replacement operation 576 in RetiringRejectedMembers. This establishes that succession at the distinct close boundaries does not make the remaining single close fit.

The replacement candidate-content retirement path separately added its borrowed-owner reservation even when its child returned no progress. The surrounding lifecycle debits reported progress, so a denied or blocked child could repeatedly consume stock without advancing. The parallel displaced-root retirement explicitly leaves zero progress unchanged. The candidate path now follows that rule, with neutral blocked and advancing vectors. It cannot explain the v14 quote: with 64 live output slots its borrowed-owner reservation alone exceeds 297 bytes.

The close diagnostic now identifies which replacement retirement owner has priority, following the quote order and emitting only when the existing close diagnostic is requested. This is needed to distinguish the actual 297-byte sub-owner on the next captured run. The new fix and diagnostic have not yet been compiled or run.

## V15 Follow-Up

V15 compiled and reported the selected owner as active-member-open, still 297 bytes against 32 remaining. The generated GisMap member-open wrapper delegates the close and demand to InitialMemberStoreOpen. That implementation has distinct retirement owners for history receiving, hydration failures, active retirement, hydration, member, history, snapshot, and catalog; the quote alone does not distinguish them. Its child receipt is posted by receive_member_close_performed, then its outer lifecycle posts only the unposted delta.

A bounded diagnostic now forwards the actual inner owner through the member-open trait and generated enum wrappers, preserving the original retirement logic. This diagnostic is not yet compiled or run; no root cause for the V15 exhaustion is claimed.

The close law also samples its selected diagnostic and cumulative receipt every 128 turns, keeping only the beginning and count of the current contiguous owner run. A terminal failure reports that starting receipt and the final receipt, allowing repeated same-owner charges to be distinguished without per-turn output. The inner diagnostic currently names the owner; opaque retirement, generic snapshot-open and close-cursor internals are not exposed by existing interfaces.

## V16 Follow-Up

V16 samples the same member-open/snapshot-open owner 270 times while cumulative copied items rise from 101,851 to 1,824,569 and copied bytes from 22,044,756 to 531,969,284, with capacity and release unchanged. GIS Map uses the stdio member producer whose default is OriginalRecordMemberSnapshotOpen. Its inline owner wrapper forwards its child receipt and separately removes its terminal shell; no stock bump is justified.

The snapshot opener has been instrumented to report the currently selected close owner (projection, admission return, receiving, source, record, parser, snapshot, or request) through the existing bounded final diagnostic. The new diagnostic remains uncompiled and has not established which child loops.

## Snapshot Close Review

The inline owner wrapper selects one child close and forwards its receipt, then removes the empty slot on a distinct paid turn. The record snapshot closer prioritizes projection/admission, receiving, source, record, parser, snapshot, and request; each selects a retained child or a bounded one-time shell transition. Its generic retirement-poll adapter propagates pending or the child receipt without inflating copy bytes. The last 297-byte quote does not uniquely identify any of those nested owners, so changing one without V17 attribution is not justified.

The existing Drawing snapshot-open law already tests cancellation cuts under a real original Source, denied grants, heap observation, and exact terminal closure. Once the nested owner is identified, the smallest useful regression is a neutral fixture reproducing that real cut under finite Source stock, with repeated denied turns proving zero spend and unchanged custody, followed by funded turns proving the actual cursor advances and closes within a fixture-authored bound.

## V17 Follow-Up

V17 isolates the 297-byte repeated quote to snapshot-open/receiving for all 270 samples; cumulative copy and item counts grow while retained and released bytes remain fixed. NativeReceivingOriginal delegates its backing closure through NativeReceiverBackingClose. That dispatcher always pays and reports its own routing metadata and clears its selection even when the child returns zero; this is physical work and cannot be dropped from its receipt. It lends one item and the exact quoted child work and copy bytes. Whether the selected child is blocked, zero-work, or making real progress is not yet established.

Temporary bounded thread-local instrumentation now records backing code, child work zero/nonzero, and child receipt zero/nonzero by receiver-storage address without touching grants or owner layouts. For a record child returning zero after positive quoted work it identifies the selected record core branch. The nested record close plans with the effect copy grant while executing its children with the original body; a body-dependent mismatch is a candidate requiring actual evidence. Instrumentation has not yet been compiled or run and should be removed after diagnosis.

V17 sampled deltas are exactly 296 copied bytes per copied item (509,924,528 / 1,722,718). The native backing metadata is the sum of Option<Selected>, Option<RetainedCloneStep>, and Option<OriginalWorkBindingIdentity>; their source layouts suggest 216 + 40 + 40 = 296 bytes on arm64. This is a layout estimate, not a compiled measurement; the lightweight shape-matched probe is retained in the ticket, but its rustup invocation was cancelled while the host capacity governor was blocked. The remaining one-byte quote is consistent with a close flag or phase byte, but the selected record stage and actual child receipt require V18 evidence.

## V17 compiled accounting witness

The 270-sample V17 span added exactly 296 copied bytes per copied item. Reading the existing arm64 Mach-O executable found `NativeReceiverBackingCloseState::metadata` at `0x108ab37a0`. It loads immediate 296 into W8, moves it into the return register, saves and reloads the value, and returns it. This verifies the actual backing metadata cost in the executable that ran. The final 297-byte demand therefore consisted of the 296-byte dispatcher metadata and a one-byte child quote. The sampled copies match the metadata charge exactly, with no child copy bytes in that span. Child dispatch may still perform Work or change a cursor without copying, so V18 retains its separate receipt and phase observations.

The parent independently inspected the existing V17 arm64 Mach-O metadata symbol and confirmed its returned literal is 296. This exactly matches every item in the sampled slope, strongly indicating repeated backing dispatcher receipts without child copied bytes. The one-byte record phase fallback and nested child close starts are candidates; the exact denial remains unverified until V18.

## V20 and Depth Correction

V20 reports receiver/child, which was the default NativeReceiver close-stage label for a positive Work quote and zero child receipt. The GIS Drawing member uses NativeTryMappedReceiver. Its close quote forwarded the inner slot depth unchanged while its close dispatcher reduces the loan depth by one before entering that slot. Under an exact quoted grant this denies the child while the outer backing legitimately records 296 bytes of routing work. NativeMappedReceiver, the corresponding infallible wrapper, already adds the nesting level.

The fallible wrapper now adds one checked depth level to its inner close quote, retaining the exact physical receipts and refusal behavior. A neutral finite-bank regression drives a real partially received mapped child, pays close start, compares actual inner and outer quotes, and exercises denied and funded close turns through the shared receiver driver. The focused repo test captured snapshot c2007ed8ed36 and is running locally after waiting for capacity; its result is not yet known. Temporary thread-local backing telemetry has been removed.

The regression now uses an explicitly declared integration target so the crate’s pre-existing unit tests, which still reference removed fixture APIs, do not obstruct this focused law. It starts real receiving from a neutral fixture, interrupts with live child custody, pays the close-start effect and checks the quoted depth, then the shared finite-bank driver tests denied axes and exact terminal closure. The initial focused runs were cancelled while still waiting for machine memory; the corrected harness has been requeued.

The focused integration run aa335281b9c5 was admitted but Cargo estimated 24.6 GiB compiler writes while the active Map run still expected 20 GiB; it waited for image headroom and began cleaning idle caches. The focused run was cancelled to avoid a second large build competing with the Map capture. It did not compile or produce a test verdict.

## Try-Map Unit Law Port

The two pre-existing valid and refused mapping unit laws referenced removed Source capture and receiver APIs. They now use the current shared original-effect receiver driver and the same finite JSON wallet, UTF-8 test inputs, successful byte-length oracle, refusal check, and exact receiver/Source retirement. The current driver also checks denied grant axes and allocation receipts. A light JSON/input sanity check passed; no Rust compilation was started while V21 is active, so the port remains unverified.

The repaired existing unit laws remain registered by the library’s #[cfg(test)] mod tests with path 🧪️tests/🦀️.rs. Cargo.toml separately declares the depth integration target, whose wrapper includes the domain test body. This was checked by source inspection only; no build was started.

The shared fixture has an independent SQLite oracle in [try-map-close-depth-oracle.mjs](try-map-close-depth-oracle.mjs). It finds depth 2 as the smallest funded grant through the two nested close steps and compared it successfully with the neutral fixture. It models the depth relation only. The native integration test is responsible for exercising the actual receiver and accounting for its receipts.

The standalone depth integration is correctly routed by the registered Cargo test-file owner. The fleet route asks for 3,072 MiB and the worker adds a 1,024 MiB reserve, so the 3,802 MiB worker with enough disk could not accept it. Other remote-ready Mac workers in that sample had 23.66 GiB or less free, below the prior 24.6 GiB compiler write estimate. The local machine is already running Map. The generic fleet operation also caps this exact test path at 1,800 seconds, compared with up to 7,200 seconds of native Cargo preparation. I kept its local retry available until the full Map compilation releases its storage lease.

## December 3, 13:06 Berlin update

Map V21 completed one Cargo build and emitted Cargo's successful build-finished message before running all 82 assertions in that same invocation. Cargo reported 1,059 managed units, with 191 local hits and 868 local compilations. The test binary finished in 2.99 seconds. The managed result is 81 passed, one failed, bound to `83d9dd89fefc`. The final owned close settled, which allowed the fixture to report its earlier `setActiveExample` action error. The receiver reports an invalid type, field or phase after 17 copied items, 45,096 copied bytes and 44,416 retained-capacity bytes. The exact example and dispatch, settlement or load stage were collapsed into the same message in this binary. The original 56-second repeated backing close did not recur.

Two Terra High agents are tracing the Map action and its native receiver separately. A Terra Low audit found the normal test-file route runs the whole library, so filtering the three-second assertion phase would have little impact on the cold cycle. The completed V21 build has one retained image lease during both build and runtime. Hub remains pending capacity. The signed smoke is still the completion gate.

Terrain's previous 21-case native suite compiled the try-map dependency but does not directly exercise its affected wrapper. The Terrain-specific fallible receiver uses a separate implementation that already adds and spends the correct nesting depth. Current-cut native work should prioritize the failing Map path and the focused generic regression. Terrain still needs its signed smoke, and an exact-current full native Terrain result would require a rerun.
