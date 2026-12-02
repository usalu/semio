# Readiness Witness Build Failure

The live construction callback receives a `NativeReadinessWitness` as `readiness` and invokes `readiness.interruption()`; the `OriginalSourceTurnWitness` is separately named `source_witness`. The E0599 in the frozen build therefore does not match the live source. No source edit was required.

The existing `deadline_interrupted_construction_resumes_the_original_candidate` test in `🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs` exercises deadline interruption and candidate resumption using a JSON fixture. This inspection did not execute the test or compile the live source.
