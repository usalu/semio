# Retained media page checkpoint

The mounted MembersCtx export_media converts every completed retained result using into_batch_media, which drains the output and allocates a contiguous UTF-8 string in one call. This is not a suitable intrinsic byte path and is not changed here.

The declaration crate now contains OriginalMediaCursor, a bounded checkpoint that borrows the exact sealed result and the exact OriginalCallerSourceLoan for its lifetime. Each step validates the bound Source, reuses with_original_page_at, lends at most one undrained page, charges checkpoint progress, checks exact terminal extent, and advances only when a caller accepts the complete page. The caller must pay its own copy. The cursor holds no independent heap owner and cannot outlive or retire either borrowed owner. This is a traversal seam, not a contiguous assembler or a production activation.

The neutral fixture covers empty and multipage output; the Rust test authors same-Source traversal, foreign Source refusal, denied and declined retries, and paid loan retirement. Ajv plus Node Buffer independently checked the fixture in run 20270101T114851407Z-97295-sm9d3n. The Rust test has not been compiled or run while the active native build is running.

To mount it, the export operation must persist the actual result and Source loan together with a separately paid output owner, preserve a retry-safe checkpoint across turns without a self-referential borrow, and close both output and original through controlled retirement on cancellation. Its final media handoff must preserve wire kind and original credit; directly flattening intrinsic data or replacing the existing structured result without these owners would bypass custody.

## Funded destination

OriginalMediaBuffer now admits a single controlled-retirement Vec tied to the cursor's actual result and Source loan. It reserves the complete declared extent only under the retained capacity grant, receipts actual reserved capacity, copies at most one original page per step under copy credit, and lends bytes only after exact EOF. A refused allocation receipt or copy failure puts the buffer into retirement-only state; same-Source close uses ControlledRetirement. The buffer remains borrowed and has no output donation or workflow activation.

The fixture-driven Rust test covers capacity denial, complete exact output, and cancellation after a copied page followed by controlled retirement. It is authored but has not been compiled or run. Ajv validation and an independently allocated Node Buffer assembly oracle passed in run 20270101T115533099Z-5403-cftg8f. Producer credit, original result lifetime, output transfer and end-to-end typed wire publication are not proven by this component.

## One-shot paid recipient

OriginalMediaBuffer now transfers its existing ControlledRetirement<Vec<u8>> owner directly into a private OriginalMediaRecipient. Donation requires the original live Source, a successfully completed exact extent, an empty recipient and paid metadata work. Denial leaves the donor untouched; successful donation moves the same allocation exactly once, makes further donations fail, and preserves result metadata and the Source loan by lifetime-bound borrow. Recipient access lends bytes only under the original Source and recipient close retires the allocation in bounded controlled steps. There is no naked Vec extraction, independent output publication, or actor/workflow handoff.

Fixture-driven Rust tests now author early and insufficient-credit refusal, foreign Source refusal, allocation pointer identity, exact bytes and schema, replay refusal, and recipient retirement. They remain uncompiled and unrun. Ajv validation and an independently transferred Node ArrayBuffer oracle passed in run 20270101T120234266Z-12658-ytowxl; that oracle checks the neutral fixture and does not execute Rust. Actual persistent ownership across turns, recipient transfer to the actor/host output, original media wire variant and mounted Block-to-Puzzle delivery remain unresolved.

## Explicit intrinsic Media emission

ArtifactIntrinsicMediaExportResult is a separate explicit intrinsic-byte declaration; the existing structured result and into_batch_media behavior are unchanged. Only a cursor admitted from that typed result can emit an intrinsic value. OriginalMediaRecipient stages the exact schema under copy and capacity credit, then moves its already paid Vec into an actual MediaPayload::Intrinsic with DslValue::Bytes held by ControlledRetirement<Media>. The output exposes the actual typed Media only through a same-Source borrowed consumer; output refusal does not consume it, and all staged or completed owners retire under the original Source. Structured recipients refuse intrinsic emission rather than infer a wire kind from schema or MIME.

The fixture-driven Rust test authors schema/mode, paid schema staging, denied and foreign Source retry, pointer identity, sink refusal, replay refusal, and controlled close. It has not been compiled or run. Ajv plus an independent typed ArrayBuffer transfer check passed in run 20270101T121945133Z-31488-05kcwx. The code creates a real typed Media owner, but no production exporter currently creates the new result, no retained operation persists these borrowed owners across turns, and no NativeSnapshotEncodeOwner/app-channel sink has been invoked. Actor/host publication and the actual Block-to-Puzzle path remain unverified.

## Terminal settlement guard

