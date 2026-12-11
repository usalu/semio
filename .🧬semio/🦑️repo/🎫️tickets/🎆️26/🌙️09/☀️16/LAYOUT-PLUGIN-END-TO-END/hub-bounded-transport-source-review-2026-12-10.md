# Hub Bounded Transport Source Review — 2026-12-10

Source-only audit; no build or test was run. The shared tree may change during inspection.

## Fallback Boundary

Hub get_blob matches every DbError::Unimplemented(_) from open_payload_source and falls back to payload.get. The intended supported-backend admission boundary is stricter: a supported source open returning an unrelated Unimplemented would trigger a second read. Restrict fallback to the explicit unsupported-source capability result, ideally a dedicated typed result, and test that a different Unimplemented is returned without the fallback. PostgreSQL and Neo4j currently inherit the documented default Unimplemented("payload-source").

## Source Identity And Release

For unverified sources the HTTP helper scans and hashes the same source before returning headers, then reborrows it page by page; it rejects a mismatched verified hash. The filesystem source computes BLAKE3 under its payload guard before minting the verified result and validates length and modification time around reads. Log/SQLite revalidate exact log generation and record version and can fail a stream if replaced or compacted; they do not promise a stable deletion lease. No socket path or document/link authority is supplied by the space-level HTTP route.

The pending bit and signal are changed while holding the per-slot mutex. A stale release request tests the complete backend/slot/generation key before setting its bit, and old release-handle drop tests the same key before clearing it. The controller checks the backend controller generation before driving the release step; each local backend release step removes a matching requested entry, whose release-handle drop clears the pending bit. A concurrent admitted operation may make the lane return Idle; registry operation return paths re-request the controller, so no standalone lost-wake claim was established from source inspection. Actual managed interleaving and Rust compilation remain unverified.
