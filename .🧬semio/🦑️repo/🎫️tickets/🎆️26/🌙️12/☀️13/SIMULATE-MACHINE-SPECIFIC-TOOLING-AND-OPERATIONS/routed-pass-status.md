# Routed Pass Status

The routed pass stores two ordered planar endpoints, cutter diameter and depth, with a pose on the top face. The machine bed is axis-aligned and centered on world XY. The current slice only accepts rectangular original stock as the input; post-split pieces are not yet supported. It represents a routed pass, not complete pocket clearance.

The timber demo's CNC capability is now a routed-pass recipe. Its existing lap-joint step remains its original box cut against crosscut#0 with its historical CNC origin: it is not a routed-pass example and its provenance does not demonstrate this capability. A truthful reauthoring requires descendant-piece bounds and a pocket-clearance toolpath. The independent straight-pass case in routed-pass-fixture.json uses original rectangular stock and is exercised by the inference replay fixture; routed-pass-oracle.mjs independently checks its swept volume with Three.js.

The Three.js oracle passed. The full native inference target finished with 19 passing and 2 failing tests: the routed capsule failed during Boolean processing of its cylinder-based tool, while a separate countersink certification test failed. The routed tool has since been changed to extrude one exact closed capsule profile without fusing its components; persistent session 35196 is retesting that change. Archive and editor validation remain pending.

## Band Saw Follow-up

A tentative curved-cut stock and arc fixture is staged as bandsaw-curve-fixture.json. It has not been validated against an independent oracle or implemented. Work on this path is deferred until the routed cutter regression is resolved.

## Capsule mass comparison and geometry

The kernel computes solid mass properties with tolerance-dependent boundary chord sampling and numerical surface quadrature. For the fixture, the analytic capsule volume is 0.000026261946710584653 m³ and the native result is 0.000026261782914290576 m³, a difference of 0.000000000163796294077 m³. The test allows the independently calculated area deficit of an inscribed regular 256-gon, multiplied by depth: `(π − 128 sin(2π/256)) r² d = 0.000000000227089913055 m³`. This is a comparison tolerance, not a proof of the total kernel quadrature error; it does not establish stock subtraction or round-end geometry. Those are checked separately by the native replay and point-classification probes.

## Native routed replay result

The managed `process3d_inferences_unit` filtered test `routed_pass_matches_independent_capsule_fixture` passed after the exact closed capsule extrusion replaced the fused cutter. It constructed and subtracted the tool from stock, checked the diagonal pass and remaining volume, classified material inside and outside both rounded ends, checked the bounded wire preview and Flow round trip, and compared preview replay with committed replay. The native volume comparison remains subject to the separate quadrature tolerance above. The full suite was not rerun by this filtered test.
