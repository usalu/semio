# Streaming Core Metadata Stripping

The new core-module stripper checks the WebAssembly header, bounded u32 section and custom-name framing, UTF-8 names, and complete section extents. It accepts and preserves specification-valid padded integers and copies all retained sections byte-for-byte in 64 KiB chunks. It skips discarded section bodies, checks the input identity before publication, supports cancellation, and publishes through an exclusively created temporary file only after validation.

Pinned Binaryen 130 removes names starting with `.debug` and the exact names `name`, `producers`, and `sourceMappingURL` under `--strip-debug --strip-producers`. The focused suite passed three tests and 59 assertions, including language-neutral valid and invalid vectors, prior-output preservation, cancellation, large section copying, the JavaScript Binaryen library and the pinned native Binaryen. This is framing validation, not full instruction or semantic validation.
