# OCR invisible text: native mutation and Save

## Evidence and bounds

The native operator schema already has `PdfOp::SetTextRenderingMode { mode: u32 }` (`🧬️schema/📸️snapshot/📐️model/🖋️content-operators/🦀️.rs:86`). The content writer serializes this as `Tr` and serializes ShowText as font-encoded `Tj` (`🔨️modules/🖋️content/🦀️.rs:629–635, 746–795`); the editor scene explicitly does not paint mode 3 (`✏️editor/🖼️page/🗺️scene/🦀️.rs:220–229`). This establishes the existing typed operator and writer path, not an end-to-end OCR Save proof.

`isolated_page_content` (`🖼️page/🧮️content-ops/🦀️.rs:8–24`) checks balanced graphics Save/Restore and wraps unguarded original page operators in Save/Restore, returning the initial page graphics state before appending. The clipboard text writer (`🖼️page/📋️clipboard/🦀️.rs:470–504`) is an existing `q BT Tf Tr Tm Tj ET Q` precedent. The geometry interpreter treats text rendering mode as graphics state; BeginText resets text matrices but does not reset render mode (`🧭️geometry/🦀️.rs:91–107`). Therefore every inserted OCR text block must explicitly set mode 3 and restore state with Q; relying on BT or ET to reset Tr is incorrect. Verify text-object nesting and all other malformed source conditions before modifying; the existing isolation helper alone checks only graphics-stack balance.

## Typed transaction sketch

Implement one admitted OCR-apply command in the PDF editor schema, with document identity, pinned revision/page identities, pixel-to-page affine, ordered reviewed words and bounds. It rechecks eligibility and revision at the owner immediately before committing. Cancel, mismatch, invalid boxes, unavailable fonts and empty proposals publish no mutations or history. Limit and consume word count, text bytes, font work and page content in paid, cancellable steps; the current helper clones whole content and `SetPageContent::between` computes splices synchronously, so using those directly on arbitrary large pages is not a bounded implementation.

For each accepted page, stage one stable new OCR-owned font resource with a real encoding and complete ToUnicode mapping for all reviewed characters; reuse the repository embedded font/subset and codec interfaces, but do not assume `ensure_font` alone proves reversible Unicode extraction. `ensure_font` (`🧮️content-ops/🦀️.rs:27–52`) may select or grow an existing font, and `map_unicode` handles a narrower directional case. Refuse unavailable mappings explicitly; never replace or grow a source font in a way that changes existing text. Validate emitted code→Unicode round trips, widths and ToUnicode before publication, including German accented characters.

Build the page program from its existing isolated content, then append one isolated group in reading order:

    Save; BeginText; SetFont(OCR font, size); SetTextRenderingMode(3);
    SetCharSpacing(0); SetWordSpacing(0); SetTextRise(0); SetHorizontalScale(100);
    for each word: SetTextMatrix(mapped position and orientation); ShowText(logical Unicode);
    EndText; Restore.

The sketch is structural, not a paste-ready implementation: compute baseline and per-word scale from actual staged font ascent/descent and glyph advance, transform the raster box corners through the full affine (including crop, page rotation and user unit), validate finite nondegenerate transforms and fit selection geometry. Set every text parameter that could inherit, and ensure the bounding/word ordering contract is explicit. `PdfTextString::Text` is encoded through the selected font codec by the content writer, not UTF-8 bytes copied into a PDF string. Do not write white text, fake glyph codes, an image replacement, or a full new page.

Publish `SetFont` and one `SetPageContent::over` per affected page as one owned tool transaction through `Emit::commit_transaction` or the admitted one-step tool-machine equivalent (`📜️declaration/📨️emission/🦀️.rs:66–73, 713+`). A plain vector is not evidence of one history row. `SetPageContent` (`🧬️schema/🧬️mutations/✏️set-page-content/🦀️.rs:22–26, 89–100, 141–174`) has base/result content digests, checked splices and inverse; the transaction must also inverse font changes and atomic admission must reject stale page/document revisions. Confirm one Undo/Redo restores all pages and font ownership, with no intermediate partial publication.

## Save and proof gate

Native incremental Save (`✏️editor/💾️native-save/🧷️increment.rs:409–466`) compares lifted original pages with typed pages, detects references to new fonts, and reconciles/grafts their resources. This is a plausible existing route for the typed program and staged font; it is not proof every OCR font or imported PDF is admitted. On the compact exact-graph proof path, `💾️native-save/🔏️proof.rs:196–199` currently limits checked fonts to a narrow Type1 form and requires `to_unicode.is_none()`; `🧱️program.rs:401–450` refuses shape/semantic proof failure. Route selection may avoid that proof for some source PDFs; do not assume it does. Add bounded semantic proof and graph lowering for the actual OCR font/ToUnicode resource when required, preserving all original resources and loss semantics. Fail closed if no safe path exists.

A true integration test must run the same owned command, save, reopen, extract with both MuPDF and pypdf, compare word geometry and full-page pixels, and test visible text before and after the inserted group (including inherited nonzero Tr). Assert ToUnicode/encoding for English and German, one history transaction, inverse/redo, stale and cancelled refusal, image/resource preservation and mixed-page skip. Exercise both incremental and compact Save routes, supported and refused font cases, and repeated OCR after reopen. `ocr-native-mutation-cases.json` is a neutral proposed contract; its reference operator-isolation and affine checks pass in a lightweight Node model. It does not execute the PDF editor, Save, font codec, history, recognizer, or either reader.
