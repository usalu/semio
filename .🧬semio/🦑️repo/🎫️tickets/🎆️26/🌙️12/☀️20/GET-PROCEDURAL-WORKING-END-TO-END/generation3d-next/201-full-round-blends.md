# 201: oversized fillets and chamfers

Applies on stacks B, C, D. Nothing compiled or run; the patch applies with `patch -p1 -F0`.

## The reported example was already handled

All edges of a 2x2x0.5 box with r 0.4 is patch 10 (in the live tree): `BlendJob::fit` scales to 0.25, the full round, and reports `blend.amount-clamped` (row `fillet-all-thin-plate` of `🎨️blend-law`). Gap 2.1 of `kernel3d-production-gaps.md` lists the `BlendsOverlap` lines, not a reproduced refusal. This patch adds the same case at flow level (both roads) and the chamfer twin. Whether it passes is only known after a native run.

With radii per edge that do not fit, `recover` restarts with the smallest radius, which is then clamped; that is not a refusal either.

## What was still refused and is now adjusted

An amount that reaches the radius of a circular cap edge (cylinder rim, arc of a tangent chain) refused with "exceeds the cap radius". A true full round there needs a torus of major radius zero and a cap face shrunk to a point, which the surgery does not build. The amounts are scaled to `radius - radius/1000` (chamfer keeps its ratio, measured by the distance along the planar face) and reported as `blend.amount-below-circle-radius` (English and German). If the height then binds further, the existing fit applies and reports `blend.amount-clamped` with the original request.

## Still refused

- `blend.blends-overlap`: kept in `trim_patch` and `mint_carried_edge` as a guard; by reading, `fit` removes every case on straight edges first.
- `blend.hole-in-blend-region`: a radius that reaches a hole or pocket. It has a sensible answer (between planes the chord plane moves linearly with the radius, so the largest clear radius is computable); not done here, the law still expects the refusal.
- Hole rims, non-trihedral corners, two of three edges at a corner, concave edges, non-plane/cylinder supports: unrelated to size.
- Oblique cap faces on anything but a cone patch ("only a cone patch can be trimmed by an oblique cap plane").
- A variable radius on a circular edge, even with two equal radii.

## Tests

`⚖️blend-limits` (Rust, fixture `🎨️blend-limits`, oracle `🟦️.test.ts` with Manifold revolve and hull; values agree with Pappus), two rows in `🔣️one-step-law.json`.

Verdict needed: engine `blend_limits` and `blend_law`, offset blend unit tests, flow `retained-notices`, `bun test` of the oracle. Least certain: validity and volume of the near-degenerate torus (major radius 0.001) and of the two rims that consume the whole lateral face.
