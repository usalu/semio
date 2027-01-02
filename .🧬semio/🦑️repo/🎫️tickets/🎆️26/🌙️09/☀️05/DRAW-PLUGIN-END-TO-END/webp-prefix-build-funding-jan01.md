# WebP prefix construction funding

VP8L `CODE_START` and `CODE_BUILD` now quote prefix-table writes and work independently of the ordinary 1 KiB decode chunk. The shared `Code` helper bounds writes for alphabet symbols, lookup clearing and population, and the published code; the work quote bounds both alphabet scans, output placements and fixed tree work. WebP adds source-read work separately. The maximum green alphabet has 2,328 symbols and its table-construction work quote is 9,952 units before source-read work, below the natural verifier limit of 16,384 by itself.

The neutral `build-budget.txt` fixture represents a complete 2,328-symbol tree. Rust regressions cover helper quotes and the actual VP8L build phase; their native compilation and execution remain pending. An independent Python fractions check proved the fixture has Kraft sum one and checked its work ceiling (`20270101T180416147Z-84854-vs7j2b`). Python zlib independently decoded the existing shared fixed-deflate prefix fixture (`20270101T180339253Z-83071-kkmzx0`). The independent Rust grammar parsed the five changed Rust sources (`20270101T180425122Z-85199-jm7plb`); this is not a type check.

The unrelated single-prefix arena and cache initialization work is concurrently owned by the coordinator. No duplicate native build was started.
