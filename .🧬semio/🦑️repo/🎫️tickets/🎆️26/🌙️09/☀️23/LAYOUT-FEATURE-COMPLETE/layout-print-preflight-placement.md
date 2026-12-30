# Print color preflight placement

An RGB warning previously carried the link ID as its frame ID. Activating the row tried to frame that ID on the canvas and could fail. A warning now targets the first visible placement in document and paint order. Hidden frames do not take precedence. An unused link still produces the existing document-level warning for a print target. Document-level notices have no canvas focus action in either the row or its context menu.

The language-neutral fixture covers a hidden frame, a hidden layer, a repeated Image, an image card, an unrelated placement and an unused link. SQLite independently selects visible placements in the authored order. The old Rust report disagreed with that result in `20261228T070537075Z-95719-bbvtob`. The hidden-layer case also reproduced the wrong target in `20261228T070843517Z-4469-qsqncv`. The extended seven-placement case passed in `20261228T070912859Z-5591-kzqawc`. The mounted panel fixture also checks the actual focus target in English and German. That mounted run and release inclusion are pending.

The existing mixed preflight fixture also uses a genuinely undersampled placed raster. Its old nominal low-DPI test image had enough pixels for its authored dimensions.
