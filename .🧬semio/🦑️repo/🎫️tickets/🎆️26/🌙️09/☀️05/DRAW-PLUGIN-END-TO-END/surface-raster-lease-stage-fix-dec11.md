# Surface Raster Lease Stage Fix

The p58bd6 native stage check failed in `surface/paint/compositing/🦀️.rs:146`: `RasterStackInput.images` requires `RasterSourceLease` but the local collected map contains `RasterLease`. The only compiler error block in that completed log was this mismatch and its cargo failure summary.

`surface-raster-lease-stage-fix.DRAFT.patch` wraps each collected lease with `RasterSourceLease::Contiguous`; `surface-raster-lease-guard.json` records exact staged before/after hashes and the required single anchor. The variant owns the existing Arc-backed lease and makes no pixel copy. No stage or live source was edited.

`test-surface-raster-lease.py` compiled the conversion with actual n1 pixels types and used the existing language-agnostic shared compositing mask fixture. It passed for every fixture image, checking Arc identity and pixel equality, and for empty input. This focused test does not replace a staged surface build or the existing full compositing tests. The native stage compile must be rerun after the guarded patch is assembled.
