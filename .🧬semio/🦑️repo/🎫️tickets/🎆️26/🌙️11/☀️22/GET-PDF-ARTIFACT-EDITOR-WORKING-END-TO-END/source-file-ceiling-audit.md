# Source File Ceiling

The SourceBoundary schema defines a positive integer `maxSourceBytes` without a global maximum; the per-unit override maximum applies to that distinct policy. Existing physical and source admission reads retain the caller’s remaining boundary. `rustSourceFileCeilingV1` projects the same admitted positive safe integer unchanged and rejects invalid or unsafe values, without introducing a separate per-file cap.

The language-neutral boundary fixture passed against the authored JSON schema through Ajv and an independent SQLite numeric oracle. The source boundary test and the previously blocked completion-group integration test passed together via the light repo tool (2 tests, 39 assertions).
