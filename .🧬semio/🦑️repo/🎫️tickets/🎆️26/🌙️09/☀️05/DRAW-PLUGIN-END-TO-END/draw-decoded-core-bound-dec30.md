# Attested Draw core size during release staging

The Draw pack already compared the staged WASM digest with its transpile receipt after staging. A compressed core could still be expanded in full before that comparison. The neutral regression reproduced acceptance in the generic stage when the precompressed file decoded past its supplied attestation.

The Draw startup roster now gives staging the exact native receipt's decoded size and digest for every selected core. Streaming decompression stops as soon as the output exceeds the attested size. A core with the expected size but a different digest is also refused. Raw core compression uses the same content check. Release tests verify both refusals happen before a promotion receipt exists. All 13 focused release and roster tests passed, and the controlled release passed inventory, temporary promotion, and installed-byte verification.

The managed Vite artifact now visible at the canonical cache path is dated December 28. It has no Vite source witness and shares the older raw component receipt. The [exact source comparison](draw-raw-component-freshness-dec30.md) found at least six Draw Rust files that differ from that receipt. The [optimizer audit](draw-release-wasm-optimization-dec30.md) records that the retained artifact omitted the browser optimizer. Its size and timing therefore do not establish the performance of a default optimized release.

The [touch command ordering fix](draw-touch-order-dec30.md) makes Done wait for Back to settle and preserves Cancel's interrupt behavior. Twenty-two mounted tests passed. Live device undo behavior remains unverified. The official build jobs were still in host memory admission and the previous preview remains in the Pages checkout.
