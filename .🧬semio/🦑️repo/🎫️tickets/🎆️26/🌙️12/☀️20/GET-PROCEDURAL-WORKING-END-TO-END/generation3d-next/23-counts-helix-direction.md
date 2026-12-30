# 23: counts, flat helix, long helix, unused direction

**Changed.**
- Flat helix over one turn: one full turn (`curve.helix-single-turn`).
- Helix needing more than 65536 spans: fitted in 65536 spans (`curve.helix-coarsened`, achieved tolerance).
- Polygon over 65536 sides: capped (`curve.polygon-sides-capped`).
- Grid and linear patterns ignore a direction they do not step along, eager (`⏱️operation-jobs`) and retained (`📐️pattern-placement`); nothing to report.
- `PrimitiveRefusal::HelixOverlaps` removed.

**Still refused.**
- Fractional counts and count 0: the kernel takes `usize`, so rounding belongs to the flow readers and needs the notice contract. An empty compound result also needs zero-member pattern publication.
- Sweep over 1000 helical turns: a coarser sweep is not available; the solid would be very large.
- More than 16384 turns at a fine-tolerance radius (spans over a quarter turn).

**Not wired.** Retained `HelixWireRecipe` (flat helix), retained and flow polygon side limits, generation3d's polygon (256) and helix (1000 turns) limits. `00-result-notices` was not there: helix and polygon reports reach no host output.

**Needs a verdict.** `semio-framework-3d-brep-curve`, `-construction`, `-representation`, `-engine` tests and the constructors `🟦️.ts` (not run). Patches 16 and 24 share files with these; 12, 13, 16, 23, 24 apply together in that order.
