# Second Space Source Analysis

The next authored space is ordinal 1, key `sp-b1`, a bounded basement space with seed (1.8, 4). The captured occurrence is #2335 and its preceding placement, outline, profile, extrusion and body are #2329–#2334. The captured outline is lower-left, lower-right, upper-right, upper-left, closing at the first corner. Its points are (0.185, 0.185), (3.475, 0.185), (3.475, 7.815), and (0.185, 7.815). These are comparison evidence, not source constants.

The warm space inference forms wall and curtain obstacle regions, computes a region boolean, chooses the smallest enclosed face containing the source seed, and subtracts overlapping column geometry. The basement includes additional walls and a column outside this room. Four nearest wall faces alone do not prove the boolean topology or resulting vertex order. The existing attic proof rejects this source and must not be widened without a complete obstacle and ordered-region proof.

The clear height is determined from the nearest higher storey in the same building, then the thickest covering slab whose outline contains the seed and whose holes do not. In this source the ground slab contains the seed and its stair opening does not; the level height is 2.6 and the layer sum is 0.3, giving a clear height of 2.3. These values are historical checks, not runtime inputs. Warm slab containment is curved-loop winding with boundary tolerance, so a paid implementation must prove equivalence or implement it incrementally. Same-storey hung ceilings also participate in the minimum.

The independent typed predecessor and placement delta is `🗑️generated/next-space-placement-delta`; its updates manifest SHA-256 is `ce36296cdc1b67a2549281f33272c0e3cb3d3d4a72a0e4b3e91c09568160ef24`. It does not complete geometry, body, or occurrence for this space. Rust formatting parsed its files; no build was run.

## Staged paid room certificate

`🗑️generated/ifc-original-split-room.rs` selects four straight faces from scoped joined wall outlines, proves that they span a closed seed-containing rectangle, then checks each wall segment against its open interior and rejects wall polygons containing the seed. Same-storey curtain walls are refused. The positive contour anchor follows the boolean compactor’s lower-left selection. This is a conservative candidate; its actual scoped joined wall plans and 64-unit progression have not been executed or typechecked.

`verify-split-room.mjs` independently derives the rectangle from the authored wall axes and thicknesses and matches the polyline in both retained IFC exports. It does not execute or validate the Rust certificate.
