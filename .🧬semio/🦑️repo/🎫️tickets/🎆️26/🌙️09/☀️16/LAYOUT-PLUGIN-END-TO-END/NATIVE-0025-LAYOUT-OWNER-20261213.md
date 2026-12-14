# Native 0025 Layout Owner

Structured cargo diagnostics for semio-s-artifact-layout-layout contain primary E0428 duplicate advance_current and four E0425 missing receiving::OwnedClose, alongside missing direct dependencies and their cascades.

The sole production edit is Layout 🔎️original-body/🦀️.rs: the trait keeps one advance_current declaration, with its existing advance_replay delegation placed in the concrete LayoutOriginalReplay implementation. Four owned close return types now name receiving::owned::OwnedClose, which is the defining exported alias OriginalRetirementPoll<RetainedCloneProgress>. Each still invokes its original slot close_step(effect), preserving paid retirement.

A light source owner check run 20261213T143750807Z-94956-fhw01b confirms the single trait declaration, concrete delegate, four owner paths and four close delegates. This is structural verification, not Rust compilation; the managed build must establish type-checking after the separately owned manifest repair. No compiler was started here.

## Hydration caller

The managed facade check then reported E0599 for the nonexistent Hydration::admit_original_envelope. The Store owner exposes from_admitted_genesis and its admitted_genesis_birth_demand. Layout now validates all owned inputs and the empty destination, waits for the full paid birth grant and one work unit, and transfers the existing genesis, history, identity, owner, schema, catalog and actor to that constructor with the Envelope target. The returned receipt accounts for the quoted copy and capacity. The existing caller validates its Source and runs the operation under native.with_allocated_effect.

No compiler was run for this edit. The next managed facade check must verify actual generic bounds and runtime tests must verify the paid transfer and cancellation.
