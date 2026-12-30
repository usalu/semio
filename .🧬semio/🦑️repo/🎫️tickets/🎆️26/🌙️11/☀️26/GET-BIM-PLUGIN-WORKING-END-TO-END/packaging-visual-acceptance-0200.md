# Packaging memory and visual acceptance, 02:00 UTC

The per-release packaging path reuses its own read-only input buffers when normalizing Vite paths and deriving immutable trees. It avoids two full copies of unchanged assets and avoids materializing unchanged text again; external mapping calls retain their original copy behavior. Raw asset reads and the font inference stream now observe the packaging abort signal. The parity fixture failed on buffer identity before the fix (`20261230T015412973Z-21360-i1w4z5`) and now verifies identical public file bytes, tree names and large-file digests with buffer reuse. Both the actual Vite-output fixture and finisher rehearsals passed, 13 cases and 173 assertions (`20261230T015448752Z-24488-z8t61b)); release and upgrade fixtures passed 16 cases against the final helper (`20261230T015515766Z-27301-val0pu`). No candidate memory or latency benchmark was taken.

Browser checks that ask for visual review now produce an explicit pending list even when the automated phases pass. The acceptance runner refuses missing, misattributed and malformed evidence, records exact screenshot hashes, and reports a separate pending verdict instead of labeling that run full acceptance. The reviewed real browser frames still have to be inspected before installation. The existing report and screenshot paths remain available. The new fixture was red before the collector existed (`20261230T015753952Z-43299-t6rbor`).

[Measured typed-distance acceptance](typed-distance-measured-0159.md) replaces the visual-only position claim with the authored document exported from the actual scenario. It measures near and far host-jamb distances and the edit of the original door, preserving earlier evidence. Its geometry vectors agree with an independent Three.js oracle. The combined typed-distance, visual, gap, runner and static suites passed 67 cases (`20261230T020021197Z-59876-3jiom7`). These are fixture results. The actual checkout candidate, UI inspection and performance acceptance remain pending.

## Ticket source digests

- site/finish-1228.mjs `23ed33f52a1410e2360687ba21ae64c231b722a1c5e2022b143a0bd3ef0ee170`
- site/release.mjs `693f55b1e6199947abe6a267e77ce6ff7edd12aeac509cc187cafb96f0e06a70`
- site/release.test.ts `fbdc1ae8396cd9c29d66dcaf49c93d906001b65a4008ba770db64f4d9de1977f`
- bim-acceptance-runner.mjs `1e493a64d826057c0aea551a48bd86e37587b7d677d828453f150d4748c53ddd`
- bim-acceptance-visual.test.mjs `88fd67a7edf7d167fa87f99ea9d8ea938fbf7eec169991b63571e64c0580d3b2`
