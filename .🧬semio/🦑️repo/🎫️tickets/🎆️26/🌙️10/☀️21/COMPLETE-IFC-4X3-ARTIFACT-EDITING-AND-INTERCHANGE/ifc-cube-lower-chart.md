# Original cube lower curves: direct UV interpretation excluded

For the unmodified official cube (SHA-256 `c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161`), each bare 2D lower IfcPolyline belongs to an IfcEdgeCurve also referenced in a side AdvancedFace loop. If one hypothesizes that the literal two source coordinates are **directly and without transformation** the adjacent B-spline surface's (u,v), the entire polyline lies strictly outside that surface's authored v domain:

| edge / 2D curve | side face / surface | raw second-coordinate interval | surface v domain | exact gap |
| --- | --- | --- | --- | --- |
| #49 / #48 | #131 / #122 | [-1/2, 1/2] | [3, 4] | 5/2 |
| #53 / #52 | #147 / #138 | [-1/2, -1/2] | [0, 1] | 1/2 |
| #57 / #56 | #163 / #154 | [-1/2, 1/2] | [1, 2] | 1/2 |
| #61 / #60 | #179 / #170 | [1/2, 1/2] | [2, 3] | 3/2 |

Each 2D IfcPolyline is affine between its two endpoints, so its second coordinate lies in the displayed interval for every curve point. The gap is the exact difference between the v-domain lower knot and the greatest second-coordinate value, in the respective source numeric coordinate domains; it is not a physical length or tolerance. Even at endpoints, a direct identity-chart interpretation cannot select any point in the side surface's native v domain. This is a negative test of that specific proposed mapping only. It does not show that the curve is intended as a pcurve, rule out a separately authored or standards-authorized transformation, or establish that a mapped curve would match the 3D geometry. The file still supplies no explicit pcurve association; no arbitrary XY lift, embedding, face trim, shell or solid is admitted.

The ticket-only native owner `ifc-cube-lower-chart.ts` pins the exact original file, uses the real STEP parser and spline-surface owner, checks face/surface, bound/loop/oriented-edge/edge/curve incidence, checks that the original curve points are 2D, and extracts authored decimal knot and endpoint tokens into exact integers at scale 10^16. Schema-first cases are `ifc-cube-lower-chart-case.json` and `ifc-cube-lower-chart.schema.json`. WebIFC 0.0.81 independently reads each face, edge, curve, knot domain and endpoint; Three.js Vector2 confirms the same inequalities. Python Fraction independently reads original source declarations and verifies every exact gap (20261231T201225267Z-9363-o9iaxk). Initial missing-owner red was 20261231T201056516Z-23698-v0x1w5; native/WebIFC/Three test passed 1 case / 27 assertions in 20261231T201155453Z-82458-88lrtf; strict TypeScript passed 20261231T201235265Z-17381-oiyoeb. Input mutation and cancellation refuse. No new browser, ordinary source, release or registry changes.
