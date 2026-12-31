# Spherical triple seams in the placed renderer

Two spherical tools intersecting stock at two common transverse points now produce three analytic seam arcs, with the three meshes sharing the same Float32 seam vertex IDs. Stock triangles face out and both cutter patches face in. The generator enforces triangle and work budgets, reports sampling and certification progress, and rejects unsupported chart geometry or seams that collapse at rendered precision. An independent enclosed cavity can be added under the same budgets. Its inward shell is checked against the actual Float32 stock faces.

The placed renderer also accepts the independently certified exterior mutual-seam subset, including an independent cavity. It publishes only the two complete stock rims in that case. The original exterior producer refused interior mutual seams. The later interior producer adds the three annular patches and certifies the cutter junction independently. Complex drawing sections retain their mesh outlines. Analytic cavity replacement requires immutable generated metadata and matching mesh contours.

The neutral fixtures contain independently evaluated triple points. The Three.js oracle checks sphere membership, seam endpoints and clipping side, directed-edge pairing, orientation, and triangle volume against independent numerical integration over the stock and cutter union.

- Managed run 20261230T184805432Z-74218-fs1ysi passed 40 focused Bun cases and the scoped TypeScript closure. This includes the actual placed renderer with two triple cuts and one exterior-overlap cut, the latter two carrying a separate cavity. It also includes two offline handoff harness cases with simulated browser state.
- Managed run 20261230T184523236Z-67460-8tw3m9 fetched all three installed entrypoints with HTTP 200 and matched their HTML hashes to receipt 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d.
- The fresh managed site build and mounted source-to-Puzzle release matrix remain capacity-bound. The running preview serves the previously verified installed receipt.

See [the exterior certificate](📓️transverse-exterior-overlap.md) and [the section certificate](📓️sphere-section-certification.md).

The signed shell catalog picker suite now loads the restored renderer and passed all 57 cases in managed run 20261230T184753560Z-73724-q1mupf.

The Ajv fixture contract and exact numeric edge-pair certification passed the six-case focused run 20261230T185040324Z-81159-0zclbv. A deterministic 320-case exploratory sweep in run 20261230T184936150Z-78076-063ux0 found 119 triple-seam inputs. The radial chart produced 52 closed meshes and explicitly refused 67 without a suitable chart. A stereographic patch producer is in progress to cover that geometry.

A later shared-source update imported three files that had yet to arrive locally. Run 20261230T185021956Z-80293-l9flvq reported missing overlap-cavities.ts, box-bore.ts and bore-section.ts. The earlier placed and picker results describe the source before that update. The tested independent-cavity wiring has been reconciled with the new shared branches.

The chart fallback is now connected. It inverse-projects a bounded wedge between the two shared arcs, adapts the diagonal and refinement to preserve winding, verifies clipping against each sphere, and retains exact seam vertex IDs. Independent Three.js ray parity now checks occupancy against the analytic stock minus cutter union away from the sampling clearance. The same 320-case sweep closed all 119 geometries with admitted triple seams. The final producer suite and scoped TypeScript closure passed in managed run 20261230T185542286Z-97753-2zh0zx, with 37 Bun cases including two targeted chart regressions.

The new strictly interior mutual seam producer passes shared-seam, exact surface separation, translated stock, budget, cancellation and separate cavity tests. Placed integration emits its optional mutual circle once. The newest placed test awaits the missing parallel renderer modules above. [Interior seam evidence](📓️transverse-interior-belt.md).
