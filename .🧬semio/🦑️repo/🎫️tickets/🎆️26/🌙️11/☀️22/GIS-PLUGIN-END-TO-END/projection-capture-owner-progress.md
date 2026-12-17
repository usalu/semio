# Projection Capture Owner Progress

The Store already captures a typed `SnapshotRead` and its `ArtifactProjectionStamp` in one `projection_event`. A focused Store law now checks the current semantic value over apply, undo, and redo, checks that equal values after undo or redo do not restore the former stamp, and checks acceptance and rejection against the current owner. This test has not yet been compiled or run.

The independently implemented Python oracle checks the shared projection-capture corpus, exact session and stamp comparisons, and 10,004 decimal generation boundaries against integer arithmetic. It passed via `repo tools exec --light python --` on 2026-12-15. It validates fixture and schema rules only; it does not exercise a live owner or inference.

The existing `OriginalSnapshotPackExport` is a bounded, cancellable canonical writer with explicit original-owner closure. GIS declares an `OriginalSnapshotPackProjection` whose paid `OrdinalMap` produces the corresponding Pack view. The missing integration is a retained owner job that captures the Store event and current `Arc` in the same owner turn, admits and advances the projection and writer through the original job context, transfers pages under explicit limits, then retires the projection, writer and read lease on completion, cancellation or error. Its result must retain the exact stamp and be checked against the same live session before publication. The runtime command dispatch and end-to-end admission are not implemented by this increment; the stale Map inference defect remains open.

## Owner admission slice

`ProjectionPackCapture` retains a typed Store projection event and gates a direct or owned native Pack view on current stamp and exact shared-root identity. It advances the authored projection with `NativeEncodeControl` and requires paid projection closure before returning the original event and read lease. A focused law covers a stale event, denied grant, current direct view and cancellation return. These changes have not been compiled or run.

The current admission uses the existing `projection_stamp()` to compare exact identities; that clones and compares owned paged history stacks synchronously. It is not bounded for arbitrary history and must be replaced with a Store-issued fixed-width authority and a paged full-stamp capture before this slice can be considered production-ready. GIS owned-projection admission and close have not been exercised. The paged writer, runtime job, wire dispatch and publication gate remain unimplemented.

## Verification attempts

The focused Store laws could not start through `repo test-rust`: the repository launcher failed on the missing `memorySwapHardV1` export from the host-capacity pressure module. A `repo cargo` attempt reached generated-source preparation but failed on the same missing export before Rust compilation. No Rust test or compile result is available.

## Fixed-Size Local Witness

The later owner slice replaces the synchronous full-stamp comparison with `ProjectionPackWitness`, a private Store-issued read lease plus generation and event-maintained content revision. Admission checks the issuer registry, exact root and current fixed-width authority; a separate current check supports eventual publication gating. The law now includes cross-Store rejection, edit and undo after capture. The full stamp is not yet materialized or copied: a bounded, cancellable history-leaf capture remains necessary. The witness is local authority, not a wire stamp, and the full no-wrap and replacement paths still need end-to-end verification. This source and its test have not been compiled.

## Retained Pack Writer Slice

`ProjectionPackJob` now drives the admitted capture and existing `OriginalSnapshotPackExport` one bounded step at a time under the caller’s original `StepContext` and native encoder work loan. It checks the Store witness before each advance and output transfer, and closes the writer and paid projection before returning the original witness. The caller owns transferred paged output and must recheck the same witness before publication. Cancellation and fault require the caller to drive the shared close path. `repo limits` passes for this source. This is not yet a registered app operation or wire route; full stamp materialization and tests for success, stale execution, cancellation, and paid closure are still required. The job source remains uncompiled because the repository’s generated-source ingress fails before Rust runs.

Witness issuance now quotes a fixed-size demand and uses `snapshot_read_original` only after a grant. `ProjectionPackJob::is_current` rechecks its retained authority after output transfer; a publisher must coordinate this with publication. These source changes remain uncompiled and the owned GIS projection and writer job have not been tested end to end.

