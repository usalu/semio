# Point-quality crate direction and commit binding

## Dependency direction

The live reconstruction-session Cargo.toml does not currently list semio-s-artifact-remodel-remodeling-io. The IO crate directly lists remodeling-model, remodeling-model-diff and remodeling-schema; none alone establishes a cycle.

A read-only conservative name-graph audit combined the remodeling workspace Cargo.lock (all recorded dependencies, including optional and development edges) with the current dependency, build-dependency, dev-dependency and target-specific sections of every reachable repository Cargo.toml. It resolved workspace package aliases through each local package workspace, unioned all same-name package variants, and traversed from remodeling-io. The closure included 1,428 names and 1,233 local manifests, with zero TOML parse failures; remodeling-session was not reachable. Thus the examined live local and locked graph shows no IO-to-session cycle, so adding session-to-IO introduces no cycle in that graph. This is intentionally more conservative than one feature/target selection.

This is not an authoritative completed Cargo-resolution proof: 38 newly encountered external names were neither in this remodeling lockfile nor found as local package manifests, and repo cargo metadata --offline --locked timed out after 20 seconds. No crate dependency was edited and no Cargo build was started. Run governed Cargo metadata/typechecking once the shared resource permits to confirm the actual workspace resolution and feature set.

## Exact asset binding semantics

In schema/mutations/🏁commit-reconstruction/🔺️diff/🦀️.rs, payload.assets is collected into a BTreeMap, so the last repeated ID wins. Only IDs explicitly present are changed; omitting point-quality preserves an older binding even when the sparse cloud changes. To withhold the new product safely, explicitly include the known ID with content_id None, which removes an existing asset row and does nothing if absent.

A binding with Some(content_id) must already name complete durable Image-kind content in the diff base, otherwise the whole mutation returns mutation.target-mismatch. Its committed child is minted from the asset ID and content ID. The diff inserts the binding if absent, replaces it if different, and does nothing if equal. Validation checks the durable Image kind and completeness; it does not establish that the inspection bytes match the sparse points or that their MIME is correct. Those remain producer responsibilities.

The same diff carries the sparse, trajectory, mesh, geo and QC lane changes, so the named asset binding and sparse replacement are part of the one atomic commit mutation. Earlier append-content mutations must place the complete leaves in its base; the session describes those operations as provisional until finalize. Content retirement is distinct from unbinding: this commit does not remove durable leaves.

The inverse in 🏁commit-reconstruction/↩️inverse/🦀️.rs records the old child_id for each touched ID (or None if absent), restores the previous result lanes, and does not touch durable content; append-content inverses own their leaves. For an older handle created by a previous durable commit, its content must remain complete for the inverse binding to pass the same validation. Other preexisting handle provenance needs separate verification before claiming inverse replay always succeeds.

The product path should therefore include exactly one explicit point-quality entry on every reconstruction that replaces sparse points: Some(new content ID) only for the complete aligned payload, otherwise None. It should not remove or alter unrelated asset IDs. No code change or full integration test was performed in this audit.
