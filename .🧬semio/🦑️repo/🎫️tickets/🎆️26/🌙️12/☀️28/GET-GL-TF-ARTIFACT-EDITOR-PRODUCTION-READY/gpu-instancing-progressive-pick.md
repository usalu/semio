# Picking during progressive instance loading

World3d now indexes instance transforms as they are written. It builds one 128-slot picking tree within the fill budget and tests at most 127 freshly published slots directly while a block is incomplete. A completed draw seals its last partial block. The published index is bound to the visible count and matrix version. An independently changed matrix buffer falls back to the existing full-tree path. World3d partitions a large scene into draws of at most 4,096 slots, so the 131,072 scene cap is an aggregate placement limit.

Replacement clears the old draw and picking prefix before the first new slice. A slot therefore becomes drawable and pickable under the same current instance identity. Parallel rays now reject slabs they lie outside without relying on infinity multiplications at box boundaries.

The 10,000-slot neutral fixture compared hits at five visible counts with Three.js. Pointer candidate lookup did not read matrices to rebuild a current index. The test also covered externally changed matrices, reset and the final short tail. The mounted React Three Fiber test advanced deterministic fill slices, verified hit IDs for published and still-undrawn slots, and then repeated the check over new transforms in the same mesh. This verifies scheduler and picking behavior with a test renderer. Packed-browser timing and graphics execution remain pending.

The combined Bun run passed 15 tests and 111 assertions in run `20261230T175907087Z-44287-lq2dws`. The two mounted Vitest suites passed 53 tests in run `20261230T175907090Z-44285-cnzt8s`. Strict TypeScript passed for this renderer import closure in run `20261230T175907089Z-44286-j3zaa3`.
