# Source-bound BCF text field cursor

The isolated zbe-bcf-fields update set extends the exact zbo IFC root with paid prepare/commit/retirement for one Title or Description element, reborrowing the field from the issued snapshot and checking the original graph and operation. It combines the separately staged XML escape cursor and its language-neutral vectors with a codec reexport. The final IFC postimage is 17679300e7d987903fc2d65e06b508c4fa603a70e6dbda9434cfcc660f90e213. The update set is an overlay against zbo, not the complete zbo stage.

The prior independent Python XML oracle validates the escape vectors; the historical House archive oracle confirms the title and description text (see xml-escape-cursor-zbd.md). No Rust test or build has run on this extension. It is not ready to compose without a test of resource denial, cancellation, graph mismatch, and emitted element bytes.

The ordinary markup places priority, labels, creation fields, and assignment between Title and Description. A topic prefix and ordering owner are still needed, as are comments, viewpoints, and ZIP handoff. This stage does not implement mounted BCF or a complete markup prefix.

## Issued House regression

The successor now has five normalized update rows. The added staged Rust test postimage is 09da38f3976d986425891f42b92811ee51e84c2f80bf994bdcf9072b15eae7be. It derives the House issue from the pinned shipped snapshot, issues a read, constructs two IFC4 graph identities, compares the emitted title and description elements with their historical House markup bytes, and exercises foreign graph and lease refusal, denied commit, retained pending byte, cancellation, and retirement. The test is source-only: it has not been compiled or run. It does not assert complete markup order or a topic prefix.

All five staged postimage hashes and their recorded live preimages matched in run 20261212T091822112Z-19320-6n4be5. The IFC and test staged bases are the exact zbo postimages rather than the live preimages. The separately recorded Python ElementTree and historical zipfile checks remain independent evidence for escaping and the House field values only; they do not prove this Rust cursor.
