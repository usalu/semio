# Native WebP Lossless Stage

Scope: an isolated, dependency-free VP8L bit reader and canonical prefix decoder. This is not a WebP image decoder and must not be registered as support. The source remains in the ticket until the complete bounded decode job and oracle fixtures exist.

The [VP8L specification](https://developers.google.com/speed/webp/docs/webp_lossless_bitstream_specification) uses least-significant-first bit packing but canonical prefix codes are read most-significant-code-bit first. A failed read must leave the cursor unchanged. Prefix construction rejects oversubscribed, incomplete, empty, and overlong trees, with the single-symbol exception consuming zero bits.

The remaining stages are listed below. Animated and lossy VP8 require separate decoders.

The isolated source is `webp-lossless-stage.local.rs`, ignored by Git. Rust unit tests were authored but could not be compiled: the repository capacity gate reported insufficient free memory, so the pending compilation was cancelled. No independent codec oracle has been run.

## RIFF and prefix metadata stage

`webp-lossless-stage.local.rs` now scans declared RIFF member boundaries one chunk per step, checking size, odd padding, signature, version, duplicate VP8L chunks, input and pixel limits; it rejects VP8 and animation chunks. It ignores bytes after the declared RIFF end, as permitted by RFC 9649. It does not yet enforce every VP8X flag, ordering, canvas or metadata constraint, so this is not full extended-container validation.

The prefix metadata state machine handles simple and normal descriptions, 19-symbol code-length trees, explicit symbol-token limits, previous nonzero lengths, repeat codes 16/17/18, and overflow refusal. A repeat may extend beyond the number of encoded tokens, but never beyond the alphabet; the independent libwebp decoder behaves this way. Tree construction and lookup still require integration with the repository allocation and work grants before production use.

The language-independent `webp-stage-fixtures.json` contains two handcrafted complete images. `webp-stage-oracle.local.cjs` uses Sharp/libwebp to decode the simple fixture to RGBA (10, 20, 30, 255), and the normal-code-length/repeat fixture to RGBA (0, 0, 0, 0). The oracle also rejects a corrupted VP8L signature, an oversubscribed code-length tree, and a repeat that overflows the distance alphabet. The Rust tests read the same JSON but have not been run: no compiler/build was attempted during the signed native lane. The malformed cases were checked independently by Sharp, not against the staged Rust implementation.

Remaining stages and later work are described below. Lossy VP8 and animation need separate implementation.

## Pixel and transform staging

The isolated source now includes a per-transition pixel entropy ledger for literal components, bounded cache reads and updates, LZ77 length and mapped distance codes, and one-at-a-time overlapping copies. A zero work request returns `NoProgress`; invalid references fail terminally. This is a staged API: allocation and work still need to be integrated with framework grants.

Inverse passes cover subtract-green, color decorrelation with signed coefficients, palette delta reconstruction and packed indices, and all 14 predictor modes and borders. A transform stack reverses declaration order and rejects duplicate transform types. Each turn produces at most one palette entry or output pixel. The caller must orchestrate recursive subimages and pass dimensions; that orchestration is not implemented.

The shared fixture JSON and two independent Sharp scripts also cover an overlapping copy, color-cache hit, each transform, and an out-of-range palette index. Sharp produced exact expected RGBA for these handcrafted files. Rust fixture tests exercise the staged entropy and transform passes in source, but were not compiled or run while the signed native lane is active. The independent oracle validates fixtures and expected pixels only; it does not validate Rust execution.

Still required: native compile, test and fuzz verification; actual complete decode-job orchestration and recursive entropy images with multiple groups; memory/copy/work grants and cancellable retirement; complete extended WebP validation; browser/native integration; more transform combinations and hostile vectors. Lossy VP8 and animation remain separate.

## Isolated decoder verification boundary

The later isolated LosslessDecoder connects bounded RIFF scanning, transform subimages, entropy maps and groups, pixel reconstruction, reverse transform replay and RGBA output. The earlier unimplemented orchestration status predates this stage. Staged Rust tests cover ten shared valid fixtures as well as group limits, padding, no progress, cancellation and retention. Independent Sharp fixture checks include grouped entropy and extended still VP8X; those comparisons verify the authored expected pixels. The stage also counts simultaneous retained buffer capacities and conservative transition headroom. It has not been compiled or run. Framework-funded allocation and bounded retirement, exact peak accounting, full extended container and ICC conformance, and native integration remain open. Lossy VP8 and animation are still separate.
