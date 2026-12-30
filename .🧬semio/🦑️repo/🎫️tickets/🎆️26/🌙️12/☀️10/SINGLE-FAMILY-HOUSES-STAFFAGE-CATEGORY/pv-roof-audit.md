# PV roof and sculpture audit

Read-only inspection of the current context model, catalog solids and earlier context reports. Roof coordinates in authored extrusions use the zx profile order.

- Seven garden sculptures use distinct fan, pergola, butterfly, sail, helix, wave and wing arrangements, with 3–6 panels each. Slope Cantilever has no sculpture. The existing ground test checks sculpture base support, but does not check panel-to-panel or panel-to-building intersections.
- Corner Football has a large turf playing roof; Hillside Badminton has a paved roof terrace. Street Court’s upper roof deck adjoins the court and its stair; the lower roof terrace has a table and chairs. Apparent empty areas can serve play or circulation.
- The prior visual review identifies both Twin Cantilever lower roofs as accessible terraces and excludes Stacked Box’s narrow middle gravel remnant. The Twin upper roofing strip and stair enclosure already carry PV.
- Courtyard Pool’s east-cantilever is a fixed bone at [16.5, 2.3, 5.85]. Its 4.7 × 3.6 m roof over-slab spans x 16.5–20.1, z 6.15–10.85 at y 4.07. The `balcony-gravel` finish covers it at y 4.15, with glass guards, a rail and a stair. `building.cantilevers` explicitly names it a balcony. It is occupied, not a vacant roof candidate.
- Existing corner probes establish support at the eight corners of each full-thickness module and module separation. They do not prove continuous clearance, roof-edge setbacks, access routes, drainage or fixings. A new field should receive evaluated-pose surface, clearance and access checks as well as an independent geometry check.

## Sculpture panel separation

The full-thickness convex panel boxes were tested pairwise with 3D separating axes from the box faces and crossed edge directions. Corner Football fan panels 1/2 and 2/3 overlap: maximum separating-axis gap −0.02941 m for each pair. The other six sculptures have positive minimum maximum-axis gaps: pergola 0.180 m, butterfly 0.265 m, sail 0.448 m, helix 0.557 m, wave 0.286 m and wing 0.209 m. These are separating-axis gaps, not Euclidean nearest distances. The query checks panels only, not supports, surrounding buildings or ground.
