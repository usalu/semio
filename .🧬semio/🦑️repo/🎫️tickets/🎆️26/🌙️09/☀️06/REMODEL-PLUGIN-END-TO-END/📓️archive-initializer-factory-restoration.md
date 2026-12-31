# Archive initializer factory restoration

Native run 291 reached the archive ingress and found its `ArtifactApp::build_original_archive_initializer` factory missing from the live trait. The trait still contained the separate genesis factory and both mounted-panel refresh hooks. The archive path requires an initializer awaiting the existing admitted envelope and prepared catalog; calling the genesis factory would bypass that ownership handoff.

Restored the typed archive factory on `ArtifactApp`. It constructs the existing Store replay initializer with the app's snapshot, mutation, owner producer, document schema, operation, generation and actor, then wraps it in the existing initialization job. The archive ingress continues to quote and admit this construction before the head and envelope pair are transferred. The Store's existing paid replay laws cover awaiting-envelope ownership and denied head admission.

A live reread found exactly one archive factory and both panel hooks. All referenced crates were already dependencies; no manifest or lock change was needed. No native build was started here; the coordinator owns the warm retry.
