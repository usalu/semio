# Canvas Runtime Asset Custody

The actual by-value installer previously leaked all seven incoming buffers on malformed input. A native counting-allocator extraction reproduced seven retained 4 KiB buffers in 20261210T234317840Z-30163-rgw3b2. The current installer, with real OnceLocks and stub font/icon parsers, passed malformed and already-installed rejection with zero retained input buffers; one successful install retained six font buffers and discarded the parsed icon bytes; a subsequent retry retained none. Eight simultaneous installers produced exactly one winner and six retained buffers. Run 20261210T234416807Z-31521-62pamr.

The neutral cases matched a separate SQLite ownership model in 20261210T234427533Z-34622-kaqt9e. The extracted installer and allocation behavior are real native Rust; parser behavior is modeled and no workspace or Wasm build was run. Generated source and binary were removed; the standalone input remains canvas-asset-custody-actual.cjs.
