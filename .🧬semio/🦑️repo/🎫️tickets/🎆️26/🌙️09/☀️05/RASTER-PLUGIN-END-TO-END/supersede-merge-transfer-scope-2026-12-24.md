# Supersede dialog × live's retry/too-large in `📤️document-transfer-tabs/🔶️scope` (raster-content)
Patch against live: `supersede-merge-transfer-scope-on-live.patch` (sha256 af1c1e89…). Dry-run clean, syntax checked, not type-checked, not applied.
- `exportDocumentArchive(retried?)` keeps live's retry and returns l2n's `SupersedeSaveV1`: `saved`, `failed` (no document, cancelled, error), `too-large` (both of live's size checks, after its notice).
- l2n's `maximumBytes` argument is gone: live always checks `SAVED_DOCUMENT_MAXIMUM_BYTES_V1`, which is at most `DOCUMENT_ARCHIVE_MAXIMUM_BYTES`. The gate calls `exportDocumentArchive()`.
- The patch replaces l2n's hunks for this file only; the rest of the batch (supersede gate and imports' targets) must land with it.
