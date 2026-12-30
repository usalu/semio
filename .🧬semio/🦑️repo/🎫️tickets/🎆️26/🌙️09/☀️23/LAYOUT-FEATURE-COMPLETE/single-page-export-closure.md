# Single-page streamed Original export closure

The audit covers the ordinary and placed-card full-sheet PDF and PNG dispatch on live source. The owning Layout `Cargo.lock` resolves engine export through `semio-framework-pixels`, `semio-framework-pixels-codecs`, and `semio-framework-pixels-png`. The real aggregate re-exports the decoder module, including `PngRgbaRowWindow` and `PngChunkWitness`. No dependency change was needed.

| Boundary | Checked state law |
| --- | --- |
| Original read | The retained caller verifies the exact addressed pages before either writer can take them. Operation and generation match the export owner. No new read can open while the active image record is still delivering or releasing. |
| Geometry and admission | A bounded path requires the exact full-sheet target, matching noninterlaced PNG dimensions and the existing per-image caps. Direct image frames preserve the existing encoded-axis behavior. The placed-card route accepts the shared neutral projection and pauses at a complete chunk witness before resuming the same rows. |
| Card fallback | Before success, an actual eXIf chunk or an invalid chunk walk returns the exact donor pages. All active scratch owners close before ordinary copying can resume. Mount-level missing or unavailable Originals still yield the existing card report. A direct image may continue from its existing preview only after Missing or Unavailable. Digest corruption retains its existing stricter refusal on the direct path and distinct report on the card path. |
| PDF writer | Paid RGB rows stay provisional. The Original pages move into the alpha replay only after the first decoder retires. The mask pass verifies its terminal Adler and closes before ending the image resource. Final PDF sections and the xref still precede publication. |
| PNG writer | The funded sampler provides each complete row apron. Before the final encoder handoff, the decoder validates terminal Adler and retires, and then the row window retires. The ordinary row encoder writes pHYs, the data chunks and IEND. |
| Final page and status | Both writers enter the existing Base64 and PackageCommit sequence after format completion. `commit_ready` becomes true only at Complete with the sealed output queue. The retained tool takes it once into `CompleteDownload` and emits the existing report. A single selected page uses the generic active export status. Multi-page preview counters remain outside this audit. |

Two guard gaps were repaired. PDF geometry now uses the same finite, positive in-trim rectangle check as the PNG card projection. A PNG final request with an uninitialized or missing source window now refuses immediately instead of potentially reaching a paused decoder with zero work quoted. A cancelled turn exits before this finish check. The mounted single-page fixtures now verify the writer footer, confirm the queue is unsealed before package commit, and keep advancing until the real queue seals and `commit_ready` becomes true.

## Verification

- The owning lockfile and actual codec re-exports were inspected. Five changed Layout Rust files parsed. Repo run `20261227T145525149Z-1341-cymspg`.
- The isolated live PDF owner passed nonfinite and out-of-trim geometry refusal, exact contain geometry, both output planes, early/late eXIf fallback, terminal Adler refusal and cancellation between planes. Repo run `20261227T145451987Z-96809-x397y8`.
- The isolated live direct and card PNG owners passed small fixture output, paused-work grant denial, terminal Adler refusal, premature finish and full cancellation retirement. The Sharp oracle independently decoded all 30 pixels of both outputs, checked fractional trim and contain opacity, and checked pHYs and CRCs through the exact IEND. The tightened premature-finish guard and cancellation pre-check passed the final native rerun `20261227T145622826Z-8804-8dv37s`. Repo runs `20261227T145450305Z-96806-uhz3k6`, `20261227T145455063Z-96807-5ko01e`, `20261227T145549532Z-4709-9jyhss`, and `20261227T145549501Z-4710-gtpc94`.
- The four geometry tests passed, including the default A4 row demand. Repo run `20261227T145549724Z-4708-9roriy`.

The isolated compilation exercises the actual codec, PDF/PNG stream owners and geometry. The mounted Layout engine tests need a native compiler slot to verify complete end-to-end queue publication. Multi-page and sealed code were outside this patch.

## Mounted checks

The same independently generated [A4 fixture](./pdf-row-stream.md) feeds these ignored tests. Set `SEMIO_PDF_ROW_FIXTURE_DIR` to that fixture directory and run each exact selector with the normal managed Layout target. The tests now write their files only after seal verification.

- `original_image::tests::original_pdf_stream_preserves_full_sheet_image_and_mask`
- `original_image::tests::placed_card_pdf_stream_preserves_contain_and_mask`
- `original_image::tests::original_png_stream_hands_every_row_to_the_mounted_encoder`
- `original_image::tests::placed_card_png_stream_preserves_contain_clip_and_density`
