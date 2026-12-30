# PSD ZIP prediction scanlines — 2026-12-28

ZIP prediction previously corrected every inflated row of a channel in one step. The decoder now marks the inflater complete, retains the prediction cursor and reverses one scanline at a time, accounting each corrected row against its existing step budget. One scanline remains the minimum unit, so this is not yet a strict arbitrary-byte budget. Empty channels and previously completed channels still settle normally.

Added neutral 8-bit and 16-bit wrapping fixtures, generated independently by the Python PSD writer, a Rust per-row parity law and a focused real-decoder state test that expects yielding between scanlines. The test target includes the text fixture in its source cache inputs.

A tiny direct rustc harness extracted the exact live correction functions and passed both Python-oracle fixtures, checking one-row cursor increments and untouched future rows (run 20261228T102714576Z-47327-22jfv8). The Python writer reproduced all 18 fixtures byte for byte (20261228T102752614Z-48587-qbodrb); the changed Rust files parse (20261228T102824448Z-49608-3ckc4l). These checks validate the isolated row operation only; they do not prove the decoder state machine or real-framework build.

The existing one-job native harness remains in the capacity queue. Its full real-framework codec suite, including the new decoder-state test, has not yet run. This change does not solve whole-input borrowing, metadata planning, RLE rows, full composite splitting or scoped bounded retirement, and no editor bridge is mounted.
