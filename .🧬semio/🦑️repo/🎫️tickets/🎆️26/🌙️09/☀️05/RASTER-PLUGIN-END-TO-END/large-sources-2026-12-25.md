# Large source images (read on l2n, 05:32)

**"The file arrived damaged" for large files** was caused by `jpeg-runs`: import work 1<<24 let one base64 step decode the whole file; the observer also refused past the 7.5 ms deadline, which the cursor reports as `Cancelled` → `raster.import.base64`. Fixed in `base64-large-file-not-damaged-on-l2n.patch` (uncompiled).

**24 MP** is refused from the header (refuse-from-header, 05:07) with the 16,777,216-pixel message.

**Accepting more: not done.** `JpegDecodeJob::reduce(2)` already decodes at half size (6000×4000 → 3000×2000, still above the 4,194,304 target). Blockers: coefficients stay full size (4 bytes each; luma of 24 MP ≈ 96 MB in one array, above the browser's 64 MiB release, so its retirement could never be funded), and `max_pixels`/admission need their own source limit. Smallest next step: coefficient rows per MCU row for baseline files, or raise the host's release grant first. PNG row-wise scaling and interlaced limits are not started.
