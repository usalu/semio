# CAD Provenance Discovery Roster

The held run `wGmFIqM` failed settlement at `p508da6/wasm32-wasip2/prototype/build/serde`. The native-build receipt searches Cargo’s generated `build/<package>` roster to locate checksum-bearing dep-info. Its per-invocation owner previously retained that discovery roster until the entire multi-pass session sealed, so a later compile creating a sibling hash directory contradicted an already settled selection.

The shared custody now issues a separate per-invocation discovery owner for the package roster and child output-directory existence checks. Its structural observations are rechecked after the choice and before the invocation settles. Actual dep-info reads, artifact identities, source and resource inputs, and their retained structural observations remain on the existing invocation owner and file custody. No global exclusion or physical path limit changed.

A neutral fixture tested the real provenance session: the initial test reproduced the same roster error; after the repair the first version passed with later generated-directory growth accepted and retained input-directory growth refused. Additional selected-dep-info and within-selection mutation checks were added and are running.
