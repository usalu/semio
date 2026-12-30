# Page labels across merge, replace, and extract

The old carry implementation performed page-label arithmetic in 32 bits and panicked when a continuous range crossed the maximum stored value. It also linearly searched and cloned the active label range for each page. The shared borrowed lookup now serves both thumbnails and carry operations, with binary search for sorted ranges and the existing last-match semantics for duplicate keys. The carry calculation uses wider arithmetic and only checks the stored width when it needs to emit a new range. A continuous range keeps its original start even when later labels are larger. A selection that would require a new, unrepresentable start returns a localized fault before the mutation bundle is applied. The model's existing stored start width is unchanged.

- The pre-change exact extraction panicked on addition overflow (`20261228T131852907Z-31353-od994g`). The updated extraction passed all six boundary, replace, and prefix-only cases (`20261228T132014011Z-38094-kludta`).
- SQLite independently reconstructed the six merged outputs. Pypdf and PyMuPDF read identical consecutive labels from the natural three-page fixture, ending at X-4294967297 (`20261228T132048871Z-40968-8rhrk6`).
- The shared lookup kept the twenty bilingual thumbnail cases green, including duplicate keys and long captions. The isolated 1,024 caption lookups across 60,001 sorted ranges took 340.5 μs (`20261228T132014009Z-38097-nzejsg`).
- PDF 1.7 defines the page-label number tree, numbering styles, and positive optional starting number. [ISO 32000-1 §12.4.2 and Table 159](https://opensource.adobe.com/dc-acrobat-sdk-docs/standards/pdfstandards/pdf/PDF32000_2008.pdf#page=383).

The focused checks cover the merged range calculation and captions. End-to-end editor import, replacement, and extraction remain pending the linked native and browser builds. Out-of-schema raw `/St` values during PDF lift are a separate issue.

## Raw number-tree indices

Standard lift, controlled lift, and COS graph projection now check that each raw number-tree key fits the canonical page index before using it. A negative key can no longer alias page zero, and an oversized key cannot wrap onto a real page. The old exact evaluation mapped -9223372036854775808 to page zero (`20261228T132324502Z-54773-avgnfb`). All 24 checked-route observations passed after the change (`20261228T132340145Z-55974-oqdwdu)). SQLite independently verified the eight integer vectors. Pypdf and PyMuPDF both rendered the expected labels in the natural two-page fixture with negative and oversized keys (`20261228T132357372Z-57291-4snh6q`).

The sealed label-browser fixture now includes those malformed key classes, with the oversized value chosen to wrap onto another sampled page in the old implementation. The fixture still matches the independent reader expectations. The evidence test rejected removal of the malformed-key observation after the red control and passed the updated physical-fixture and identity requirements (`20261228T132428300Z-60016-u8360y`, `20261228T132450646Z-61915-l47611`). The full editor browser test remains queued.

The carry and thumbnail excerpts also compiled to Wasip2 metadata (`20261228T132152757Z-46864-wj00rw`). The linked carry regression exercises production import planning, mutation application and refusal without snapshot mutation when replacement would need an unrepresentable new start. The native crate has not yet run it.
