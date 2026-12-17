# Dense Brush Sweep Work

The normal React rollover probe produced a genuine 2,048-sample stream on 6167 and then reached the host completion watchdog without a painted asset. A separate 62-point probe recorded a completed transient lane for the final commit with zero artifact lane pages. The two observations identify distinct failure modes. [Dense browser run](brush-cap-browser.md) and [typed result trace](continuous-brush-browser-2026-12-13.md).

The retained stroke sweep scans every Y-matching segment per covered pixel and takes the maximum of coverage values quantized to a byte. A pixel with maximum 255 cannot change from more samples in the same leaf. Breaking the scan there preserves the pixel and all grant charges already incurred. Remaining zero and partial coverage still require all applicable segments.

An independent Bun estimate captured the first 2,048 idealized interpolated samples from the three-band browser fixture. Run 20261213T055025083Z-79164-qn3gl1 compared every byte of the coverage mask between the original and the proposed early exit. It used the fixture's untouched control and three brush variants. This estimates segment comparisons rather than browser wall time.

| Hardness | Radius | Full comparisons | With early exit | Full distance calls | With early exit |
|---|---:|---:|---:|---:|---:|
| 100% | 12 | 4,959,763 | 693,474 | 1,211,568 | 39,342 |
| 25% | 12 | 4,959,763 | 4,006,296 | 1,211,568 | 936,268 |
| 100% | 2 | 645,580 | 77,235 | 38,088 | 1,728 |

The estimate repeated the same rectangular row candidate scans in both modes. Actual coordinates in Chromium undergo viewport mapping, and the changed work path still needs its owning native and real React rollover regression. The experiment made no production edits.
