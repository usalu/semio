# Archive head hydration

The archive ladder calls removed open_from_head. The replacement API offer_history_head moves the whole head under head_offer_demand, taking both accepted and rejected ownership; an accepted envelope hydration exposes take_replacement_head after cleanup as (covered, snapshot). The old ladder retains a separate cloned state and sends its original HydrationHead to replacement ingress, which consumes that head by value and can drop it on refusal. Replacing the method name alone loses ownership and breaks replay.

A complete fix needs a separately funded offer phase, receipt accounting, a controlled replacement-head custody slot with cancellation and refusal retirement, and an ingress handoff that returns an unaccepted snapshot. No source was changed pending coordination of those shared owners.


## Replacement ingress custody

Replacement ingress now borrows the head slot and takes it only after the initializer is admitted, preserving the original head on identity, slot, or initializer refusal. This is preparatory: the archive terminal path must include and retire that retained head, and the new hydration offer and replacement handoff still need to be wired through the original parent admission owner. No native test was run for this isolated change.


## Original parent admission

The active archive retains the hydrated envelope, exact owner catalog, and optional snapshot in `ArchiveParentAdmission`. The initializer is constructed on its original Source, receives the snapshot and catalog in separate paid turns, and is installed only after checking the document and child frontier. Cancellation closes construction, the initializer, head, and pair through their original owners. The old by-value persisted ingress was removed. The existing large-load witness now observes the transferred snapshot. An exact-current head scanner and bounded snapshot receiver still need to be mounted; the live ladder currently does not offer a head. The Editor compile reached an unrelated newly non-exhaustive hydration-phase match, which was corrected; the recheck is blocked by disk lane admission.


## Exact-current scanner and fixture

The scanner job is mounted on the retained paged SPR source and returns only an exact-current verified layout. The selected snapshot is decoded through the original paged receiver, then offered to hydration while its catalog owns fallback retirement. A semantic invalid-Pack refusal is retained and retired before ordinary replay; cancellation and independent source or receipt failures are propagated. The shared TestSnapshot fixture now emits canonical DSL Pack and uses the existing typed paged receiver, with a fixture-driven denial, roundtrip and close law. The large-load law includes a re-sealed invalid snapshot case and continues to assert cancellation preserves the original document. These changes remain unverified pending Cargo admission and compilation.
