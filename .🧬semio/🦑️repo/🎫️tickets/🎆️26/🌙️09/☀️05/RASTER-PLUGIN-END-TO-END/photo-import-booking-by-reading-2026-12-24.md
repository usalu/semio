# Photo import: booked bytes, by reading (raster-colour, 2026-12-24, no build)

## Measured (binary 0903, l1, noise gradient PNG)
| side | PNG B | turns | booked copy B | per turn |
|---|---|---|---|---|
| 100 | 18,433 | 49 | 71.3 MB | 1.45 MB |
| 250 | 93,136 | 210 | 356.9 MB | 1.70 MB |
| 512 flat | 7,686 | 294 | 133.7 MB | 0.45 MB |
| 100 then one stroke | - | 14 | 2.6 MB | 0.19 MB |

## Extrapolated for noise PNG (≈3,830 B booked per PNG byte, ≈2.2 turns per KB; straight line through two small points, so rough)
| side | PNG | payload | chunks of 32 KiB | turns | booked |
|---|---|---|---|---|---|
| 500 | 0.37 MB | 0.5 MB | 16 | ~800 | ~1.4 GB |
| 1000 | 1.59 MB (measured) | 2.12 MB | 65 | ~3,500 | ~6 GB |
| 3000 | ~14 MB | ~19 MB | ~580 | ~30,000 | ~55 GB |

## Fixed limits on the path (l2)
- `MAX_FILE_BYTES` 16 MiB (`🎮️commands/📥️import-png`): a larger file is refused at the picker.
- `IMPORT_CHUNK_BYTES` = 65,536 / 2 = 32 KiB.
- `📂️file`: `RAW_BYTES` = max payload + 64 KiB; `OUTPUT_BYTES` = 16 Mi × 52 + 64 KiB = 872,480,768 (fits u32).
- Publication per turn: `policy.preparation` (1 MiB copy, 1,024 items).

## Maintenance ladder suspicion
- Publication gets at most 1 MiB copy per turn; measured totals are 1.45–1.70 MB per turn. So at least ~0.4–0.7 MB per turn is booked outside publication, if the grant is respected.
- Publication units themselves sum to only 1.4 MB of 70.5 MB.
- What remains in a harness turn: the maintenance step (unrestricted caller grant), result page drain, and publication code outside the measured unit. The maintenance ladder is ~30 % of the test thread's time samples.
- Verdict: likely, not proven. No booking line found, so no patch.

## 3000 px in wasm32: what hits first
- The u32 sum that stopped the browser is widened by `lifetime-totals-u64.patch` (geometry, uncompiled). I found no other limit by reading that is certain to trip; I did NOT audit all guest sums.
- Expected first problem: time. ~30,000 turns at the native test's ~24 ms per turn is ~12 min (test harness cost, browser may differ). Confidence: low to medium.
- A PNG above 16 MiB is refused (3000² incompressible RGBA can exceed this). JPEG photos are much smaller files but take another decoder, not measured.

## Decides it
`photo-import-probe-stages.patch` (test crate only): prints maintenance vs publication copy per turn.
