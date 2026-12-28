# Managed Stdio component verification

Run `20261228T034225825Z-66735-5do9jh` admitted 735 source configuration units and compiled 791 units with 490 cache reuses. The managed release component-model output contains a 122,163,159-byte WebAssembly component, a prepared-actor record, a semantic descriptor, and a source-provenance receipt.

The receipt identifies `stdio 0.1.0`, `wasm32-wasip2`, and the release source tree `b0ebe51e753ed5d1a260390df39ec7374cc33dec9e0fc339b7fc81be82cbbf13`. The current descriptor reports browser channel 28. Independent reads verified the component and the semantic descriptor SHA-256 values against the receipt. The emitted artifact definitions include `s.stdio.txt`, and the composer entries contain its read relationship. The earlier failure to emit the standalone descriptor is resolved on this captured source. The raw component and descriptor remain separate from the final installed browser module.

The compiler proceeded to browser materialization. At 05:02 UTC the optimizer was waiting for a 4,494 MB Wasm admission, and the final module receipt was still pending.

At 05:06 UTC, the Binaryen optimizer was confirmed running under the Stdio build process.

At 05:13 UTC the managed Stdio browser build exited 0 after 11 artifact stages. It stored release component product `125501ee4c5c` with zero failures. The canonical module directory `.cache/b/p/m/browser/release/modules/🗄️stdio` contains the descriptor pair, provenance, transpile inventory, bridge and optimized core. The 82,981,766-byte optimized main core is smaller than the 122,067,580-byte linked main core. The module receipt agrees with the verified raw component and descriptor digests.

The local Pages candidate still needs the corresponding current GIS browser receipt and both managed site bundles before the two-plugin HTTP and browser gates can run.

At 12:43 UTC an independent streamed check matched all 41 files and 87,471,306 bytes of the retained Stdio module to its browser receipt's listed sizes and SHA-256 digests. Both managed receipts were present. Run `20261228T124331705Z-96603-ut6waw` recorded zero differences after repository storage recovery.

Run `20261228T132122015Z-18054-7o9n6v` also checked the exact file roster against the internal artifact manifest, outer browser receipt and actual directory. The two receipts and the component receipt agree on the browser owner, Stdio release profile, source tree and provenance digest. The Vite-facing `.semio-artifact.json` is present and lists the same 41 files as the external receipt.
