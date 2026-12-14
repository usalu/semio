# Deflate Restart Credit

`IssuedDeflatedEntry::step` checks its quoted work and records one work unit before calling `OwnedDeflate::begin_emit`. The prior restart quote was one, and `begin_emit` checked the allocation grant but restarted the encoder and changed the CRC and phase without recording its own work. Standalone fixtures also called it directly.

The private successor `bim-framework-deflate-restart-credit-delta` records one compressor work unit before mutation and quotes two total units for the ZIP restart. Existing portable stream vectors gain a zero-work denial and one-work retry check. Exact manifest SHA-256: `32670d2dd90f1e820eb662714b9d2514ccb916c3193eb1e7ecd8caec43d44eba`.

The repository wrapper could not find rustfmt for a syntax check. The fixture and source remain uncompiled and the zero-work fixture helper must be checked in the normal controlled test environment. No live source was edited and no Cargo build was started.
