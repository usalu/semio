# Remodel workspace manifest restoration

The active workspace is `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml` and the lock is its sibling `Cargo.lock`. An intervening manifest edit removed the capture, reconstruction-ingest, reconstruction-vocabulary, thumbnail-staging, session-contract and session-products mappings and members. The exact author and cause are unknown. All six mappings and members have been restored with guarded rereads, along with their previously declared compute and dev-profile entries.

The first parent-manifest limits scan reported twelve edges in the lock but absent from individual manifests. The two Viewer edges below were demonstrably live in the mounted photo-preview worker/cache and have been restored. The other ten require their owners to verify whether source still uses them before choosing whether to restore a manifest edge or refresh the lock.

| Owning package | Lock-only dependency |
| --- | --- |
| images | semio-s-artifact-remodel-remodeling-model |
| cmd-ingest | semio-framework |
| cmd-ingest | semio-s-artifact-remodel-remodeling-write |
| cmd-ingest | serde_json |
| reconstruction-session | semio-s-artifact-remodel-remodeling-io |
| reconstruction-session | semio-s-artifact-remodel-remodeling-session-contract |
| reconstruction-session | semio-s-artifact-remodel-remodeling-session-products |
| Viewer | semio-framework-pixels (restored; live) |
| Viewer | semio-s-artifact-remodel-remodeling-thumbnail-staging (restored; live) |
| I/O | semio-s-artifact-remodel-remodeling-images |
| I/O | semio-s-artifact-remodel-remodeling-mut-media |
| I/O | semio-s-artifact-remodel-remodeling-thumbnail-staging |

No Cargo lock regeneration or compiler was run here. The parent is auditing the remaining manifest edges and coordinating the canonical refresh.

After the parent audited and restored live Images, session, I/O and ingest dependencies, a fresh parent-manifest repo limits scan reported exactly one remaining finding: cmd-ingest → serde_json remains lock-only. There are no remaining missing inherited workspace mappings in that scan. The canonical lock refresh and native compilation remain the parent’s work.