## App Contract Frontier

`PluginApp` now declares owner-scoped submit, poll, bounded page read, cancel and acknowledgement methods with clean unavailable defaults, and a documentless-app law checks cancellation and acknowledgement refuse without reading revision. `ProjectionPackJob` now separates native projection turns from Pack writer turns so a mounted app can use its original source-encoding loan without simultaneously borrowing `StepContext`. `repo limits` passes on both source files. These are uncompiled and the law is unrun; there is no registered mounted operation, SPR command/frame codec or dispatcher, and no full stamp/page response. No guest inference is enabled by these contracts.

The runtime document operations now route submit, poll, page, cancel and acknowledgement through the exact mounted `RuntimeAppCell`; the documentless ABI law includes the runtime cancel/ack refusal. `repo limits` passes across the three touched source units. No Rust checks ran, and these routers are not wired into SPR frames or backed by a mounted job.

## Mounted Owner Constraint

The requested mounted registry is not implemented. `EnvelopeJobs` accounts fixed registry backing at original construction and participates in the close ladder and terminal predicate. A correct capture entry must retain the original source-encoding authorities, witness, native projection, Pack writer and output, then drain each on cancel, failure and shutdown. It must not publish `Ready` until the full typed history stamp is captured in bounded turns. The existing mutable paged history has no demonstrated retained cursor for that capture, and the current synchronous poll status would need a paid status receiver or separate paged stamp transfer. The app status uses opaque encoded stamp bytes at the internal boundary to avoid a synchronous full-stamp clone. Submission remains unavailable rather than emitting incomplete authority.

## Opaque Receipt Direction

The requested authority direction is a 32-byte host-issued receipt comprising a non-reused session nonce and checked session counter, bound to the mounted job’s retained Store witness. The internal App/runtime begin contract now takes that receipt, and page progress separates copy completion from the terminal page. Transport owns issuance and exact host-session matching.

A mounted registry is still not implemented. `OriginalSourceEncodingOwner` binds to an original Source across turns, whereas each incoming poll context may be distinct. Its existing `with_native_encoding` loan is a flat byte receiver with provenance accounting; GIS’s retained ordinal projection owns a box and paged index. A genuine original-source projection loan, or adaptation to the existing paid effect protocol, is needed before admitting that projection. The new receipt eliminates the need to serialize history ids, but does not resolve source custody, owned output retirement, or shutdown maintenance.

`ProjectionPackJob` now retains the host-issued 32-byte receipt and checks it against the current witness after output transfer. `OriginalSourceBinding` contains operation, generation, payload source, clock and deadline, so fresh command-poll contexts cannot resume the writer. The existing `ArtifactReservedJob` / `InteractiveJob` scheduler is the candidate for retaining that original Source, but its result paging, receipt publication and paid retirement have not been implemented.

## Retained Scheduler Preparation

The Store witness and capture expose a registry-only current check; `ProjectionPackJob` now offers retained projection and writer turns that do not borrow the mounted Store. A focused Store law checks this registry authority after edit and undo. This prepares a job to run under a preserved Source, but it does not implement `InteractiveJob`, result paging, or controlled retirement. The existing original encoding helper accounts a flat byte receiver and is not yet a demonstrated generic allocation loan for the GIS ordinal projection. No Rust compile or test has run.

The scheduler’s `ReservedJobOutcomes` commits a borrowed contiguous byte slice using `RetainedPayloadBuilder`; the writer result is `PagedBytes`. `PagedList::get_source_step` supplies a quoted bounded lookup, so an adapter can retain a small fixed buffer, fill it under those quotes, and feed the same stable buffer through `append_original` until each span is accepted. It must pay the buffer and payload pages, keep the output alive, and retire both on cancellation. That adapter and a true `InteractiveJob` still need implementation; no generic `NativeEncodeControl` allocation loan for the GIS projection was found.

## Generic Native Projection Loan

