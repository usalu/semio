# R128 slab duplication static audit

The draft requires a singleton Body/SweptSolid represented IFCEXTRUDEDAREASOLID and a privately owned rectangular AREA profile with valid dimensions through the composed inspection, then runs the rectangular projector. The inherited reference scan refuses extra product references, including void/recess relations, and shared shape, representation, item or profile references fail ownership. The added header check covers slab/product and owned representation chain references. No concrete wrong-shape, shared-definition or voided-slab acceptance was established.

The existing non-wall cloning branch creates a fresh local placement point and axis, copies explicit axis directions, and clones the profile and its placement/point/direction, extrusion direction, item, representation and shape. Existing shared immutable axes and points are read and cloned rather than modified; only the existing spatial containment receives an appended reference. The staged preview still needs independent validation in the final composed UI path.

Static review only; no tests, browser or build were run. Useful edges are shared axis/point entities, explicit rotated profile position, wrong profile/shape, void and recess relations, and byte-exact unchanged original records.
