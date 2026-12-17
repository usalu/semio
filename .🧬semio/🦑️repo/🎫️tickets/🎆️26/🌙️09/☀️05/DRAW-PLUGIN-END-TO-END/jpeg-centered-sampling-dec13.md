# Centered JPEG Chroma Sampling — December 13

The ticket-only [guarded overlay](jpeg-centered-sampling-dec13.guarded.patch) replaces nearest-neighbor sampling with bounded centered interpolation for 2× horizontal and vertical ratios, clamps odd edges to the last actual component sample, and leaves unsampled components on their original path. Other ratios retain the existing nearest behavior. The [stage generator](stage-jpeg-centered-sampling-dec13.py) guards the JPEG-admitted source SHA-256 `4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245`. Patch SHA-256 is `4e34dbbe0cfe59ca321ca979a0d245c2db2f33d2a00e785a780f15ad952a4bb2` and staged source SHA-256 is `f4cf6871c121327dcab665b6d5e06554ab08469eb9c1af7d087446df0d9cd44b`. No live source changed.

The [native comparison](check-jpeg-centered-sampling-dec13.py) compiled both staged and unmodified decoders with the same cached dependencies and compared against six independently decoded Sharp fixtures. Run `20261213T202212543Z-31897-wa7b4m` reserved 768 MB. Channel deltas below include alpha, and list minimum / mean / maximum absolute difference from Sharp.

| Fixture | Original | Centered | Work before → after |
| --- | --- | --- | --- |
| Baseline 31 × 19, 4:2:0 | 0 / 3.32852 / 82 | 0 / 0.03438 / 2 | 26,041 → 34,891 |
| Progressive 33 × 25, 4:2:0 | 0 / 4.54091 / 76 | 0 / 0.03424 / 2 | 114,026 → 126,416 |
| Baseline 31 × 19, 4:4:4 | 0 / 0.02674 / 2 | unchanged | 46,384 → 46,384 |
| Progressive 63 × 37, 4:4:4 | 0 / 0.02778 / 2 | unchanged | 652,641 → 652,641 |
| Grayscale 27 × 21 | 0 / 0.01058 / 1 | unchanged | 31,579 → 31,579 |
| 1 × 1 | 0 / 0 / 0 | unchanged | 5,168 → 5,168 |

For subsampled paths the pixel turn quotes 16 Work rather than one; 4:4:4 and grayscale retain one. The candidate preserved state, pixel bytes, allocation marker and zero work when funded one unit below its pixel quote on every fixture. Output dimensions and byte lengths matched Sharp; 4:4:4 and grayscale outputs matched the unmodified decoder byte for byte.

No `cjpeg` was found under `/usr/bin`, `/opt/homebrew/bin` or `/usr/local/bin`; no `jpeglib.h` was found in the corresponding include locations or CLT SDK, and the installed Sharp JPEG encoder exposes only 4:2:0 and 4:4:4. Therefore no encoded 4:2:2, 4:4:0 or restart-marker JPEG was tested. As a narrower independent check, [Chromium Canvas](jpeg-centered-axes-oracle-dec13.ts) scaled a 3 × 2 grayscale sample horizontally and vertically and cropped to odd 5 × 2 and 3 × 3 extents. Both staged single-axis sample paths matched those pixels within one channel value. This does not prove a full JPEG path for either sampling mode. The comparison also does not establish all coefficient ranges, color spaces, uncommon factor ratios, mounted presentation, GPU or cross-platform output.

The combined archive `8eedb7ceef6feacb50a9f2ea852defeb14803fd37f41f0454471cdb9841503a9`, with JPEG decoder SHA-256 `f0a40d2188670174660c45ad9f1a508490fa2b0dd2f3d2f9e7c280c1782a6875`, passed the same six fixtures in `20261213T202355972Z-33376-p3iuda` under 768 MB. The [combined runner](check-jpeg-centered-combined-dec13.py) reads and hashes that archive and decoder directly. Both 4:2:0 images remained within two channel values of Sharp; all 4:4:4, grayscale and tiny outputs remained byte-identical to the JPEG-admitted baseline. Turn counts matched. Combined Work totals changed in other phases as well: for example progressive 4:4:4 changed from 652,641 to 31,277; the per-pixel shortfall and single-axis tests still passed. The encoded 4:2:2, 4:4:0 and restart limitations above still apply.
