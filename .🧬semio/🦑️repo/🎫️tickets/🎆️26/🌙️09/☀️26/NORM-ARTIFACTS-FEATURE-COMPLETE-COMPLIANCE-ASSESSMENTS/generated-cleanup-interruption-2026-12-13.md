# Interrupted shared generated-output cleanup

At approximately 00:15 UTC a recursive cleanup targeting this ticket's `🗑️generated` directory was started in error and interrupted. The target was generated output only; no source or input directory was targeted. The directory remained after interruption, including `vdi27-collector-381wfiq7`, `reconcile-final-parse`, `iso-step-native`, and `step-oracle-uv-cache`. There was no complete pre-cleanup inventory, so the full extent cannot be determined from this observation.

The completed occupancy witness had generated `occupancy.rs` and `occupancy.dylib` directly under that directory; both were absent after interruption. The ISO witness owner reported that a prior generated `iso-box-close.step` was also missing while its Cargo manifest, lock and OCP cache remained; that owner is regenerating it from the retained witness. The occupancy witness source and independent results remain in the ticket. No further recursive cleanup was performed.
