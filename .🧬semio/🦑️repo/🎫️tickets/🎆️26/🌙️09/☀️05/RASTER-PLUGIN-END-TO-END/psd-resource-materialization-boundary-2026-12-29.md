# PSD resource materialization boundary

The requested resumable initializer is not yet implemented. `PsdAdmission` and `PsdResourceCursor` borrow the input, but `PsdDecoder::new` presently clones the colour section, allocates a growable `Vec<PsdResource>`, and clones every name and payload before layer planning. A safe owner must fund those separate allocations and bounded copies, preserve palette/resource/layer diagnostic order, latch allocation refusals and allocator overages, and keep partial colour, current resource and completed list until each can transfer to controlled retirement. `PsdResource` currently lacks `RetireOwned`; the synchronous `new` error path also has no paid retirement handoff. A byte-budget loop alone would hide unbounded allocation and cancellation costs.

The framework's `RetainedCopy` and native receiving machinery have paid destination, work and original-effect reply interfaces. Their source and construction identities, vector birth/reallocation and controlled-retirement ownership must be connected to the borrowed resource span before the decoder can consume the result. The smallest coherent implementation includes a retained resource/storage owner, actual allocation-effect and reply accounting, paid cancellation, a synchronous driver for `new`, and tests observing backing allocations and return; layer/channel planning remains separate and synchronous.

The ticket-local `resource-copy-budget.txt` specifies six neutral byte progress and cancellation sequences. The independent SQLite recursive model matched those cases (`20261229T201848685Z-55174-1um96o`). This is a specification witness only: no production initializer, real allocation accounting, or decoder regression is claimed, and no existing source parser was changed in this slice.


## Payload ownership investigation

The actual codec consumer is `PsdDecoder::resources`, which copies the borrowed `PsdResourceRef` into `PsdResource`. Both other Raster bridge owners confirmed they are not editing this codec. A native copy witness is obtainable without changing PSD dependencies through `<u8 as semio_framework_value::retained_clone::RetainedClone>::native_copy()`; its `extend_into` works only into already-reserved capacity and reports the original effect and reply. It does not pay for reservation or retirement by itself.

A complete payload receiver must retain the exact borrowed source until transfer, charge and mark its real allocation, latch allocation failure or allocator overage, issue bounded copy work through that witness, and transfer either the complete or partial original Vec through a funded resident recipient. A cancellation receiver must then drive the actual controlled Vec retirement, including the reply/invocation protocol. The ordinary batch driver needs a truthful allocation error, but `PsdError` currently has no allocation or ownership refusal variant. Moreover, after `resources` returns, layer or composite planning can still fail while previously completed resources belong to the batch document. A paid decoder entry point must own that wider error/retirement handback; simply inserting a byte-counted Vec loop does not establish it.

No PSD source was changed and no PSD compiler or browser was started during this investigation. The neutral copy-progress fixture and its independent SQLite evidence remain specification-only; there is no verified funded payload constructor or cancellation implementation yet.


## Deferred resource copying after planning

The decoder now validates every borrowed resource at the original diagnostic point, then plans layer and composite sections before copying resource names and payloads. Planning never reads the resource list. Thus malformed-resource errors retain precedence over later framing failures, while invalid later planning does not allocate or copy earlier resources. Existing neutral resource vectors remain the common record oracle; a native law compares its malformed/limit errors against the decoder with a missing layer section. The fixture's existing independent oracle is unchanged.

This is a smaller synchronous improvement, not a paid resource owner: successful initialization still allocates and copies the whole resource list without a cancellation turn or controlled resource retirement. Native tests have not run; no Cargo was started.


## Source-bound resource planning prerequisite

`PsdResourcePlan<'a>` validates the borrowed original section with the existing cursor, records the exact resource, name-byte and data-byte counts, and can reopen only that immutable section. The real decoder uses this plan at the existing diagnostic point and later materializes through it after layer/composite planning. The names and payloads are disjoint source slices, so their accumulated byte totals cannot exceed the source extent. The plan does not reserve storage, issue allocation receipts, own source bytes across turns, or implement cancellation/retirement.

The schema and independent Python `struct` oracle are ticket-local; the existing shared neutral resource vectors drive both the oracle and the new native law. The oracle passed all 16 cases (run 20261229T221437056Z-98309-n2lc79). The native law is uncompiled/unrun; no Cargo was started. Complete funded materialization still requires original-source custody, paid backing allocation/copy, cancellation handback and controlled retirement across all later decoder errors.
