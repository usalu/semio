# Covered standing positions

The reading and heat-rest poses share a loggia location in each house. Run `repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/anchors.mjs` from the repository root with Node 24. The test checks the JSON Schema with Ajv, key coverage against site data, heading length, storey elevation and containment of a 0.48 m radius disk in the room. It casts 317 vertical segments per disk through posed body solids at both scales. Each must meet the specified floor at foot height within one micrometre, have 2.1 m clear and intersect the named overhead slab.

| House | Minimum clear height at 1/50 and 1/100 (m) |
| --- | ---: |
| Corner football | 2.80 |
| Courtyard pool | 2.80 |
| Garden veranda | 2.70 |
| Hillside badminton | 2.60 |
| Slope cantilever | 2.70 |
| Stacked box | 2.70 |
| Street court | 2.60 |
| Twin cantilever | 2.70 |

All 16 checks passed. The veranda sites near the stacked box and street court outlooks had no cover in the 4 m probe. The garden veranda trial at (2, 0.98, 0.97) met the table. The loggia at x = 8.65 clipped a sill at 1/50, so the final x is 8.55. The slope cantilever trial at (8.6, 3.35, -1) met a lounger. Its final z is 0.

The slabs block vertical precipitation and overhead sunlight. Side exposure depends on the wind and solar direction. This check samples the space for standing figures independently of their final mesh.

## Direct sunlight

The initial probe (20261230T173408230Z-17612-1ow9be) and the final check (20261230T173838662Z-67784-6z4fsp) use the 15th of June, July, August and September 2028 at hourly local times from 11 through 17. The 50 m rays start 1.10 m and 1.65 m above the standing point. Glass, glazing, net, wire and water are excluded by material name. The counts measure individual rays, not hours of complete shade.

| House | Original XYZ | Revised XYZ | Blocked before / 56 | Blocked after / 56 |
| --- | --- | --- | ---: | ---: |
| Corner football | 1, 3.4, 2 | 23.7, 3.4, 3.75 | 42 | 56 |
| Courtyard pool | 18.8, 0.9, 8.5 | unchanged | 56 | 56 |
| Garden veranda | 8.55, 1, 6 | 8.55, 1, 7.95 | 40 | 43 |
| Hillside badminton | 0, 9.1, -10.4 | -0.3, 6.1, -4.5 | 49 | 56 |
| Slope cantilever | 8.6, 3.35, 0 | unchanged | 56 | 56 |
| Stacked box | 10.75, 3.25, 4.3 | 10.3, 3.25, 5.75 | 40 | 41 |
| Street court | 12.8, 6.35, 1 | unchanged | 56 | 56 |
| Twin cantilever | 6, 3.4, 8.5 | 4.925, 3.4, 8.3 | 33 | 42 |

Total blocked rays increased from 372 to 406 of 448. Corner moved to the master loggia and now faces out along its angled facade. Hillside moved down one storey to the upper loggia. Garden still admits sun from 11 through 13, Stacked from 15 through 17 and Twin from 13 through 17 in at least one sampled month. These houses each have only one room labeled loggia. The samples do not establish continuous shade.

The bounded loggia grid in `shade-search.mjs` excludes positions less than a metre from the outlook eye at standing eye height. The finer search in `shade-refine.mjs` used centres (8.55, 1, 8), (10.3, 3.25, 5.75) and (4.95, 3.4, 8.5). Both scales gave the same sun counts for the five selected replacements. The geometry test and `anchors-sun.mjs` passed the final recheck with the figures above. The outlook cameras remain unchanged.
