# ZIP stream

The TypeScript bundle imported a missing stored ZIP stream. The stream emits local headers, bounded payload chunks, data descriptors, central directory records, and the ZIP32 ending. It maintains CRC-32 incrementally and rejects invalid state and ZIP32 limits. The existing bundle fixture exercises empty and UTF-8 entries, deterministic output at different step sizes, exact archive size, and extraction through fflate.

The existing test initially failed because the stream module was missing. The live Rust twin and direct copies in the searched replicas were also absent.

The focused Bun bundle fixture passed: 2 tests and 1,111 assertions, including independent fflate extraction. Strict TypeScript leaf compilation passed.

The Rust twin emits the same stored records, caps payload chunks at 4,096 bytes and rejects ZIP64 sentinel values, matching the native reader. A small isolated rustc test verifies incremental CRC, headers, state guards and size. An fflate extraction of its output and a byte-for-byte comparison against TypeScript both passed. The full native bundle fixture was not run.
