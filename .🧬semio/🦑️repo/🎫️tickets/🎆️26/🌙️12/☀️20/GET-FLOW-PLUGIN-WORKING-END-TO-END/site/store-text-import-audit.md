# Store text import in retained emitter cut

The genuine emitter failure in retained cut `0ca7a7ccdef8` cited missing `parse_decoded_document_spr` and `ParsedDocumentText` in Store engine's close-host/drop/pair-merge module. The frozen module lacks the import; live peer source already contains the exact canonical `use semio_os_store_text_io::text_format::{parse_decoded_document_spr, ParsedDocumentText};`. Both names are public reexports from text-format, and the engine has a direct text-io dependency. No duplicate parser or import was added.

The actual Rust source reader measured live Store engine at 256,208 bytes, 11 files and 3,550 active lines for host and WASIP2 cfg in run 20261227T124104171Z-90317-di6xlm, below the declared 262,144-byte, 32-file and 4,000-line boundary in these observations. Generated-owner accounting and actual compiler success remain to be verified by the real build. No build was started by this audit.
