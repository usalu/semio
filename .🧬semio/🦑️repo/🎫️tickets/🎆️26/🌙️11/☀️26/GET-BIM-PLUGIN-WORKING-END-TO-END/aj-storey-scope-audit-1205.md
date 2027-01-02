# Storey mounted scope audit

No deterministic mismatch was found by this source-only check; mounted execution remains unverified.

The a40 successor elements object 67c6721a0bd3a5d3f6e101e512549c14bfeaf28716b38a85a2b86b2f647916b8 computes upper-column base_offset as building-relative base Z minus resolved storey elevation. The native Column struct declares storey, position, base_offset and top. Existing mounted column proof uses the same base_offset and top.Unconnected.height spelling as the new Storey scope; its synthetic unit test alone does not establish a successful native export.

Each of the three exact fixture sources has storey GUIDs 0602/0605, upper column GUID 0607, 0 and 3.2 metre building-local storey placements, and 2.4 metre height. The rotated fixture places the building at (10,20,5) with a 90 degree yaw; the millimetre fixture uses corresponding scaled values and a milli metre unit, so the common building-local expected values are geometrically consistent. Candidate fixture paths and digests are declared in the staged review; a sealed candidate must include that successor.

The scope name ifc-storey resolves through bim-scoped-candidate-proof.ts to bim-ifc-storey-browser.ts and ifc-storey-result.json, matching the browser module and its output. The browser checks each immutable fixture SHA before starting a browser and runs both languages. Result shape and row order match the checker. This is inspection only; no browser or native job was launched.
