# Derived transition candidate compile audit

Frozen primary cut 74b60430914c fails E0106 because TransitionReplayCandidate stores RetainedTransitionRowComparison without a lifetime. The compiler log reports one error for semio-os-store-engine-derived. The current live source instead stores ScopedTransitionRowComparison, whose definition has no borrow lifetime and whose advance method receives freshly authenticated rows each turn. The current causal and SPR exports expose that type. No product file was changed in this audit.

The portable structural regression passed six assertions in 20261229T192300286Z-7686-anydac. It does not replace a Rust compilation or prove runtime replay behavior; a fresh source capture is required to exercise the live correction.
