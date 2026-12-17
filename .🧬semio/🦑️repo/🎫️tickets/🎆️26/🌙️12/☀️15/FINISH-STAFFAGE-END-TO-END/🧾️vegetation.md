# Vegetation at 1:500

The five realistic documents now return zero issues from the release worker’s `findingsOfText`. The two scoped runs of `check-styles-all.ts` passed for all 25 rendition files and 100 represented scales. No validator or threshold changed.

Each cell gives the shape count in elevation, front and plan followed by the maximum silhouette deviation across the three presentation views, measured as 100 × (1 − IoU) with `measureAsset`. A single count applies to all three views. The final column gives the realistic office-laser minimum feature in mm. All five print checks passed.

| Asset | Realistic | Goofy | Aquarell | Manga | Futuristic | Retro | Min mm |
|---|---|---|---|---|---|---|---|
| Fiddle-leaf fig | 26/26/24 · 0.37% | 16 · 0.24% | 32 · 1.92% | 27 · 0.92% | 14 · 0.85% | 34 · 0.45% | 0.266 |
| Hosta | 54 · 0.00% | 17 · 0.30% | 28 · 0.26% | 51 · 0.29% | 19 · 1.03% | 34 · 0.27% | 0.228 |
| Lavender | 7 · 0.41% | 21 · 1.00% | 29 · 0.20% | 17 · 0.23% | 16 · 0.02% | 21 · 1.01% | 0.292 |
| Monstera | 24/24/21 · 0.24% | 26 · 0.40% | 54 · 2.16% | 41 · 3.01% | 16 · 0.86% | 22 · 0.10% | 0.340 |
| Snake plant | 3/3/2 · 2.98% | 7 · 0.47% | 25 · 0.29% | 8 · 0.43% | 8 · 2.47% | 12 · 0.26% | 0.214 |

## Repairs and verification

- The original hosta failed 86 bone and minimum-feature checks. Its three rigid polygons also missed up to 41% of the body silhouette. The realistic drawing now uses the native joint-bound outlines of the four shoots, 25 stalks and 25 arched blades. The structure uses shoot references, slender midribs and a scaled rhizome. Thermal outlets and structural ribs follow the revised blade arches. All four poses measured 1.000 IoU.
- The fig and monstera now draw the blades individually, with a violin profile and a heart profile respectively. The manga monstera’s petioles connect the blades to the stems as body members. The snake plant’s shallow saucer has a separate contour. Obsolete bilingual claims of unavailability were removed for all five plants.
- Reviewed all three preview overlays for realistic and one style per plant. The coarse preview raster expands open strokes to paper pen width, producing blue margins around the fig and monstera stems. The catalog guard uses the physical member width for these strokes. The table uses that guard consistently.
- Physics-inclusive catalog checks passed for the fig, monstera, lavender and snake plant. The hosta physics run was stopped before completion to free capacity.

## Follow-up

The complete physics check for hosta-clump subsequently passed in the full batch.
