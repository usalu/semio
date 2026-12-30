# Release identity implementation boundary

The release assembler computes a full SHA-256 over sorted staged file paths and their content SHA-256 values before inserting a single site-owned identity meta tag in index.html. The existing final build ID remains computed over the resulting published bytes. The release description carries the full page identity. Trial assembly and the pinned PoC bytes remain unchanged. Identical staged bytes have identical identity, and Vite inputs do not change.

The browser reads exactly one valid page meta value and compares it with the validated release listing before cache admission or worker announcement, treating mismatch or missing identity as outdated. The worker performs bounded clone inspection asynchronously before storing or adopting a network navigation and validates the cached pair again before offline fallback. Trial remains governed by its existing trial identity. Existing worker pin acknowledgement is retained.

Focused neutral admission cases are in release-identity-cases.json. Live edits are held while the active source capture runs.