`OriginalSourceEncodingContext::with_native_projection` now lends the existing original Source encoder authorities to one projection callback. A caller-owned physical progress slot survives success, failure and unwind; the loan compares charged capacity with that receipt, checks the grant, settles progress, and preserves independent provenance/receipt refusals. The callback remains responsible for truthfully reporting its actual physical ownership; the API does not independently measure arbitrary producer allocations.

The language-neutral fixture covers successful allocation, retained allocation after failure, and a mismatched physical receipt; Rust laws also reject a foreign Source before invoking its callback. The independent Ajv oracle validated the fixture’s two expected outcomes and mismatch. `repo limits` passes. These Rust laws and the new loan have not been compiled or run because the repository build ingress remains blocked; GIS integration and the paid paged result adapter remain open.

## Paged Result Transfer Source

`ProjectionPayloadTransfer` owns the original Pack output, fills a fixed 256-byte buffer using quoted `PagedList::get_source_step` lookups, and advances a retained commit payload under original work settlement. It checks the original Source binding and stable owner location, seals the payload, and requires paid builder closure before transferring the Pack to its caller for retirement. This prerequisite is not yet attached to a GIS `InteractiveJob`; no runtime test or compile has exercised it. `repo limits` passes.

## Mounted Receipt Authority Primitive

`ProjectionReceiptAuthority` now retains a separate Store-issued witness paired at admission with the job’s independently issued witness, exact 16-byte host session and matching 32-byte receipt. Current validation checks session, receipt, Store registry, root and fixed-width frontier; returning the original witness requires a funded effect. The language-neutral five-case law covers current, session/receipt mismatch, edit and undo ABA; its independent Ajv oracle passed. The Rust law and source remain uncompiled. This is a Store primitive only: no mounted registry or atomic validation-and-publication command is wired, and host-issued session provenance must be enforced by the trusted channel.

## Mounted Slot

The mounted envelope owner now contains an inline receipt registry, and instance close requires the slot to be empty. Store admission verifies the operation's retained job capture against a separately retained current Store witness, exact session and receipt. Fixed-size paid transfers retain ownership through the authority, witness and original read; the read still needs the existing paid registry-return and retirement machinery. The slot is not installed from Begin yet: the reserved-job admission and close-drain lifecycle must be connected before enabling it. The independent receipt oracle still passes five cases; Rust compilation and a mounted lifecycle test remain outstanding.

## Mounted Close Rung

The instance close ladder now schedules the receipt slot after mounted jobs close, transfers its authority and witness in funded turns, and sends the original `SnapshotRead` through the existing typed controlled retirement. Returned Store reads remain with the existing snapshot-return pump. The terminal predicate covers each custody stage. This source has not been compiled or exercised, and the slot remains gated on a future successful reserved-job Begin; no atomic publication gate is wired.

## Two-Phase Receipt Handoff

The Store now prepares an opaque receipt while both the job and independent mounted witness are held, then can install it after the caller reports scheduler acceptance. Preparation, installation and refused-admission return each require a fixed-size grant; installation checks current Store and session again. The scheduler itself does not yet invoke these methods or prove acceptance, so Begin and inference publication remain disabled. No Rust build or lifecycle law has exercised this handoff.

## Retained Scheduler Handoff

The mounted envelope owner can now retain that preparation with its exact original Source, bind the matching `OriginalEmissionReceipt`, and install the authority after the existing reserved-mount path has published an operation. The reserved-mount receipt handoff invokes these steps only for the matching Source; denied or cancelled staged preparations enter the paid close rung. The receipt proves the operation was published on that Source, but does not encode the concrete job identity: the future producer must pass the paired job to that mount and exercise that invariant. GIS Begin, job production and the atomic publication gate remain unwired. None of these Rust changes has been compiled or run.

The preparation now owns the paired `ProjectionPackJob` itself until a funded handoff to the producer. A refused job can be returned under the same Source even after an edit and is then closed, including its original read, before the authority closes. Receipt binding requires that handoff. The scheduler adapter still has to place that exact job in its producer and settle denied ownership; neither this path nor its close turns have been compiled or exercised.

## Reserved Projection Producer

