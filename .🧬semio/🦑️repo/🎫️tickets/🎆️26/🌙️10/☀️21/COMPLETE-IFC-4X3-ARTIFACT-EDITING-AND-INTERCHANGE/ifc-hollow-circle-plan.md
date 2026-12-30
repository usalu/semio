# Hollow circular profile candidate

Ticket-only, frozen transformer `ifc-hollow-circle-overlay.ts` exports `hollowCircleGeometrySource`, `hollowCircleExtrusionSource`, `hollowCircleCsgSource`, `hollowCircleCircularSource`, and `register`. It adds bounded `IfcCircleHollowProfileDef` extrusion for placed and mapped type preview and shares the existing swept-disk shell writer. Radius, thickness and bore must be positive, normal, finite and represented; invalid/collapsed dimensions refuse publication. Sampling uses the existing transformed outer-circle chord bound, with one pre-reserved mesh, cooperative cancellation and represented-precision triangle checks. Profile and solid placement, oblique/reverse extrusion and mapped reflection follow existing orientation ownership.

| Source under IFC 4x3 `io` | SHA-256 preimage | SHA-256 postimage |
| --- | --- | --- |
| `geometry.ts` | `bc79398ca14c6405ae204ad1b3242a780ba8dc74f573625e5dd95c4a52b36f44` | `f2412e0c15adb1bc9dde37de7ea89347f64bbf10458841e25c27518f97c5866f` |
| `geometry/circle.ts` | `175900dafde83d693b9ae66eb9e1b96098ec481cd2082aa88a46c4b1721a18fd` | `a4aef3c4afd2ab61e95ad75869ad0c374c3c84d3e3998f71dac4bb7473a7860d` |
| `geometry/csg.ts` | `efac1b0a23624c60e51b047a2c8296204cc94f4b6fd29616fbf8f9a1fe72b8bd` | `63010a84a6cc4baa3c36819bfc4164304d9e2d4f51ac9974754e4f5f90bd7e22` |
| `geometry/circular-solid.ts` | `0b81e5db9134756bd9103d57d26ae3df6060667e7324c9050ef86431127092f5` | `bd2469eae5b3febf85ef427ae4039afe4580c0d71217bfceeb6bd9cbd3d239b1` |

Baseline red receipt `20261229T143804605Z-65626-7y1yhk`; candidate neutral test green 6 tests / 40 assertions `20261229T143908443Z-67708-fgmm94`. Three.js independently checks annular area, signed volume and reflection; topology, value grant, cancellation, invalid dimensions, reverse extrusion and source preservation are checked. Existing swept-disk and ellipse regression 19 tests / 111 assertions `20261229T143934373Z-68621-9r27l4`. Independent WebIFC 0.0.81 on the same IFC Body produces 88 triangles and 15.61100359 cubic metres, equal to the independent eleven-chord annulus formula; analytic volume is 16.49336143 cubic metres. Receipt `20261229T143934353Z-68622-4hzhoo`. Strict TypeScript on all four transformed files passed `20261229T144021165Z-70179-0f5rhh`.

No ordinary source edits, browser test, or managed build were made. The WebIFC comparison establishes the placed occurrence geometry, while the neutral tests cover the separate mapped route.
