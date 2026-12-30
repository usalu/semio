# Bounded text and image export work

The retained plain-text export reads one selected page per worker step and publishes progress between pages. It keeps page order, the form-feed separator, blank-page newlines and the existing file names. The retained route refuses over-limit text before adding the page that would exceed the segmented download's existing byte limit. The synchronous route uses the same text accumulator. Image extraction now writes the queue for the current page before inspecting the next page. It keeps cross-page XObject deduplication and the original output order.

Both source regression checks failed before their respective changes and passed after them. pypdf and PyMuPDF agreed on the words and placed image resources of an unsigned three-page fixture. The four selection vectors include reverse order, a blank page, a one-page file and reused image resources. The pinned Rust compiler parsed the product source and type-checked the extracted text accumulator with code generation disabled. The new native tests cover progress, file bytes and incremental image-queue behavior. The native tests and live export checks still need the fresh release.

- [Selection and expected outputs](paced-export-vectors.json)
- [pypdf and PyMuPDF check](paced-export-oracle.py)
- [Text progress regression](text-export-paced.test.mjs)
- [Image queue regression](image-export-window.test.mjs)