`ProjectionCaptureProducer` now implements `InteractiveJob` and `ArtifactReservedJob`: it admits the paired job together with its original native encoder authority, steps projection and Pack encoding, and copies the Pack into retained result pages. Its close sequence retains and retires the result, original Pack, job, both read owners, native failures and encoding authority. It checks its retained read at result completion and borrow. The mounted operation preserves the original producer Source across turns, but GIS Begin has not yet constructed and mounted this producer; no atomic result-publication gate exists. This Rust source is uncompiled and has no executed cancellation or scheduler law. Light syntax checking was also blocked: the pinned nightly lacks rustfmt, and the fallback repo was then refused by a newer capacity-ledger format.

The mounted preparation now builds the paired job and its original encoder into the real reserved-job wrapper with `ArtifactReservedToolJob::admit_original`; an unaccepted wrapper can return for paid close. The Store and mounted owner also expose a synchronous publication callback under the exact current witness and exclusive Store borrow. Neither API is invoked by GIS Begin or inference result publication yet, and neither has been compiled or run.

## Schema and Begin Preparation

The framework registers a `projection-capture` reserved factory with an exact schema, bounds and HostOnly lane. Three language-neutral route cases pass independent Ajv validation; a Rust law against the production selector is present but unrun. The mounted Begin preparation now carries the public operation separately from the accepted scheduler operation, creates two exact Store witnesses and the original projection producer in funded turns, and rejoins a partially handed-off encoder and job before cancellation close. Tree-sitter parsed the principal Rust sources but does not check types or behavior. The public `PluginApp` Begin now advances this preparation and deliberately remains pending at the absent scheduler mailbox; failed decoded commands drive the original Source's maintenance cleanup. No successful Begin or inference result publication exists yet.

The route output ceiling is 4 MiB, matching the retained payload ledger's 256 pages of 16 KiB; the Pack writer uses the lesser of that ceiling and the request maximum. The earlier 32 MiB figure exceeded that real ledger and has been corrected in the schema and fixture. Supporting larger Pack output requires a streamed or expanded mailbox.

A seven-case publication fake and an independent Ajv-backed oracle agree that only a funded current operation/session/receipt calls the publisher; unfunded, foreign, edited and undo-ABA cases retain the input. This is a portable model of the intended seam, not an execution of the Rust gate or scheduler. Tree-sitter currently parses six principal modified Rust sources; native type checking and lifecycle tests remain outstanding.

A standalone retained page mailbox now owns a finished job payload, checks contiguous offsets and pending receiver identity, and quotes bounded page copying and paid payload closure. The sealed builder can donate its original payload to a receiver. The scheduler has no mailbox handoff yet, and the page command's output vector still needs its own paid backing admission. These mailbox sources are grammar-parsed only.

The scheduler exposes completed payloads through a borrowed outcome. A copied-payload receiver was investigated and removed because it could exhaust the operation's ledger by duplicating the result. The builder's payload handoff reserves the additional delivered-flag copy before invoking the original transfer.

The language-neutral receiver identity corpus contains three same/changed Source and operation cases. Its independent Ajv-backed oracle passed; a Rust test now uses that corpus against the live mounted receiver's identity predicate but remains unrun. `MountedWorkerJobSession::checked_out_outcome` and `acknowledge_checked_out_outcome` expose the separate borrow and acknowledgement used by the owned handoff.

An owned handoff now passes the existing payload and ledger through the worker's checked-out authority, the erased and reserved job wrappers, and the projection producer. The authority requires a still-unacknowledged completed descriptor; the producer rechecks its retained current witness and original Source. The mounted operation holds acknowledgement until the exact accepted worker and Source hand the payload into the envelope owner, which stages it in the page mailbox and has paid close paths for the intermediate payload and mailbox. The installed receipt retains the accepted scheduler operation, public request and receipt in a separately funded fixed record. This wiring has not been type-checked or exercised by Rust. The schema-validated five-case handoff model and independent Ajv oracle pass, but do not execute the implementation. Cancellation, acknowledgement and inference publication are not connected.

