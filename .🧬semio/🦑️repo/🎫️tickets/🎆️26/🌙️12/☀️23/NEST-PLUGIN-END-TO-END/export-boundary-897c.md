# Frozen 897c export boundary audit

Store transition-candidate.rs uses semio_os_spr::causal::ScopedTransitionRowComparison. In the frozen cut the defining causal crate publicly exports that type, while the replication facade causal module reexports RetainedTransitionRowComparison but omits ScopedTransitionRowComparison. This is the already observed compiler blocker; its owner is repairing the live facade. Other direct causal type names inspected in Store appear in the frozen facade list.

A read-only scan of relative TypeScript imports in OS replay and app-channel paths found no missing referenced paths in the frozen tree. This is not a proof of named-export compatibility, conditional compilation, or the complete transitive plugin and browser closure. No additional compiler blocker was proven and no product file was edited.
