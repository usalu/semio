# Draw resumable raster PNG and URI handoff

The [11-path stage](🗑️generated/draw-png-resumable-handoff-dec12.zip) uses a shared immutable raster reader and the funded output-page writer in the production PNG encoder. Every one-unit turn can follow a page link, copy a sample, append an encoded byte, or restore ownership. The reader keeps an original Arc share while a page address is cached. Its stable-field contract confines address use to the retained immutable list. Paid closure clears the path and releases the extra share while the exact original lease is still alive.

The raster-to-URI bridge first retains the original emitted PNG pages, then constructs the URI worker under a separate grant. The 2,448-byte construction quote was measured on the native arm64 fixture. At one byte below the quote, the codec recorded zero Work and preserved the pending owner. At the exact quote it advanced, and an output-limit refusal still let the original pending PNG retire.

Stage SHA-256 `e4df48b8cc2779d379e9c2c6cb364ad58199593e3aee75fcd0c0069c2e574613`.

## Production native verification

Five tests ran with the real production PNG codec, real `PagedBytes`, original effect bank, controlled retirement and authoritative coordinator raster sources. The previously stalled 79 × 43 raster completed in **59,420 one-unit turns**. The wider grant completed in **78 turns** with the same 59,420 Work. The prior batched implementation consumed 133,353 Work and 150 wider turns. The 13,714-byte PNG matched the prior staged result byte for byte and matched all source pixels in the independent Rust PNG decoder. Its SHA-256 is `4d5c97cc3c6774e78fc1d0238558de02189d23d47fca1c86b25fd0eb478505c3`.

The same production proof exercised eight cancellation cuts, a rejected URI extent, and output retirement. The original raster kept its allocation address and pixel bytes after each cut, with only the observer's Arc left after close. The focused real-list reader probe covered 521 sequential values and ten disjoint requests in 1,611 one-unit steps. Independent page lookups quote 4,748 Work for the same requests. The probe also exercised copy-grant denials and closure before navigation completed.

The [evidence archive](🗑️generated/draw-png-resumable-proof-dec12.zip) contains the emitted PNG, test output and exact stage verdict. Reproduction uses the [coherent native replay](replay-draw-png-coherent-dec12.py) with `DRAW_PNG_COHERENT_STAGE=draw-png-resumable-handoff-dec12.zip`, then the [production test runner](test-draw-png-production-codec-dec12.py) with `DRAW_PNG_TEST_SOURCE=test-draw-png-resumable-raster-dec12.rs`. All 11 bases match the [captured coordinator state](🗑️generated/resumable-raster-coordinator-bases.zip) through 31,532 journal events. Five bases differ on this retired checkout. The changes remain in the guarded stage.

The mounted SVG writer, published Draw component, and fresh browser export still need verification. The local Rust volume reports zero free bytes, and the fleet endpoint still returned Unauthorized with zero ready workers in the current check.