The envelope owner can now borrow ready metadata and copy a page only after checking the exact request, session and receipt against its current Store witness. The original payload keeps its operation-ledger alias after handoff: worker and mailbox closure must be exercised together to prove that alias can be returned without a close deadlock. A projection-specific checked-out outcome refusal now propagates as an original turn failure instead of retrying forever; its outer failure and cleanup lifecycle remains untested. The managed focused Rust test failed before compiling: Cargo workspace discovery found `image-detach` assigned to a different workspace, and live repo promotion also reported missing build-module exports. No Rust verdict was obtained.

A cancelled checked-out projection now takes a separately funded descriptor-acknowledgement path, retaining the producer's payload for its worker close. Nine changed owner and worker sources parse with the available tree-sitter grammar; the full-operation file still hits its two pre-existing async-closure grammar failures. After the workspace membership repair and passing TOML census, the earlier focused managed Rust test was retried, but the repo MCP call timed out after 300 seconds without returning a Cargo diagnostic or verdict. The underlying run was subsequently confirmed cancelled. The old test moved with the identity law to the mounted envelope crate.

The mounted `PluginApp` now implements status and bounded page reads against the current-witness mailbox, including paid receipt and page-vector admission. Begin prepares the registered projection header and completion, donates the exact preowned job to the existing scheduler mount, and retains its accepted operation under a reserved grant. Its success response remains gated pending terminal lifecycle and publication proof. Failed Begin Source cleanup now requests cancellation of its accepted worker, drains a transferred payload or mailbox, waits while that worker remains mounted, and retains the Source record until the receipt, witness and original read have all returned. The mount's presence and transient generation futures have immediately-ready bodies, as required by the synchronous driver. The routing sources have not been type-checked or exercised. Background worker progress and retirement, cancellation and acknowledgement dispatch, and inference publication remain unverified or unavailable.

## Public Lifecycle Review

The Begin route emits `Done` only when `begin_projection_capture` returns true. The mounted implementation returns false unconditionally after the worker starts, so the public caller cannot receive Begin acceptance. The worker handoff additionally requires the scheduler turn to match Begin’s original Source; the Begin branch itself does not drive that scheduler. The public Cancel and Acknowledge methods still use the unavailable defaults. Their synchronous signatures provide no `StepContext`, while receipt, mailbox and worker ownership require paid, original-Source retirement. Consequently a boolean-only acknowledgement or returning success from Begin would leave the lifetime and cancellation obligations unproven. The exact scheduler continuation and source custody must be resolved and exercised before enabling these routes.

The exchange already has a precedent for advancing a mounted worker on the pending command’s exact Source: the original media branch calls `advance_original_media_operation_output` before returning pending. Projection Begin does not enter that branch. Adapting that mechanism could drive capture, but it does not by itself establish custody after Begin completes or pay later mailbox and receipt retirement.

## Original-Source Worker Continuation

Pending Begin now selects the accepted, started projection operation only when request, receipt and original Source match. The exchange advances that exact worker through a projection-specific host continuation that collects original ownership receipts and does not drain unrelated reserved outcomes. The scheduler prioritizes that worker over other entries on the same Source. Begin remains pending; this does not prove custody after the command finishes, public cancellation or acknowledgement, or retirement of the mailbox/worker alias.

The portable five-case identity corpus and independent Ajv schema/oracle pass; tree-sitter parses the six touched Rust units. The focused `semio-plugin-instance-docs-envelope::envelope_jobs::projection_owner_identity_tests::shared_continuation_identity_corpus` Rust test was submitted through the normal repo capacity queue and has not produced a verdict. The corpus tests the matching predicate, not a mounted host lifecycle.

The focused Rust request completed without running the test: repo Cargo rejected the installed binary as stale against the checkout tool registry (`stale-binary-contract`) while reinstall was in progress. No Rust type or behavior verdict was obtained. The continuation now takes preparation or retirement receipts only from the accepted worker on its original Source, and does not drain an unrelated interaction or reserved outcome.

