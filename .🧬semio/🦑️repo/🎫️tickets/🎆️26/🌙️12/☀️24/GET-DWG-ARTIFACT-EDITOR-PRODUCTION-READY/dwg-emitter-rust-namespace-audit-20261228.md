# Emitter changed-source namespace audit

Read-only review while the sole official retry waits. No compiler or product write was initiated. This checks exact selected files and named edges, not all Rust type correctness or other currently unrecorded dependencies.

The published d644 compiler index and receipt were compared to the adb9 `.snapshot.rows` ledger. Eleven changed recorded Rust inputs map through actual per-unit dep-info to eight target names:

- Two Pack borrowed cursor files → `semio_framework_pack_record_encode_cursor`.
- GLB document → `semio_framework_mesh_engine`.
- Replication mutation root and byte-reference module → `semio_framework_replication_mutation`; replication facade → `protocol`.
- Manifest action argument definition → `semio_framework_manifest_arg_schema`.
- Store space-members macro → `semio_os_kernel`.
- Store I/O trait → `semio_os_store_text_io`.
- SpaceMember trait and ArtifactStore impl → `semio_os_store_space_member`.

The failed adb9 run's actual unit-cache events show successful miss/publish of the Pack cursor, replication mutation, `protocol` and manifest argument units. Mesh engine and OS kernel had no event in that run; Store I/O failed E0433, and SpaceMember had no event before termination. These event observations are not proof for later live source. The repaired Store namespace issue and source-linked test are documented in [the Store repair](store-byte-reference-crate-repair-20261228.md).

All 2,152 Rust file rows in the completed d644 receipt were compared to adb9 row hashes and live bytes: six of those recorded files differ from adb9, namely byte-reference, the manifest argument test, space-members macro, and the three already corrected Store files. The byte-reference diff removes `ByteTreeRangeDemand::scratch_links`; a bounded scan of all recorded Rust source rows found no remaining `scratch_links` consumer. Its new checked child iterator uses existing local definitions and standard iterator traits. This is static review only.

The live macro's new `archive_byte_references_for_read` signature uses `$crate::os_spr::ByteReference`. The actual emitter receipt identifies its expansion owner as `semio_os_kernel`; that crate mounts an `os_spr` module which publicly reexports `semio_os_spr::*`, and the latter explicitly reexports `protocol::ByteReference`. Its `$crate::os_store::SpaceMember` and `snapshot_read::ErasedSnapshotRead` routes resolve through the kernel's mounted Store facade and the Store's explicit `semio_os_store_read` reexport. These are the same underlying types as the corrected direct `protocol::ByteReference` signatures, not a second alias. The new history-empty forwarding likewise names the existing default SpaceMember method. No definite unresolved edge was found there.

The changed GLB module was not compiled in adb9; the selected diff introduces the locator and retains `embedded_attachment`, with one local `header_word` definition and existing parent JSON/Mesh imports. No new external crate namespace was found in that diff. The manifest argument change since adb9 is a test-only field initializer. The macro, GLB and post-adb9 byte-reference source still require the managed Rust compile, and later new files, feature-specific paths, macro expansion, semantics and concurrent edits are outside the confidence of this bounded review.
