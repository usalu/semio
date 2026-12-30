# Rectangular wall opening fixture evidence

`ifc-wall-opening-authored.ifc` is a hand-authored IFC4X3_ADD2 metre project with wall #21, opening #33, IfcRelVoidsElement #34, host-relative placement #28 → #11 and unrelated storey containment #25. The 1 × 0.4 × 1 m cutter crosses the 0.2 m wall thickness at z=1 m. It is an input fixture, not output of a new producer.

The current IFC4.3 EXPRESS validator reported complete and valid with no diagnostics, and the actual triangle extractor produced one host mesh, no opening-subtraction diagnostic, no separately displayed cutter, unchanged source and volume 2.2 m³ (receipt `20261228T020504036Z-40344-1udwud`). This is limited to the validator and Boolean coverage actually implemented.

Independent WebIFC 0.0.81 decoded the void relation and placement reference and computed a 32-triangle host volume of 2.200000032782554 m³ (receipt `20261228T020447892Z-39964-s69idz`). `ifc-wall-opening-webifc.mjs` uses the existing ticket-local WebIFC dependency supplied as its command-line package root. The small numeric difference is within 1e-5 m³.

`ifc-wall-opening-producer.test.ts` proposes `insertIfc4x3WallOpeningSteps` and its input shape; neither is an established API. Its first assertion is deliberately red because this function is absent (receipt `20261228T020529913Z-40958-13uswg`). The subsequent diff, source preservation, containment and undo checks have not run. Byte-exact export undo, actual producer geometry, millimetre conversion and rejection paths remain future acceptance work.