For the native MCP channel, `PluginArtifactChannel.instances` retains a `GuestPollSession` per instance and its `GuestRelayWakeDriver` across `poll_turn` calls until `close_poll`. This is a candidate durable host Source owner. It remains to prove that guest subloan bindings match across command inputs and that successful Begin completion does not invoke projection cleanup before public ACK.

`OriginalCommandOrigin` retains and validates the real Source loan at the per-instance lifetime, and the command ingress resumes only under that origin; it returns the loan only during instance close. The failed decoded-command path explicitly invokes projection cleanup, while ordinary completion does not invoke that failure drain. The exact cross-input guest subloan identity and coupled worker/mailbox retirement remain to be tested before admitting a public Begin success. `repo limits` was unavailable because the installed native binary predates the command and its bootstrap reported a persistent products journal.

A focused Rust law now carries `OriginalCommandOrigin` through two source epochs, rejects a physically foreign Source with the same operation/generation, and returns the original loan on cancellation. It is grammar-parsed but unrun and does not substitute for a guest subloan or public ACK lifecycle test.

## Paid Acknowledgement Preparation

The mounted owner now admits acknowledgement only on the accepted Source after the terminal page was delivered, charges its state transition, and alternates paid mailbox and worker turns when both remain. The instance advances the exact Worker or Retiring operation, waits for its pending or detached original receipt, and returns success only after the worker is absent and every receipt, witness and read owner is empty. Page access closes when acknowledgement starts. The host can collect only that projection worker’s receipt. The public ACK route is still unavailable and Begin remains gated.

Five language-neutral interleaving cases pass the independent Ajv oracle; the corresponding Rust selector law and the mounted acknowledgement lifecycle have not run. Tree-sitter parses the changed units. The new sequence still needs type checking and an actual coupled mailbox/worker close test, including insufficient grants and cancellation.

## Public Source-Bound Commands

Begin now returns after the exact accepted scheduler operation is marked started. Each Poll drives at most one matching worker continuation on the retained Source before reporting status. ACK and Cancel use a paid pending command route: they retain the request through output and worker retirement, publish original receipts before advancing, and return Done only after all owners close. ACK requires the delivered terminal page; early or foreign ACK and invalid Cancel emit a wire Error without invoking failed-command source cleanup. Cancel records a funded intent and signals only the accepted worker lease.

The encoded cross-input exchange law now covers Begin, an early ACK refusal followed by Poll and successful ACK, then a second Begin and pending Cancel. It uses the real production exchange with a paid Source-bound fake app, including a foreign Source refusal; it does not exercise the actual mounted GIS producer or ledger. Its independently schema-validated Ajv oracle passes. Seven changed Rust units parse; Rust compilation and the law have not run because the native launcher remains under installation. The public route is implemented but end-to-end success and coupled mailbox/worker retirement remain unproven.

The cross-input law also sends an ACK for a foreign operation before Poll; both refused ACKs are followed by successful Poll and ACK. The schema and fixture now reside beside the projection job declaration to keep paths within the repository limit.

## Native Owner Compile Audit

The live replica was missing projection module registrations and portions of the original worker handoff. Restored the declaration modules and versioned contract, Store engine projection module and Store facade exports, original reserved capture advance and receipt binding, completed-payload handoff through the held worker, and the Source-bound native projection encoding loan. The encoder law uses `projection-loan.json` with an independent Ajv oracle and covers partial receipt and funding mismatch; the native Rust law remains uncompiled. The nested `FnOnce` and mutable progress-slot reborrow across `with_loan` and `catch_unwind` still needs the actual compiler. Native effect allocations rely on the producer’s physical receipt; mismatch is conservatively charged and rejected. These repairs and the real guest lifecycle law have no native execution verdict while the coordinated launcher build is active.

The lightweight projection loan oracle was rerun after these registrations and validated two outcomes plus one receipt mismatch; the independent handoff oracle validated five custody cases. These are portable corpus checks, not Rust compilation or mounted execution.
