# Draw pending preview JPEG header reads

The pending preview measured JPEG dimensions from a bounded header, then reread the same bytes to choose an upright preview size. It also read the remaining JPEG header after ownership had already changed during the initial prefix read. Both regressions failed in `20270101T130702536Z-74075-ul8ks6` with an independently encoded Sharp JPEG.

One bounded read now supplies the JPEG dimensions and EXIF orientation. EXIF offsets can be read directly from the bytes already in memory. The pending decoder checks the document owner after reading the 33-byte prefix and after the JPEG extension. If the owner changes at the first boundary, the extension and the decode never start. PNG and WebP also reuse the already read signature. Existing header callers retain the dimensions-only interface.

For the 9,507-byte fixture, source slices fell from eight to two. With ownership lost after the prefix, only the 33-byte read occurred. The five pending-picture suites passed all 48 tests (`20270101T130742355Z-78025-o5i0z3`). Another 17 header and WebP orientation tests passed with 64 assertions (`20270101T130821427Z-80807-i23g5e`). Chrome and WebKit kept the reference dimensions and colours across nine inputs after rebuilding the authored browser module (`20270101T130751380Z-78629-efvlw3`). The scoped diff whitespace check passed (`20270101T130821413Z-80809-4pl3jd`).

The native release producer was still awaiting managed memory at `20270101T130821416Z-80808-zffnqu`. A supported local cleanup dry run found no collectible processes, as recorded in [the capacity note](draw-capacity-collector-jan01.md). The Pages checkout still contains the pinned preview.
