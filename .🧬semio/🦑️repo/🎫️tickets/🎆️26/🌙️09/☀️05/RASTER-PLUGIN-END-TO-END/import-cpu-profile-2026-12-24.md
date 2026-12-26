# CPU profile of a photo import: 4 % work, 96 % overhead (2026-12-24, 22:10)

Page 6179 (core `7d561a24…`), 1000×1000 JPEG (42,585 bytes), 12 s recorded from the 25th second on, in a separate headless test browser, sampling every 0.5 ms. Names from a relink with the name section kept (`diagnose-x/named`).

Tools: `profile/record.ts` (records through the browser's debugging port, arguments: port, url, width, height, type, seconds to settle, seconds to record, output) and `profile/names.py` (resolves the names, prints self and inclusive time).

## Where the time goes (inclusive)

| Share | Function |
| ---: | --- |
| 92 % | one poll of the plugin |
| 85 % | `advance_typed_operation_output` |
| 73 % | the editor instance's unit, through all its layers |
| 33 % | `MountedTypedCommandFullOperation`, one lifecycle step |
| 21 % | `MountedWorkerJobSession` |
| 18.5 % | reading the host clock (`Instant::elapsed` → `default_clock_us`), called from `OriginalWorkerPageReservation::drive_original` |
| 7 % | `StepLedger::retained_grant` |
| **4 %** | **`ErasedToolJob::step`: the import itself, everything it does to the image** |

## What this means

- With raster-site's figures (0.78 s and 512 drive steps a turn, about 30 import units a turn): one drive step costs about 1.5 ms, and only one in 17 advances the image.
- Making the decoder faster cannot help much; making it do more per step does. At 100 times more work per step, the work itself would become the larger part.
- The host clock is read about once per drive step or more, past the existing stride (`🧵️job/🕰️clock-identity-and-budget/🪜️stride`).
- The cost is in the shared framework, so every long operation of every plugin pays it.

## Limits of this measurement

One recording, one image, headless browser without WebGPU (the canvas does not draw), DWG compiling at the same time.

## Second measurement, 23:35: component of 23:16, 1000×1000 PNG, same method

| | clock through jco as before | with `cabiLower` for `wasi:clocks/monotonic-clock#now` |
| --- | ---: | ---: |
| calls from wasm to the page | 20.9 % | 6.8 % |
| `ErasedToolJob::step` (real work) | 5.3 % | 6.4 % |

The strided clock in `drive_step` alone changed nothing. The shortcut is one line in the bridge (test copy only, raster-site builds it into the generator): about a fifth more work in the same time, for every operation of every plugin.

Browser, 6188 (new component, page of 6179): 1000×1000 JPEG imports without a crash in 80 to 100 s; reload restores it in 45 to 65 s.
