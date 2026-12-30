# PDF page boxes and sparse selection

Layout's native PDF writer emits each selected sheet's exact point width and height in its MediaBox. Its page tree enumerates only the planned selected sheets in document order. The page selection contract accepts one-based ranges, deduplicates entries and exports in document order. For example, `4, 2, 4` exports sheets 2 and 4.

The live model stores page margins as layout guides. PDF artwork can occupy that area and the current model has no authored production bleed or crop-mark geometry. For ordinary page-sized exports, PDF's CropBox defaults to the MediaBox and its TrimBox and BleedBox default to the CropBox. Explicit production marks or bleed would require a separate physical geometry contract. [Adobe PDF Reference, page dictionary](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.7old.pdf#page=145) and [page-boundary semantics](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.7old.pdf#page=963).

## Reproduced defect and correction

A byte-cap error while writing a transparency form used the form's ordinal as the page ordinal. With a selection of sheets 2 and 4 and its first form on sheet 4, the error named sheet 2. Shared document sections could also report an unrelated page. The writer now resolves forms and images through their source plan item, ordinary page sections through their page ordinal, and shared sections through the document-level error. It captures the write's position before emitting so crossing the cap on a section boundary names the bytes' owner. This changes diagnostics only.

## Verification

- The production Rust method, extracted into a standalone compiler probe, failed on `FormBegin` before the fix with actual page 2 and expected page 4. Run `20261227T080907411Z-37018-fptyzj`.
- The same probe passed eight independent fixture cases after the fix, including form start and length, image bounds, page objects and shared PDF sections. Run `20261227T081018293Z-40277-o2r8m8`.
- PDF.js and Canvas consumed a neutral, independently authored reference PDF using the same fixture. They independently observed media sizes of 120 × 80 pt and 60 × 90 pt, detected the transparency form only on the second exported page, and sampled visible artwork in that page's 12 pt margin. Run `20261227T081018587Z-40279-bumf72`.
- The three touched Rust files passed a pinned compiler syntax check, with local absolute paths below 256 UTF-16 code units. Run `20261227T081017542Z-40278-k3tts8`.
- The export crate's new `sparse_pdf_selection_reports_the_resource_owner` unit test uses the same fixture. It was added for the next export crate test run. This verification used the standalone native probe and the PDF reader witness while the shared native lane was occupied. The sealed POC cut was untouched.

Run the lightweight proofs from the repository root with the ticket directory and Layout export directory bound to `TICKET` and `EXPORT`.

```sh
repo tools exec --light python -- "$TICKET/pdf-selected-page-rust-probe.py" "$EXPORT"
repo tools exec --light node -- "$TICKET/pdf-selected-page-oracle.mjs" "$EXPORT/📚️pages/🧪️tests/🔣️.json"
```
