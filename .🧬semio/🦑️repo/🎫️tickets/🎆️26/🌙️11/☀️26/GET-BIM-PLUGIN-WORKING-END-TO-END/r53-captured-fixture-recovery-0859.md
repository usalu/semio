# R53 capture audit and retry

R53 (`20261228T085522701Z-62978-ifygvd`) captured 211,908 files under immutable digest `b0ff89e14a0629acc2cb122722b1f4ec4e0bdb61b911526a2e90983e2d5aab2d`. All 109 declared assets across 28 variant declarations and 16 sites were present. Capture hashes also agreed for the restored clipboard, Board2d, viewport utility, browser-site generation, and staged graph publication modules.

The captured-tree [import census](r50-missing-relative-import-census.md) found one additional missing Canvas2d touch fixture in the newer replicated source. It is separate from Board2d's fixture. [The recovery](canvas-window-utility-fixture-0858.md) records the exact g1-m21 peer bytes, SHA-256 `7a57101a5a51b09a1a8bfd68a435ba7c9e913b8f1a38344a2971a2e43ae3cf34`, and the 33 passing Canvas2d touch tests (`20261228T085825671Z-70196-em6mjk`).

R53 had obtained a small graph slice and completed three owner checks. I cancelled that owned run after confirming its immutable capture could not include the repair. R54 started on the same managed release route in `20261228T085911750Z-72083-ptvov3`. The current Pages checkout has received no new build.
