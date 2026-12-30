# Offline PDF text recognition

The PDF editor has a text rendering operation and cancellable owned jobs. The feature still needs a raster-input boundary, a recognizer, a review surface, and an owned command to apply the reviewed text to the source document. The first release slice handles text-free scanned pages, with explicit English or German selection and one active page at a time.

## Recognizer and asset ownership

Tesseract.js can run the Tesseract engine in a browser Web Worker and return structured word geometry. Its worker, core directory and language data can all be supplied from local paths. It accepts images, so the existing PDF page renderer should supply the page raster. Application code should consume repository-owned recognition types through an adapter, with no Tesseract type on the artifact or host boundary. [Tesseract.js local installation](https://github.com/naptha/tesseract.js/blob/master/docs/local-installation.md) · [Tesseract.js API](https://github.com/naptha/tesseract.js/blob/master/docs/api.md)

Pin the worker, core and selected traineddata at build time. Keep their license and attribution beside the packaged assets. Include both core capability variants needed by supported browsers. Same-origin digest-addressed assets can load when the recognition tool opens. The browser build must pass an offline request audit with all outbound traffic blocked. The fast Tesseract trained models are published under Apache 2.0. [Training data](https://github.com/tesseract-ocr/tessdata_fast) · [Training data license](https://github.com/tesseract-ocr/tessdata_fast/blob/main/LICENSE)

Use one bounded worker per active recognition lane, release it on cancellation or idle retirement, and report initialization and per-page progress. The official performance guidance warns about memory from large worker pools and recommends delaying asset loading. A scan should preserve a suitable image scale within the renderer's explicit size and pixel budget. [Tesseract.js performance](https://github.com/naptha/tesseract.js/blob/master/docs/performance.md) · [Input quality](https://tesseract-ocr.github.io/tessdoc/ImproveQuality.html)

## Application contract

- Begin binds an operation, the exact page identity and revision, the chosen recognition language, raster size and its pixel-to-page affine. Release the raster with its worker.
- Review validates finite in-raster word boxes, source order, permitted text and confidence range. Paint the boxes in the existing page view. Let the user correct or remove each suggestion. Editing or replacing the page invalidates the result.
- Apply rechecks the operation identity and page revision, then associates the reviewed words with one undoable command. Preserve the source bitmap and existing crop and rotation. The emitted text uses invisible rendering mode and has an explicit font mapping for search and extraction.
- Cancel invalidates the operation before releasing the worker. Reject late results for the retired revision. The user can retry with a new operation.
- Keep the first slice on pages without extractable text. Pages with existing text need a deliberate replace-or-merge contract and a second acceptance suite.

The neutral geometry vectors cover an unrotated crop and a rotated page based on the actual raster-to-page affine. PyMuPDF independently checks the mapping in both directions. The end-to-end gate also requires one exact raster comparison before and after the edit, independent Unicode extraction in both languages, selection bounds, undo, reopen, Save, and cancellation before applying any page mutation. Recognition and the application control remain open.

The two affine cases passed MuPDF in both directions. The MuPDF reference scanned PDF extracted its invisible text with both MuPDF and pypdf. Its raster bytes matched before and after the layer was applied.