The registered production path in instance docs drives the owned export operation, validates its terminal result and output credit, and hands ArtifactMediaExportPoll::Complete to MembersCtx. Its result and completion slots currently carry ArtifactMediaExportResult only, and the mounted endpoint immediately drains and flattens that structured result. The separately declared intrinsic result and its loan-bound recipient do not have a durable slot or a typed completion variant there. Mounting them requires a real captured Source and controlled retirement across result settlement and the app-channel sink; no such authority was invented or activated here.

A concrete existing settlement defect was fixed instead: validate_media_export_structure accepted the same sealed and credited output queue even after pages had been removed, because it used the immutable original byte count without checking remaining bytes. It now refuses already-drained queues while preserving empty and undrained result behavior. The neutral fixture and Rust regression cover valid, partially drained and fully drained output. The independently evaluated prior condition gave the wrong accept result in run 20270101T122230428Z-34522-oru32n; Ajv plus Node Buffer settlement oracle passed in run 20270101T122243662Z-34791-4xbq0i. Rust tests were not run.

This is an instantaneous census check, not an exclusive output lease. It does not prevent another holder from draining after validation, nor establish typed ZIP publication or end-to-end producer-to-consumer delivery.

## Actual app-channel descriptor correction

The normal declared-port endpoint projects a MediaPayload::Structured through structured_media_artifact, whose descriptor incorrectly claimed Binary with the schema as a format kind. The runner maps Structured to Document and original plugin receiving selects structured schema binding only for Document with inline media. The encoder now declares Document with the exact schema while preserving the original zero-copy payload move.

The existing encoder-lending neutral fixture and Rust test now assert the expected Document kind and schema and reject Binary; a pre-existing tuple move in that test was corrected so the same port and schema remain usable later in the test. A source-based independent red check observed Binary against the expected Document in run 20270101T123837467Z-90937-ddeean. Ajv validation and an independently expressed wire/schema binding oracle plus source check passed in run 20270101T123852157Z-91966-oxfow7. These are fixture and source checks, not Rust execution; no mounted cross-app route was run.

The retained intrinsic result still does not occupy the production completion slot or carry its captured Source through the app-channel. NativeSnapshotEncodeOwner takes independent native allocation authority and has no proof tying it to the cursor loan, so the isolated intrinsic Media owner was not spliced into that endpoint.

## Captured settlement Source borrow

The normal export step validates ArtifactSnapshotCloseRetention before advancing the mounted worker. That retention owns the exact OriginalCallerSourceLoan acquired by ArtifactMediaSnapshotSource::handoff; terminal publication moves the active export into the close registry through finish_media_poll. Its existing validate method now shares one source-checking helper with a new synchronous with_original_source callback. The callback lends only the already-retained loan after validating the current StepContext, and the retention remains the retirement owner; it neither creates a Source nor transfers a loan.

The existing installed-snapshot and paid-close test now exercises that captured loan with a separately authored intrinsic-byte result and the original media cursor. It checks same-Source traversal and exact bytes, rejects a foreign Source even with the same operation/generation, and retains the loan for its original close. The language-neutral fixture was independently validated with Ajv and Node Buffer in run 20270101T124920891Z-33913-xu9hap. Rust test execution remains unverified; no heavy build was run.

This is scoped synchronous access, not mounted typed publication. ArtifactMediaExportCompletion and ArtifactMediaExportPoll still carry the structured result only, the borrowed cursor cannot be stored beside its own source in a cross-turn owner, and NativeSnapshotEncodeOwner has no demonstrated binding to this loan. Full intrinsic output needs a durable operation-owned typed result, paid resumable destination and a source-matched app-channel recipient after genuine completion settlement.

## Cross-turn page-owner checkpoint

OriginalMediaPageCheckpoint now retains a paid controlled lease on the actual sealed, undrained page queue and stores only its position and exact extent between turns. Every advance revalidates the original Source binding and a live Source loan, lends at most one original page, and advances only after the caller accepts that page. It checks the original queue has not been drained and reaches the exact EOF. Close retires the lease with the same Source. This does not claim that the queue is a settled typed result or that another holder cannot drain it; a drain causes refusal.

ArtifactSnapshotCloseRetention additionally exposes a synchronous retirement-only Source borrow using the actual loan and retirement validation, so a caller can close such a checkpoint under its captured Source after cancellation. The existing captured-snapshot/paid-close test now authors a two-page checkpoint spanning multiple turns, denial/retry, exact EOF, foreign Source refusal, and controlled close before snapshot retirement. The neutral fixture was validated with Ajv and independent Buffer concatenation in run 20270101T125941933Z-74999-mgrk0u. The Rust test has not been compiled or run.

The checkpoint is not yet stored in the mounted export operation. A safe mount must attach it to the real settled typed completion and ensure its close precedes snapshot Source retirement, provide a separately funded resumable destination and bind app-channel sink custody. No delivery or Source authority is inferred from this checkpoint.
