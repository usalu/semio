# Native fleet build-failure status

`repo fleet status --section=broken` now reads the authored per-origin crate boards in Rust. It applies the fleet store gate and the existing status-reader deadline, validates each board with the first-party schema validator, and retains the most recent checked result for each crate. Counts cover every selected crate. The row list follows the configured bound. Text output honors the display limit and both languages. A missing store retains its localized diagnostic and exit code.

The native reader consumes one board at a time. The TypeScript reader now also checks file type and bounds the read, so an oversized replacement or a special file cannot become an unbounded board read.

A neutral fixture compares overlapping checks, an unchecked report arriving after a failure, counts, origins and age rounding. A separate public Rust executable ran without a companion. Its selections matched the real TypeScript command for English and German text at two display limits, JSON rows and counts, valid boards, empty stores and missing stores. The TypeScript owner passed 21 tests and 140 assertions. The native neutral fixture passed. The executable proof is in [the process harness](verify-broken-status.mjs).
