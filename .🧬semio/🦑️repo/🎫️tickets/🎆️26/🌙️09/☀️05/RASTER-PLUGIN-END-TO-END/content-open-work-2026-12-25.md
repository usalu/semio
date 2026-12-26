# Open work of the raster content session (written 06:03, before the restart)

## First job: compile and run, in this order, on the freeze then current
1. `jpeg-row-streaming-on-0533.patch` (decoder: one row of blocks for sequential files)
2. `jpeg-row-streaming-law-on-0533.patch` (streamed = whole planes at 1, ½, ¼, ⅛; ImageIO reductions, **tolerance not yet calibrated**)
3. `jpeg-reduced-source-on-0533.patch` (reduction from the header, 50 MP sequential, file limit 47 MiB)
None compiled. Pixels unreduced must equal today's decoder. Details: `jpeg-large-sources-state-…`, `large-file-path-limits-…`.

## Written, in l2n, unproven
- `base64-large-file-not-damaged`: a large file was reported as damaged.
- `worker-close-never-stalls-silently`: endless more-work after a cancel; the demanded figure is unknown, the fault text now names it.
- `cancel-after-rebase`, `cancel-refusal-names-authority`, document byte runs, operation receiving batches, conversion runs.

## Written, not yet run
- `import-cancel-every-stage-law-on-0533.patch` (extends the existing raster cancel law).
- `hydration-receiving-law-on-l2n.patch`; the load check `profile/load-law.{rs,py}` passes with the fix, **never ran with the fix removed**.

## Not written
- Chunked coefficients for progressive JPEG; PNG scaled row by row; limit following the device's grant.
- 12 MP PNG: solved by the stock renewal, not by me.
- 4 KiB-per-turn follow-ups are done; reload time in the page was never profiled per visit.
- Reopen memory (357.8 MB): copies listed in `reopen-memory-…`, no patch.

## Tools after a restart
`/private/tmp` is empty. Scripts that make the patches: `profile/session-scripts/`. The load check needs raster-build's libraries from a component build and its `content-check.py`; that script skips the `pixels-resample` dependency unless its library record is new (see `profile/after-restart.md`). Loose files: `~/raster-content-scratch-2026-12-25/`.

## 06:20
- The 06:09 type check did **not** include the JPEG patches; all four still apply to that tree without offsets.
- Command: `profile/check-jpeg-patches.sh <build tree> <work folder>` (clone, apply, metadata check, then the decoder laws natively; wants 13 GiB free). Not run. The raster cancel law needs the raster editor test build and is not part of it.
- Second reading of the streaming decoder against the present one (restart interval across a row, odd 4:2:0 sizes, one-component files with sampling factors, non-interleaved scans, which keep the whole planes): no difference found by reading; a law now writes both cases with its own encoder (in the streaming law patch, not run).
