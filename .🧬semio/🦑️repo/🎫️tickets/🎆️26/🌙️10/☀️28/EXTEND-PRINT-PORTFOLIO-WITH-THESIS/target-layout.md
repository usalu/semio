# Tectonic Target Layout Regression

The first actual private publication reached material preparation and rejected the pinned x86_64-unknown-linux-musl target. Artifact Request schema admitted only hyphen-separated lowercase alphanumeric tokens, while three authored platform targets contain an interior underscore.

Added neutral layout vectors for every authored distribution and malformed underscores/path separators. The existing AJV/SQLite layout test and new actual host-manifest parity test failed before changing the schema. The target pattern now admits interior underscore-separated alphanumeric pieces within hyphen-separated components, while rejecting leading/trailing/doubled underscore, doubled hyphen, slash and uppercase. Existing maximum length remains64 and no source/path authority changes.

All seven authored distribution rows are covered: macOS arm64/x64, Linux arm64/x64/arm/ia32, and Windows x64. Full artifact suite passes7tests/177assertions after the fix. Changed files are artifacts schema, neutral fixture corpus and existing test module. No network or compiler was launched by this fix.
