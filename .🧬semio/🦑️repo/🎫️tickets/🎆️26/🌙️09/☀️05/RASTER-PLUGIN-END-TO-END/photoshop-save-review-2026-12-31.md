# Photoshop Save and export review

The full release source gate is `site/raster-psd-mounted-gate.ts`. Its existing path opens the fixture through the real chooser, edits visibility, downloads an explicit PSD, checks the bytes with the independent `psd-mounted-decode.py --edited` oracle, and reopens it. The gate now also invokes File → Save File on the same edited revision through the normal segmented browser download sink, checks the filename, compares its actual bytes to the explicit export, independently parses both, and opens both files in fresh contexts. No pixel or payload stub is used. This is authored source, not a passed mounted/browser result.

The natural media result selects the registered kind `s.stdio.psd@1`, MIME `image/vnd.adobe.photoshop`, and raw segmented pages. The merged image is retained as funded 64 KiB pages and sampled into four planar channels in bounded turns. A direct paged stream test already compares against the batch encoder across tiny pages, but native execution remains unverified for the current source.

The bridge's Pixel match was missing the `locked` field and would fail Rust compilation; it now uses a rest pattern. Record preparation previously cloned each source layer/group name on the paid stream. It now borrows the exact name into the new allocation-free named-record writer; the batch projection still owns its names. The staged-vs-batch source comparison now includes a Unicode layer name. The stdio owner concurrently removed transient record metadata allocations. None of these source changes is claimed compiled or mounted until the managed tests complete.

The PSD-specific preflight no longer rejects an empty layer forest. Source inspection confirms the banded compositor honors its explicit canvas frame for an empty stack, while the PSD spool bypasses the ordinary image-export empty-stack refusal. A bridge stream test decodes a two-pixel transparent zero-layer PSD; a full natural export-work test drives the compositor and checks the raw PSD header and four zero merged planes. These tests are authored but not yet executed.

The PSD preflight calls `RasterCanvas::validate` before quoting records; that delegates to the shared compositing canvas validator. Therefore its lower side/pixel limits already reject an oversized canvas before any PSD output. No duplicated limit was added.

A managed native test request is queued for `semio_s_artifact_raster_raster_editor_export_tests::media_export_tests::natural_psd_save_composites_a_blank_canvas` (separate from the coordinator's bridge suite); the focused TypeScript check of the mounted gate is also pending. Neither is a verdict.

The full mounted gate now also requests a genuinely new blank document, invokes natural Save, verifies the zero-layer PSD framing and each merged RGBA byte, reopens those real bytes, and checks the transparent canvas. It is an authored release gate, not a browser run.

The repository-installed TypeScript parser transpiled the mounted gate with zero syntax diagnostics. This is syntax-only, not a type check or browser execution.

The managed typecheck timed out after 300 seconds without a verdict.

The managed blank natural Save native test also timed out after 300 seconds without a verdict. The last gate edit was reparsed by the installed TypeScript parser with no syntax diagnostics; no mounted execution is claimed.

The repository blocker-report tool rejected the capacity report with `blocker.store: corrupt event log: g1-server staged append size`.
