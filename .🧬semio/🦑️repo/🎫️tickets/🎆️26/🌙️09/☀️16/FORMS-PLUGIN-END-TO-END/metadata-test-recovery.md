# Raster metadata test recovery

The newly arrived raster metadata Rust owner references `🧪️tests/🦀️.rs` behind `cfg(test)`, but both owner and test were absent on signed m17, g1-server, m14 and m18 at the check (`20261227T045612421Z-58242-4dpnnh`, `20261227T045612537Z-58243-vthcca`, `20261227T045612421Z-58246-sxoler`, `20261227T045612514Z-58244-p6dhg4`). No matching authored test could be restored.

A focused TypeScript check used third-party pngjs to create a valid 2×1 PNG and add a CRC-valid private tEXt chunk. `removeImageMetadata` removed the chunk and returned the original clean PNG bytes; pngjs independently decoded matching dimensions and pixels (`20261227T045650712Z-59746-ifaxgp`). This is one TS PNG case, not evidence of Rust parity, native tests, other formats or malformed input. No production source was changed and no compiler was launched.


## Recheck at 06:58 UTC

The local metadata owner exists with SHA-256 `9e2423167856d06cb354654d45fca0900f5261412d34aa4d6567025531fd7cc7`, and its Rust test and fixture remain absent (20261227T065855340Z-68608-s3g5iv). Signed g1-server and g1-m17 now both have an identical owner (`eb03942a28f0b77c0bde6725c8652bb7559c3db2d9bbf57a3aa5b79e93a7e9c9`), test (`81f49c0bf1d985c4b4de5d92851eeb9652365e43b737fb8dcfc98b8905578365`), and fixture (`72011b4053f7681ba6f204b547b94236b2b2c45dd892e8f586b2b0d9fff8c8c2`): runs 20261227T065804958Z-66611-9heems and 20261227T065831351Z-67590-j7j5hv. g1-m14 also matches all three (20261227T065820044Z-67138-aprwdr). Because the current importer bytes differ, the required exact same-cut condition is not established; no files were recovered and no native build was started.


## Compatibility comparison

The differing owners are not just unrelated additions. The signed peer test calls `job.advance(&source, step)`, `job.finish_image()`, `image.to_vec(&source)`, and `image.view(&source)`. The local owner instead borrows the source in `MetadataRemovalJob::new`, exposes `advance(step)` and `result()`, and returns a borrowed `CleanImage` exposing `bytes()` and `byte_source()` (local source inspection 20261227T065958429Z-71636-9mroi7 and 20261227T070006471Z-72275-y3nzio). It still mounts the missing test with `#[cfg(test)]` and `#[path = "🧪️tests/🦀️.rs"]`. The identical signed peer test therefore cannot compile unchanged against the current owner. No source or fixture was recovered, adapted, or compiled.


## Current API test recovery

Created the missing mounted test and byte-identical signed neutral fixture (SHA-256 `72011b4053f7681ba6f204b547b94236b2b2c45dd892e8f586b2b0d9fff8c8c2`), with create-only writes after verifying the unchanged local owner. Adapted the peer test only to the local borrowed-source API: `advance(step)`, `result()`, `bytes()`, and `byte_source()`. Its 18 cases still test one-shot and incremental cleaning, chunked reads, trace absence, idempotence, truncations and damaged bytes. The raster-to-metadata-to-test-to-fixture linkage and existing raster serde_json dev dependency were checked (20261227T070344334Z-82535-913387, 20261227T070251399Z-80752-tjbekg). Tree-sitter parsed all three Rust source files (20261227T070328390Z-82029-3wicri).

The current TS implementation matched all 18 authored expected byte results (20261227T070116030Z-75288-twcz5b); independent pngjs decoded the valid 8×4 PNG before and after to equal pixels (20261227T070142067Z-76639-9ixshj). This oracle proves that PNG case only, not all format behavior. Rust tests were not compiled or executed; native execution and full correctness remain pending. No runtime source was changed.
