# Raster Example Switching

Added the `emblem-study` example, labelled Emblem Study / Emblemstudie. Its authored Raster DSL has one 512×512 pixel layer referencing the existing Semio emblem. The example catalogue keeps Demo first, the resolver parses the new carrier, and the example loader materializes the existing emblem for both examples.

A native command test checks that the new document differs, contains one layer and an attached image, and switching emits a load-document effect. This native test still requires execution in the Rust suite. The focused Bun example tests passed (2 tests, 7 assertions); independent Python shlex and PNG IHDR checks confirmed the carrier identity, image reference and 512×512 extent.
