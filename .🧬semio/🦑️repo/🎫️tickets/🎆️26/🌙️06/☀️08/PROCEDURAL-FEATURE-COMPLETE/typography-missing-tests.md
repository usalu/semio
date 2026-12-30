# Typography test modules

Both declared test paths were absent from the source and Git history. Restored tests for bounded glyph probes, atlas state during a probe, matching probe and packed metrics, bitmap advances, carets, kerning and invalid UTF-8 byte boundaries.

The Rust tests share a language-neutral JSON glyph contract and schema. The portable oracle validates the schema with Ajv, computes ASCII widths, range widths and caret positions in SQLite using the authored 0.625-em bitmap advance, and checks the invalid UTF-8 boundary with a fatal decoder. The arithmetic result passed in run 20261227T000706046Z-56786-9i2jqy. Raster pixels, glyph shapes and the advance constant remain outside that oracle's coverage.

Tree-sitter parsed both restored files without syntax errors in run 20261227T000955351Z-64751-r5hrak. The Rust suite awaits native execution.
