# Browser section linkage repair

The analytic section consumer again imported `conicalCap`, although the actual cone owner exports `sectionCone`; its call now passes the existing section body, cone and world transform to that owner.

The live sphere consumer expected generated-section registration and sampling, neither present in the owner. The restored owner copies and freezes the registered sphere descriptors, samples actual section circles, checks strict planar containment and disjointness, and triangulates their loops. Only registered disjoint enclosed cavities use this route; crossing and overlapping cutters keep the existing mesh section, as does any ambiguous/tangent arrangement. The corroborated cavity path likewise refuses complex descriptors. The language-neutral cavity fixture and Three.js area oracle exercise both registered and corroborated sections and forged or unsupported descriptors.

The concurrent placed-cutter change imported absent `interacting-cut.ts`. Its existing real certified owner `coaxial-overlap.ts` has the same result shape. The mounted route uses this owner; a geometric `RangeError` returns to the pre-existing generic solid-subtraction path, while cancellation and unrelated errors propagate. Off-axis overlapping cutters therefore use the generic path until an independently certified owner is available.

Actual Bun dynamic imports of the live analytic and placed modules passed. Focused cone and sphere tests passed: 11 tests, 1,753 assertions. No browser build or full integration suite was run.
