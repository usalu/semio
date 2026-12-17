# XML snapshot source boundary

Browser cut `1b63fd1b9812` refused the XML snapshot Wasm source closure at 33 files against the 32-file limit. The current live manifest-aware audit `20261216T223443792Z-2705-d3q3x9` measured 39 files / 288,719 bytes for both Wasm and host libraries, and 64 files / 388,182 bytes for host tests; all exceed the default hard source boundaries. The audit uses `wasm32-wasip2` cfg without package feature flags. `20261216T223620691Z-3406-dzyvgv` additionally records each selected source.

The facade already reexports the separate document crate. Its own closure contains the text snapshot and controlled writer subtree, plus binary and SQLite codecs. A coherent additional crate extraction of the text writer or SQLite owner could reduce the closure; it requires careful treatment of facade snapshot dependencies and coordinated workspace dependency/lock changes. No product files or workspace locks were changed during this audit.

The emitter prepared-selection fixture failed before the existing schema constant appeared in `20261216T221946607Z-69290-hlxgnh`. The live schema subsequently contained the exact required values through a concurrent edit. The green retry was blocked first by detached dependency storage and, after remount, by a missing `🍎️image/🧩️shard` relative import (`20261216T223559001Z-3142-l0swro`); neither failure establishes a green test.
