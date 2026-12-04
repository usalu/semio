# Native Receiving Phase Investigation

V21 reports the same static InvalidValue diagnostic from multiple source, dynamic tree, default, and record paths. The original log does not identify which call or which setActiveExample input failed. The current window law adds the example id and identifies dispatch, settlement, or document loading independently; the next native run can use those distinctions.

The empty example constructs a default snapshot; the nonempty catalogue id parses the authored example and derives children. Both use document_load_emit to produce an actual LoadDocument effect containing typed Vec<u8> pack and spr. The fixture then settles the typed operation and explicitly loads published documents. Thus the original error alone does not establish that the request is invalid.

A possible generic receiver hazard is that DslValue::Bytes has no NativeTreeKind, so dynamic tree receiving rejects it in phase 0 with this exact diagnostic. Typed Vec<u8> is instead exposed as an array of native byte-number sources. No trace yet shows that this hazard is reached by the Map request, so changing bytes semantics would be premature. Other generic emitters use the same literal for type, field, lifecycle, and unsupported accessor failures.

For a further discriminator, use a test-only fixed atomic stage marker set only when a specific receiver failure branch is taken, then inspect it in the runtime law after an error. This avoids extra allocation, scans, or mutations to production refusal and receipt accounting. Start with NativeTreeReceiver phase 0 and the fallible typed-source accessors, once the new fixture context narrows the failing operation. Reset per dispatch and account for test concurrency. A focused deterministic receiver law should follow the actual failing source and phase, including third-party parity when the feature warrants it.

## V23

The runtime law identifies the empty example document load. Map inspection independently establishes empty positions, routes and regions and no dynamic Value nodes, so the Bytes tree-kind hypothesis is excluded for that snapshot. The effect carries a typed document pack and SPR; document_load_archive stamps identity and constructs an archive with no members. Admission validates and transfers that pair without decoding source values.

Settlement renews caller turns, runs the plugin maintenance ladder, then polls the load. Stage 24 advances the archive: DecodeParent drives the retained history decoder; HydrateParent constructs and steps persisted document hydration; replacement uses stage 14. Value failures can propagate out of the ladder, while ordinary archive history and hydration rejection paths produce named Faults. The current context does not identify the failing ladder unit or receiver accessor; the existing LAST_MAINTENANCE_STAGE and a breakpoint on source invalid() or the bulk phase-zero branch can discriminate without changing receipts. No behavior fix is justified until that branch is observed.

## Fixture Diagnostic

The artifact-app-laws fixture exports fixture_document_load_diagnostic, which reads the existing process-wide LAST_MAINTENANCE_STAGE and calls PluginApp::document_load_diagnostic against the actual retained grant. The GIS window law adds this text only when document loading has already failed, retaining the original failure unchanged. The stage is process-wide and may be overwritten by concurrently executing tests; the live archive diagnostic remains specific to the app. No production path, grant, receipt, cancellation, or assertion was changed.

A registered light Node check verified the helper export, existing stage and archive diagnostic calls, and error-only usage. No Rust build was run, per orchestration.

## V25

The observed archive phase is AwaitReplacement. Maintenance stage 14 has replacement OpeningMembers with active member open and retained ingress. Its drive_member_open calls MemberOpenOperation::step on the exact retained source. InitialMemberStoreOpen::step_store forwards native errors from original member history or original snapshot receiving; its other inner phases turn errors into member diagnostics. Those paths set caller stages member-open.history.decode and member-open.snapshot.decode respectively. The fixture-only diagnostic now reports the existing caller stage on failure, in addition to the process-wide maintenance stage and archive frontier.

The empty parent leads to a Drawing child and a Value child whose map has three empty lists; Image is absent. Current V25 evidence does not identify which member or receiver phase failed, so changing the receiver would be speculative. No production behavior was changed.

## V26 Diagnostic

The existing archive diagnostic now borrows the next member ordinal and the active MemberOpenOperation close diagnostic. The stage-14 ladder sets a caller-stage label before the replacement quote and before the replacement step; actual original member history or snapshot work sets its own more specific label. These are diagnostic observations only, with no owner layout, grant, receipt or cancellation changes. The GIS child projection establishes ordinal 0 Drawing and ordinal 1 Value for the empty parent, with absent Image. Local member genesis may hand an operation into the active open, so an active open alone does not establish a serialized-envelope path.

A registered light Node check verified both stage labels and ordinal/detail wiring. Rust compilation remains with the coordinating agent.

## Drawing Receiver Source Mismatch

OriginalRecordMemberSnapshotOpen receives the typed snapshot from RecordValue. SemioDrawingSnapshot receives via NativeTryMappedReceiver<RecordValue, DslValue, Self>, whose Keep<DslValue> child delegates to NativeTreeReceiver. RecordValue has object kind and returns ordinal field keys; NativeTreeReceiver phase 11 asks record_name, whose default implementation rejects ordinal keys with the exact generic InvalidValue diagnostic. This is a deterministic mismatch for any nonempty Drawing RecordValue, independent of whether V25 reached that precise route.

A root-only naming lens is insufficient: nested FieldValue::Record delegates keys to nested ordinal RecordValue sources, while lists and statement variants are typed FieldValue forms. A full lens requires source-lifetime-safe, paid schema projections throughout the tree. Replacing the custom Drawing receiver with unvalidated derives would change the existing tree/node depth 64 limits, strict canvas fields, absent versus null collections and partial workspace ownership. Existing controlled-decoder laws check neutral data, refusal and partial ownership. No product fix has yet been applied.

## Owned Gateway

MemberOpenRequest lends OriginalMemberSnapshotSource implementing RetainedWireByteSource with original sealed-page address, snapshot range, operation and generation; the existing OriginalSnapshotRecordReceiving admits and steps that source directly with no copied bytes, using PackLimits default depth 64. Its DslOwnedReceivingRecord cursor moves ordinal records into typed fields and retains partial owners.

The gateway currently unpolls an OwnedAdvanceSelection::Nested into zero progress and does not retain the child quote, so a reusable local-only entry was added that checks source/control identity and refuses Nested before execution. Existing local serde-oracle gateway laws now exercise that entry. This is uncompiled. A MemberSnapshotOpenOperation wrapper still needs to preserve both OriginalReceivingPrimary and independent native Source outcome when stepping and closing the gateway; converting either to a single ValueError would discard required information. No member opener has been wired yet.

## Local Poll Relay

OriginalSnapshotRecordReceiving::step_local_poll returns the actual RetainedWorkPoll for owned local advance and take, preserving Pending work and the full OriginalReceivingPrimary. It validates source/control, checks the current grant and refuses Nested before execution; prior admission and parsing phases retain their existing gateway path. The caller is responsible for preserving the separate Source outcome and reoffering the original pending authority. A focused synthetic pending-work law and existing neutral serde/receipt laws exercise the API.

No Rust build was run. A light rustfmt request unexpectedly queued Cargo capacity during bootstrap; it was cancelled before execution. The tests remain uncompiled.

## Ordinal Member Wrapper

An uncompiled OriginalOwnedRecordMemberSnapshotOpen<S> wrapper is authored under store/composition/open/operation/ordinal. It uses a LocalMemberSnapshot capability for synchronously completing local owned field and close actions, borrows the original framed member source, selects the existing ordinal gateway with default PackLimits, retains the pending grant/body/work/demand, and performs funded take and terminal closure. It carries independent receiving and Source failures together. The coordinating agent owns kernel facade registration, Drawing selection and compilation.

A light Node check covered delimiters and key lifecycle wiring only; it is not a Rust typecheck or runtime verification.
