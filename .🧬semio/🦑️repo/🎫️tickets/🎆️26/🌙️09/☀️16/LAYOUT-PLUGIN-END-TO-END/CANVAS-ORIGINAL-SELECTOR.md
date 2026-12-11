# Canvas Original Selector

Layout mounted canvas turns its display list into host layer JSON. Existing React and WGPU image paths consume data URLs; a link without a PNG proxy becomes a placeholder. Their current layer contracts do not open a document original. The renderer asset fetch machinery is URL-oriented and cannot provide document authority.

The framework document-original selector schema admits a nonempty link ID bounded to 256 UTF-8 bytes and a canonical lowercase blake3 address. Its Rust and TypeScript implementations share a language-neutral fixture. Layout now puts the validated selector and placement on the placeholder layer from the document snapshot; no path or external URL becomes authority. The host must still bind the selector to its current typed document owner and confirm the Store OriginalOpened hash before reading pages or displaying pixels. Neither renderer currently consumes this selector, so this milestone does not render picked images yet.

AJV plus an independent UTF-8 length check and the TypeScript implementation passed the fixture. The Rust selector fixture and Layout projection tests were added but not run. The remaining production work is a bounded, cancellable owner-scoped original read, image decode/cache with lifetime tied to the mounted document and both renderer paint paths, and an end-to-end rendering test.
