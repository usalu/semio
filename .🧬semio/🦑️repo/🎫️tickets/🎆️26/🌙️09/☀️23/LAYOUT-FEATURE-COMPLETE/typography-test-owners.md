# Typography test owners

Restored the missing packing and glyph-probe cfg(test) modules after the active production cut was sealed. Packing uses the seven shared shelf vectors to check successful alpha/RGBA placements and unchanged state on refused placements or overflow. Probe tests cover invalid/device-size bounds, no atlas retention, retained glyph parity and eight Chromium advance rows across the sans and mono corpus.

The shared shelf vectors pass the independent SQLite oracle (run 20261226T194053045Z-72489-sva921), and the owned Rust tokenizer reports balanced delimiters (run 20261226T194100614Z-72760-3t305f). The requested no-contention constraint prevented native compilation or execution; rustfmt was waiting for capacity and was canceled. These Rust tests still require a scoped native test run.
