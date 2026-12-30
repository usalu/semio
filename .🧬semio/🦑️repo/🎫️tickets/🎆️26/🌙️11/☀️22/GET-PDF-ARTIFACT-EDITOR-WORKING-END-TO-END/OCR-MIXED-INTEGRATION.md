# OCR mixed-document integration and acceptance

## Fixture and verified reference model

`ocr-mixed-contract.py` constructs a three-page PDF: page 1 has existing selectable text and a scanned image on the same page; page 2 is an English image-only scan; page 3 is a German image-only scan. Its scans and independent word geometry come from `ocr-offline-fixture.py` and `ocr-offline-cases.json`. The current proof uses known fixture words as reviewed proposals; it does not call the recognizer or the editor.

On the prepared fixture, both MuPDF and pypdf verified extraction and the presence of the source images. The model skips the mixed page, adds invisible searchable text to the two image-only pages, and verifies both languages with both readers. MuPDF confirmed identical page raster samples across the entire document and matching fixture word geometry; the mixed page’s text and word positions remained unchanged. A simulated cancel discarded a proposal before any mutation and left source bytes identical. Repeating the model skipped all pages with extractable text and left the already-applied bytes identical. `🗑️generated/ocr-proof/mixed-result.json` contains the results and hashes. The ticket-local Python script completed successfully with three pages.

This is a contract example, not evidence that the actual UI, OCR, document save, operation cancellation, or repeat behavior already works. The English/German recognized text is not established by this check.

## Minimum product path

1. **Schema and operation ownership.** Define a language-neutral request with explicit language, document/page identity and exact source revision; a raster request returns bounded pixels, dimensions and a pixel-to-page affine. Each OCR operation has a unique identity and an owned cancellable lifecycle. Its result contains ordered words, finite in-raster boxes, confidence and the bound source revision. Put recognizer-specific types behind the adapter.
2. **Eligibility and local recognition.** Classify each page against the bound revision before dispatch. For this first slice, pages with any extractable text—including mixed text/image pages—are ineligible and are reported as skipped; image-only pages are eligible. Run one bounded worker and use explicitly selected, locally packaged language data. Preserve page order and report per-page initialization and progress. OCR of image regions on mixed pages needs a separate region/deduplication contract and is not claimed here.
3. **Review and apply.** Present recognized words and their boxes for correction or removal. Recheck document identity, page revision and operation identity at apply; reject stale or cancelled results. Validate bounds and affine, encode reviewed text with an explicit Unicode-capable font and invisible rendering, and apply through one undoable event-backed command per accepted operation. Do not rewrite or replace the source image, native text, crop or rotation. The presence of extractable text after apply makes a subsequent first-slice attempt skip the page.
4. **Cancel and retire.** Invalidate the operation before stopping its worker and releasing its raster. Ignore late worker replies, including those arriving after a new operation starts. Cancellation before apply must leave document content, revision and undo history unchanged. Cancellation after a committed apply must not silently roll it back; Undo remains explicit.
5. **Offline asset and execution boundary.** Pin the worker, core variants and selected language models, preserve licences and integrity checks, and test with outbound network blocked before creating the worker. Use the existing renderer and capacity/cancellation contracts rather than adding a synchronous full-document loop.

## Real UI acceptance gate

Use the generated source PDF unchanged, capture its bytes, page count, independent extraction, page raster samples and first-page word boxes before opening.

- Open the three-page file, choose English for page 2 and German for page 3, and request recognition. Assert page 1 is visibly and explicitly skipped, its existing text stays selectable, and progress and cancel remain available while work is pending.
- Cancel once after recognition begins but before Apply. Deliver or simulate a late result for the cancelled operation. Verify no review/apply result appears, no document revision or undo entry is added, Save remains possible, and independently compare all saved page rasters, image contents and selectable source text to the original. A no-op save may legitimately alter PDF serialization, so byte identity is required for the in-memory model, while UI acceptance checks semantic content and visual pixels.
- Start fresh operations, review the correct English and German words, and apply. Independently validate Unicode extraction with MuPDF and pypdf, word order and nonempty sensible selection rectangles within expected scan bounds. Compare all page raster samples with the original, verify the existing mixed-page text and image remain intact, and check one Undo restores the prior semantic state and Redo reapplies it.
- Re-run OCR after apply. Assert the two now-searchable pages and mixed page are reported as skipped, with no duplicate extracted words or additional undo event. Save and reopen; repeat the independent text, geometry, image and raster checks. Confirm another repeat remains a no-op after reopen.
- Change a page or replace the document while a result is pending. Assert Apply rejects the stale revision; late success or cancellation from the previous identity cannot affect the replacement. Exercise the same cancel path while offline with network requests blocked.

A passing reference fixture is necessary but does not close this gate. The real recognizer accuracy, UI, revision checks, Undo/Redo, host lifecycle, memory, browser-offline run and final Save/reopen remain pending.

## Running the reference

The existing ticket-local MuPDF/pypdf environment and `🗑️generated/ocr-proof` assets are required. First run `ocr-offline-fixture.py` with that directory as its argument, then run `ocr-mixed-contract.py` with the same argument. The scripts write only under the supplied generated directory. The reference does not invoke Tesseract or require the queued OCR worker grant.
