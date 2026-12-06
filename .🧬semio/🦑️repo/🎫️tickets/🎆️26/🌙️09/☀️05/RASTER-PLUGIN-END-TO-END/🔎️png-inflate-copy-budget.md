# PNG Inflate Copy Budget

`PngDecodeJob::advance_while` admits and charges `next_copy_byte_demand` for every individual work item. After initialization, every `inflating` item is quoted at least `size_of::<PngInflater>()`; `Inflater::advance` emits at most one raw byte per call. The mounted fixture is a 512 × 512 RGBA8 emblem. Even without interlacing it needs 512 × (512 × 4 + 1) = 1,049,088 decoded scanline bytes.

`Phase::DecodeSymbol` stores two Huffman values, each containing `[u16;16]`, `[u16;288]` and a bool, giving a conservative 1,218-byte lower bound for the enclosing inflater regardless of alignment and other fields. Therefore the currently quoted inflate calls alone need at least 1,277,789,184 copy bytes, before input, pixels, initialization or metadata. The reported 512,259,517-byte spent stock cannot complete this decode if the fixture dimensions and RGBA8 format are as reported. This establishes a budget shortfall but not the exact terminal fault of the pending native trace.

The full struct quote cannot simply be lowered: `Inflater::advance` currently uses `mem::replace(&mut self.phase, Phase::Done)` on each internal transition, and its phase contains the large Huffman tables. A source-correct design would keep those tables resident under their existing owner, advance steady-state bit/copy cursors in place, and quote the actual bounded physical writes, retaining the true costs of table construction and phase changes. A focused native regression should count emitted raw bytes, logical work and actual copy receipts for the mounted asset, enforce cancellation and denied grants, verify exact RGBA with an independent PNG decoder, and retire the original window and tables. No budget cap or production source was changed in this audit.

The DEFLATE owner now advances nonempty stored-copy and back-reference runs in place, keeping Huffman tables resident. The next-call copy quote remains the full inflater for general transitions and invalid back-reference or zero-window cases; the steady branch quotes the bounded reader, counters and history metadata instead. Existing terminal error behavior is preserved. PNG uses this quote after its zlib header and retained window are admitted; no stock or allocation cap was raised.

Two test-owned neutral fixtures cover 32 stored bytes, a 4096-byte match-heavy stream, and a 64 × 64 RGBA PNG. Rust regressions compare DEFLATE against miniz, PNG against the independent PNG crate, assert a one-byte-short quote leaves the decoder unchanged, and bound cumulative copy receipts. System zlib independently decoded the fixture-style stored and repetitive streams (37 and 20 encoded bytes respectively). Rust tests are authored but not yet compiled or run; the full-size mounted asset still requires the parent’s native run.

## Native verification setup

The PNG owner keeps its existing 32-byte local state allowance alongside the inflater’s next-call demand. The four Rust files passed a pinned rustfmt parse, and DEFLATE and the pixel-codec library compiled together in the mounted editor build. The dedicated unit-test pass uses an isolated copy of the root workspace lock, which pins an unrelated yanked Windows clipboard dependency already selected in that workspace. The first attempt used the smaller Raster lock and stopped at offline resolution before compilation.

## Native focused results

On December 5, `steady_inflate_quotes_bounded_cursor_writes_and_matches_miniz` passed in the framework DEFLATE test package. The actual PNG regression, `png_steady_inflate_receipts_fit_finite_copy_stock`, passed in the framework pixels companion. It matched the independent `png` decoder, rejected a one-byte-short grant without consuming progress, and completed within its declared finite stock. The correct framework workspace manifest included both production codecs and the pixels companion. The PNG law asserts its public demand and state instead of referring to the private inflater type.

The full decoder suite exposed a test assumption about resumed funding. The old test reused a quote across phase changes and initialized its finish helper’s counters at zero even when decoding had already progressed. The test now obtains a fresh quote at resume and measures each batch from the job’s stored progress.

All 11 PNG decoder tests passed after the fixture corrections, including truncation, interlace, allocator receipts, retained paged originals, metadata, cancellation, and the steady-copy regression.

All 35 DEFLATE tests passed. The two pixel-codec unit tests also passed after the retirement test linked the shared first-party allocator through a test-only dependency. The allocator now observes the actual native 32-byte reservation and release in that test.
