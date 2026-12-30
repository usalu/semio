# Named MCID figure fixture

The generated one-page natural PDF uses page-local Resources/Properties/P0 = << /MCID 0 >> and /Figure /P0 BDC around a red image XObject. The structure tree has a Figure with /K 0, the page reference and Alt “Red sample”; the catalog has title, language and MarkInfo. Pypdf verifies the exact BDC operands, resource MCID, XObject and structure reference/Alt. PyMuPDF independently opens the page, finds one image and confirms a red rendered pixel. A mutated MCID control was rejected. This is a focused physical PDF fixture, not a full PDF/UA-conforming file or conformance claim.

In the mounted Accessibility panel, uncovered_images produces pdf-accessibility-images-0 for an image with no matching figure/MCID. A useful candidate assertion is: figure row 0 is visible with Alt “Red sample”, image 0 is actually rendered/identified, and no uncovered-image row is shown. named-figure-journey-draft.ts stages the figure/Alt and missing-row checks in English and German; it is not sealed and does not yet independently assert that the guest rendered or retained the image. Thus a dropped image could produce a false pass: a candidate-bound positive image rendering/object witness must be added before treating it as acceptance. The panel/window selectors are unverified.

The fixture passed the two-reader checks and the draft parsed with Bun. No browser/build or product change was made. PDF 32000-1 §14.6.1–14.6.2 and §14.7.4 describe named /Properties and MCID ([ISO 32000-1:2008](https://opensource.adobe.com/dc-acrobat-sdk-docs/standards/pdfstandards/pdf/PDF32000_2008.pdf#page=561)).

## Paired candidate-sealed follow-up

named-figure-sealed.ts <site> <seal> <fresh-run> stages independent EN/DE sessions for matched MCID 0 and unmatched MCID 1. Both fixtures are byte-identical except the single page-local /MCID digit; their MuPDF rasters were independently byte-identical. Both must expose the same Figure and Alt. The matched case requires no uncovered row; the unmatched case requires the exact localized “images without a figure tag on page 1: 1” row. The latter establishes that the app itself identified the image, preventing a mere dropped-image result from making the paired case pass. This does not independently prove raster rendering in the browser or full PDF/UA.

The terminal rechecks the seal, validates all four ordered results and clean console, hashes each physical input, and checks each pair differs only at the MCID byte. Fixture pair/identical raster, Bun parse and physical receipt/symlink tests passed. No browser/build ran; actual panel, parsing and row behavior remain unverified.

## Alternative-text edit and reopen

named-figure-edit-sealed.ts <site> <seal> <fresh-run> stages EN/DE Accessibility panel edits through the embedded Figure 0 Alt field, commits with Tab, Saves, reopens, verifies the field value and Saves again. The terminal binds the three PDFs per locale and the exact site. Pypdf verifies the Figure role, changed Alt, integer K and page reference, named page property/MCID and one image Do; MuPDF independently reads the Figure role/Alt/K and confirms one page/image and identical full rendered pixels. Link identity is semantic, not fixed object numbers, because a valid writer may renumber objects.

An independently produced pypdf Alt-only edited control passed both readers and the neutral evidence test rejects unchanged Alt, pixel drift, wrong MCID, no reopen and console errors. Bun syntax passed. The fixture contains one figure; this tests the specific linkage and visual properties, not exhaustive equality of every document dictionary or a multi-figure non-target Alt. The panel field selector and actual commit/reopen remain unverified; no browser/build/product edit was run.
