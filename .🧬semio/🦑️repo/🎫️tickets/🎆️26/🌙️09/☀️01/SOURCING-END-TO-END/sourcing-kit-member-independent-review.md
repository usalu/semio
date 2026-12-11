# Sourcing Kit Member Independent Review

Read-only review, 2026-12-11. No build was started.

The Curation editor and viewer each declare `SemioKitMember` as `Members`; both `From<VcsArtifactApp<...>>` bounds in `🏅️standards/🔖️1/🦀️.rs`, both Hub composition bounds and the real Hub editor/viewer component constructors use the same type. The pane-smoke law, editor harness mount and SQLite snapshot test enum also use it. A search of Sourcing Rust sources found no remaining `SemioMembers` reference.

The Kit member declaration has exactly one member, `s.stdio.semio` / `v1` / `kit` / `stdio.semio`. The Curation law in `🗿️artifacts/🗂️curation/🦀️.rs` asserts the sole open declaration and `catalog` slot. The document catalog is typed `ArtifactChild<SemioKitSnapshot>`; `catalog_child_handle` mints the same exact dialect, and `genesis_catalog_pack` requires the catalog slot and the document child ID. The document-contract fixture explicitly rejects a mesh child on cold diff application. The selection admits arbitrary valid child IDs of that Kit dialect, rather than a fixed content ID; the genesis fallback separately verifies its derived content ID.

No concrete additional type, broad-factory dependency, or lock failure was established by this source review. The earlier four locked metadata checks establish resolution only, not Rust type checking or runtime behavior; the queued native law remains the necessary executable verification. This review did not assert behavior of unrelated non-Sourcing consumers of the broad member factory.
