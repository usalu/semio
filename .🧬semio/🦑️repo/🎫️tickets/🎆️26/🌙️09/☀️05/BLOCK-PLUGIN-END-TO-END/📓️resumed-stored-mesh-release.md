# December 29 stored-mesh release evidence

The resumed check used the current Pages checkout and the independently built F8 candidate left by the other chat. Their publisher receipts differ. Neither was modified or promoted by this check.

## Mounted Block evidence

- The F8 candidate `e7ac1cc00cbf4013d60602ab2844d614081a3e45cdca85514f4294b62119e56b` passed the mounted Chrome stored-mesh journey on both Block 3D and Block 5D in `20261229T111133128Z-25969-rvofhe`. Each route imported the same 1,440,388-byte, 120,000-vertex GLB through the public picker, previewed it, exported an AP1 archive and reopened it in a fresh browser context. The archive contained byte-for-byte identical geometry. A separate library record held the complete verified tree before reload, and the same mesh rendered after reload.
- The current Pages checkout `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d` has 305 verified files totaling 109,994,046 bytes. Both routes picked the GLB and reopened the portable archive in a fresh context. Neither route recorded a current browser library entry and full mesh roster within the durable save gate, so the checkout failed the persistence smoke. Runs `20261229T111029337Z-22731-4htx10` and `20261229T111056484Z-24254-dj3wxu`.
- The smoke originally used an older archive reader and requested reload before the library had confirmed the saved record. It now uses the actual AP1 reader, checks the exact GLB by an independent Noble BLAKE3 root and Three.js geometry decoding, and waits for the current IndexedDB head and all attachment hashes. The refreshed smoke reports per-route failures and shows the actual surviving view on preview timeout.

## Puzzle release gate

The `stored-mesh-catalog` scenario requires both receipt-checked Puzzle consumers. It uses the same mounted Block picker, exact archive reopen and reload, exports the selected representation from the reopened app, compares the ZIP attachment byte-for-byte and requires fresh Puzzle 3D and 5D contexts to place the exact stored reference. The 5D scenario also checks the board position for the placed object. The external fixture validates both catalog structures and rejects changed attachment bytes and raw stored URLs in the portable manifest. CLI and independent fixture evidence is `20261229T110707467Z-12806-ljx86u`.

The complete Puzzle scenario remains unrun. The available Block portable producer profile still caps each GLB at 750,000 bytes, below this fixture, and no matching managed Puzzle browser consumers were found in the release cache. F8 has documented two-tab issues and outstanding native gates, so its successful mesh smoke alone does not establish production readiness. See [the coordination record](./📓️release-2026-12-28-native-build.md). The previous December 28 release and watcher PIDs were absent on resumption.

## December 30 repeat

The same still-available F8 candidate and receipt `e7ac1cc00cbf4013d60602ab2844d614081a3e45cdca85514f4294b62119e56b` passed the current `stored-mesh` Chrome journey again (`20261230T004334715Z-43646-4r17o7`). Both Block3D and Block5D picked the 1,440,388-byte GLB, exported byte-verified AP1, reopened it in a fresh context, saved its complete blob tree, and recovered the same reference after reload. This is a repeat of the legacy retained-mesh archive lifecycle only: no Puzzle consumer, retained catalog export, raw BRep or current guest is established, and the candidate was not promoted.
