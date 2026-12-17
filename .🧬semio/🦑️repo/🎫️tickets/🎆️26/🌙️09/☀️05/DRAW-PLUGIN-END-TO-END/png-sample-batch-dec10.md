# Draw Image Sample Batch and Contract Audit

## Candidate and evidence

The scoped patch png-sample-batch.patch adds a count of already-reserved sample slots, limits each pure sample batch by that count, remaining samples, caller items, remaining fuel and 64, and debits at least one fuel unit per received sample even when the allocation effect reports no work. Decode, reservation, phase-completion and publication remain one-item calls. The job still checks copy and capacity demands for each iteration and stops at allocation settlement. The parent applied this patch and png-sample-batch-integration-test.patch to the live tree; no guest artifact containing it has been built or observed here.

The pinned-rustc standalone test of the exact batch-limit helper passed both fixture cases and a modeled ordered 2,304-sample run (36 unconstrained 64-item slices) with a cancellation cut. Python's CSV parser independently checked all eight neutral numeric cases. These are arithmetic/model tests, not the actual producer, physical receipts, real image decode, browser timing or Rust crate compilation. The integration patch extends the existing real producer suite to grants 1 and 64, checks expected asset mutations and closes on cancellation prefixes; it is not yet compiled or run.

## Contract and registration

- The image factory in editor/commands/import-image/admission/🦀️.rs declares resumable(DRAWING_IMAGE_RAW_BYTES, 4096, 64, 262144, 7500, 1, 1). Before the change the third argument was 1.
- The matching DrawingImageProofs entry in editor/proof-catalogs/🦀️.rs declares resumable(89_481_584, 4096, 64, 262144, 7500, 1, 1). It was also 1 and must remain identical to the factory proof.
- ToolExecutionContract::resumable defines the third argument as max_work_units_per_step. The retained-command full-operation code explicitly passes min(cx.fuel_remaining(), contract.max_work_units_per_step) into the worker loan, so the former 1 ceiling could suppress every batch.
- MountedOwnerPolicyV1::INTERACTIVE_COMPONENT has preparation, maintenance and close maximum_items of 64; actual remaining grant may be lower. Raising the contract alone does not grant 64 items unconditionally.
- The manifest marks importImage as Migrated. editor/bounded-commands defines raw bytes 89_481_584, the importImage tool ID and Artifact/Interaction publication lanes; neither declares another numeric per-step work cap. The import-image JSON schema defines input payload and destination bounds, not a work ceiling. The descriptor/proof is derived from the above proof registration; rebuilt descriptors and deployed guests must be verified before claiming availability.

## TypeScript and native cross-check

Draw's TypeScript DrawingImageAdmissionJob already loops up to grant.maximumItems, charging each logical sample and respecting copy/capacity grants; DrawingImageImportJob forwards that grant. It uses JS arrays and per-sample accounting rather than Rust's reserved PagedList backing. A scan of Draw's TypeScript and JSON sources found no separate importImage numeric execution contract; semantic samples and cancellation must still be compared with the shared fixture. This is a source audit, not an executed TS parity test.

Native source confirms RetainedCloneGrant.maximum_items and RetainedCloneProgress.copied_items are usize; StepContext::fuel_remaining is u64; effect.performed_work is u128. The checked conversions and max expression match those types. DrawingImageAsset.samples uses the persistent list facade, which reexports the concrete PagedList with public len() and capacity(). The workspace uses Rust edition 2021. These checks and the independently compiled helper do not establish that both full native crates compile or that original-work settlement is correct under every refusal.

## Outstanding gates

The raised work-unit contract also allows the existing outer loop to do multiple non-sample one-item transitions per worker step. It checks fuel/deadline through should_yield, but the live code checks cancellation only once on entry; should_yield does not inspect cancellation. Recheck cancellation inside the outer loop before each transition. An in-progress pure sample batch is capped at 64 and can only observe cancellation on return; verify this latency under the mounted host.

Run the actual native image and retained producer tests with one-item and 64-item grants, including denied copy/capacity/depth grants, page boundaries, zero fuel, cancellation before and after each phase, failure settlement and physical receipts. Validate the descriptor/proof and TypeScript sample output against the same source fixture, then rebuild and benchmark the mounted 48×48 PNG with progress, cancellation and no early publication. Existing lower-level advance returns an error without a successful accumulated receipt if a later child unexpectedly fails; the reserved-slot-only batch relies on the list's invariant that a checked reserved push cannot refuse, and that invariant needs verification. No speedup or end-to-end correctness is claimed yet.

## Live Image Work

The sample batching, factory and proof limit, and one-/64-item integration inputs are in the live Rust source. It now rechecks cancellation between outer transitions and settles an accumulated retained receipt before propagating a failed later child. Rust syntax checks passed after both changes. The modeled small Rust tests and independent Python vectors were already green. No new guest contains this code yet, so the existing browser run cannot establish its performance or correctness in a mounted editor.
