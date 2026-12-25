# Review of `l3-long-operation-rebase.patch` (raster-content, 2026-12-24)

sha256 `adde2f167c8526fc…`, against `/private/tmp/l3`. **Verdict: IN.** By reading; dry run applies; not compiled.

- **Locked group, clipping stack:** fixed. `placement::sealed` moves the place outside the outermost locked ancestor, `above` passes every clipped layer over the anchor, and the fixture has both cases.
- **Only the image path** gets the anchor mark and `u32::MAX`; JSON and layered imports keep real indices, so the hook answers `false` for them and they stay strict. `place_publication` also requires the U+001F mark.
- **No budget re-check is needed for what this path adds:** the imported asset is tiled, `held_bytes` counts inline images only, and the reducer asks no document budget either. So the rebase removes no limit that l3 has.
- **What limits two large imports at once:** per image `MAX_IMAGE_PIXELS` (16,777,216); the decoded pixels move into `ImageStoreJob` and are released as tiles are written, one blob in flight per import; concurrent operations are bounded by the operation slots. There is **no byte limit per document for tiles**, concurrent or one after another; only the browser's storage quota, whose refusal ends the import (`raster.import.store`). No explicit bound on the guest memory of two decodes running together (up to 64 MiB of RGBA each plus decoder workspace). Both are properties of l3, not of this patch.
- **Tiles while a publication waits:** safe today. Tiles are pinned under `guest:<plugin>` and nothing collects guest pins (`BlobStore.collect` has no caller; `design-blob-collection-2026-12-24.md` is not implemented). Cancelled or stale imports therefore leave their tiles behind.
- **Condition for the collector, when built:** import tiles are written before any row names them, so they must stay live by the session lease, as the design says. A collector that drops a live session's pins because no ledger names them would break a waiting publication.
- Not checked: the native host's staged blobs, and whether document export or a folder archive with many tiled images meets its size limit.

## Follow-up for l3: JSON rebase (`l3-json-import-rebase.patch`; the undo law is raster-build's)
- JSON and layered imports append at the end index; `raster_document_rebase_mutations` fits their rows to the publishing document at the admission site (free ids, the live canvas kept when it holds layers, guides joined). `raster_document_rows_rebase` keeps an import strict when an image a new layer shows is gone.
- Laws: one unit law (mesh), edit-during-JSON-import and two-JSON-imports (mounted). The strict-JSON law is replaced.
- Not compiled or run; rustfmt parses the files. Unverified: that the store accepts a no-op canvas row. Known: after a renaming the import selects the layer id it claimed, not the renamed one.
