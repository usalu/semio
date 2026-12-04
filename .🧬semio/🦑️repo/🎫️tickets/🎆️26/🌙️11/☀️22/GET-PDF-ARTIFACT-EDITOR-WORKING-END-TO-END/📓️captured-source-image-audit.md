# Captured Source Image Audit

R21 reported that the revision reader had an admitted path but no associated captured image. Current live uncommitted code pairs the Bun immutable closure loader’s checksum-admitted image map and projected import.meta.semioCapturedPhysicalSourceReader with the revision reader’s pinned-image lookup. The reader refuses missing images rather than falling back to mutable physical source. A focused real Bun closure-loader test now checks that a child module reads its own admitted bytes during top-level evaluation; it passes on the live loader. Another live managed preflight was reported to advance beyond this refusal and stop at the separately required original graph publication.

The observed R21 path used semio-source; this test covers the current simple captured-loader path, not its complete earlier resident execution. The reason the earlier command lacked the reader projection is not established, so no additional production fix was made. No Cargo was run.
