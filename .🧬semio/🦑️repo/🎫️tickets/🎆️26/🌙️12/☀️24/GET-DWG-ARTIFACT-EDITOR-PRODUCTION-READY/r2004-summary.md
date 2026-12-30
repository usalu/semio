# 🗒️ AC1018 SummaryInfo section

Added a standalone R2004 SummaryInfo encoder: eight RS-length, NUL-terminated codepage strings, editing time, Julian dates, property count and pairs, and two zero reserved fields. It reuses the lossless inline-text byte conversion and rejects unsupported codepages, NUL, unrepresentable characters and strings or property lists exceeding RS limits. The global AC1018 whole-file writer guard remains unchanged.

The neutral r2004-summary.json fixture specifies 82 expected bytes. A separate DataView and WHATWG Windows-1252 oracle parsed and verified every field, terminator and trailer. The Rust regression compares exact bytes against the fixture, round-trips through the existing reader and checks unrepresentable and oversized input. Focused repo test-rust request g49:120 remains pending; no passing native test or full-file writer is claimed.
