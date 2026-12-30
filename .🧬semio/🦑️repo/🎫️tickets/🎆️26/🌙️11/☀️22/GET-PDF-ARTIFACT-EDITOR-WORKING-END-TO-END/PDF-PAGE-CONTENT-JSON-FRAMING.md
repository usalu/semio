# Compact JSON array framing controls

`page-content-json-framing-vectors.json` describes empty, one-operation, escaped control/quote and Unicode, nested, and 1,025-operation dense arrays. `page-content-json-framing.test.cjs` verifies SHA-256 over streamed opening bracket, comma-separated compact item bytes and closing bracket against the whole compact array. It independently compares byte lengths and hashes against `page-content-json-framing-oracle.py`, which uses Python JSON and hashlib. All five vectors passed with Node and Python.

These generic vectors validate framing and UTF-8 agreement for the represented JSON values; they do not prove the actual PDF canonical JSON writer emits the same item representations, field order, float rendering or escaping. Exact Rust parity with the repository writer and real `PdfContent` remains a separate required test. No product files or builds changed.
