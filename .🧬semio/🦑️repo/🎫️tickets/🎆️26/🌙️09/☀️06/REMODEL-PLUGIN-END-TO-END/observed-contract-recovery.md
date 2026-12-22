# Observed Source Contract Recovery

The shared job context exports `OriginalObservedReceivingPoll`, `OriginalObservedReceivingReceipt`, `OriginalObservedReceivingOutcomeExt`, and `OriginalSourceReceivingChild` from the absent observed Rust module. The DIN 4108 production evaluation Work relies on observed reconciliation, while the native source-child-return test exercises only vacant child custody.

The Norm ticket’s `effect-frontier-implementation.md` describes the custody slice as uncompiled and the larger Source-owned accumulator and guarded child continuation as unimplemented. It explicitly requires authenticated source-issued ordered receipts, checked progress and work accounting, ownership-preserving denial and cancellation, and terminal reconciliation. The test and prose do not provide enough executable behavior to safely reconstruct all four types, and the proposed frontier has unresolved issuer and custody requirements. No replacement was written; an empty implementation or caller bypass would discard these guarantees.

Inspection used the current source references, native issuer test, and Norm ownership report. No native test was run because the required module is missing.
