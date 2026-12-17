# Exact Twist Drill BRep Route

A round flat-bottom blind bore already has a certified box-minus-cylinder boundary, but this is not a twist drill tip. The existing through-bore certificate rejects blind bores, and a flat floor cannot certify a conical bore. Do not equate any of these shapes.

## Existing foundations

- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧱️certified-boundaries/🕳️bore-boundary/🦀️.rs`: `BoreBoundary::new` clips an aligned cylinder against rectangular stock, including blind flat-floor and through cases. Strict interior radial clearance and finite, tolerance-separated axial limits are required.
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🏗️solid-topology/🕳️bore-stock-proof/🦀️.rs`: topology proof verifies exact rectangular exterior, circular rims, cylinder seams, and an optional planar floor; it does not certify conical tips.
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🧿️solid-boundaries/🕳️countersunk-bore/🦀️.rs`: exact validated cylinder-plus-conical-frustum boundary for an already certified through-bore, providing a useful rim, seam, and pcurve pattern. It cannot represent a pointed drill apex.
- Native cone primitive, Boolean cut, and cone and cylinder analytic surfaces exist. Generic Boolean of coincident cylindrical/conical interfaces has previously failed pcurve and closed-shell validation for the countersink case, so success requires a native test rather than assuming it.

## Bounded construction

Admit finite positive radius, included angle strictly between 0 and pi, and axial tip penetration, with certified axis-aligned rectangular stock, an entry on its top or bottom planar face, strict radial clearance and no prior unproved modifications. Let half-angle be a, tip height h = r / tan(a), and D be apex travel from entry. For a full-diameter shaft require D > h plus tolerance. For a blind bore require D < stock thickness minus tolerance; construct a single closed boundary with the original box exterior, one inward cylindrical wall, and one inward analytic conical face terminating at an apex. Reuse shared circular rim edge and opposite coedge senses at the cylinder/cone junction. Use existing cone apex topology and surface/pcurve conventions rather than a zero-radius frustum. Validate private topology, exact same-parameter pcurves, closure, orientation, mass, point classification and tessellation before atomic publication. Propagate source and bore provenance only when proved from the resulting topology.

A fully open through-hole is the existing certified cylinder boundary only when the full-radius shaft reaches the opposite face: D >= stock thickness + h, with tolerance handling. If the apex breaks through but the full-radius shaft does not, the exit is a smaller circle on the conical wall; decline that transition until its separate truncated-cone boundary and certification are implemented. Refuse near-degenerate cases, off-axis entries, side grazing, non-rigid transforms, non-box or already modified stock not covered by a proof, mismatched units and non-finite quantities. Negative and positive Z require explicit mirrored topology or an exactly verified rigid transform.

## Neutral reference cases

For a 20 mm thick box, radius 3 mm, 118 degree included point angle, h = 1.802581857082682 mm. At 12 mm apex depth, shaft depth is 10.197418142917318 mm and removal volume is 3.0531413906946645e-7 cubic metres, using pi*r*r*(D-2*h/3). The central axis is empty down to D, while a point outside the diminishing cone remains stock. At D >= 21.802581857082684 mm the through removal is pi*r*r*0.02 = 5.654866776461628e-7 cubic metres. The range 20 mm < D < 21.802581857082684 mm is a partial breakthrough, not a full-radius through bore. Use an independent library cone-plus-cylinder mass and classification oracle with a neutral JSON fixture, and test both axial directions, midpoint cone section, rim/seam use, signed closed-shell volume, radius/depth/axis mismatches and refusal without publication.

## Integration prerequisites

A blind pilot certificate must prove exact cylinder radius, entry plane and sense, shaft extent, conical apex and point angle, exterior support and closure; expose it distinctly from `topological_open_bore`. Rivet and tap consumers must state the minimum full-diameter engagement and remaining bottom allowance; an apex depth alone overstates usable pilot depth. Durable replay, hover and commit must all check the same certificate and preserve verified material and stock provenance. No native constructor test has been staged because no pointed-bore public constructor exists; a meaningful test must accompany the new certified boundary, not assert a generic Boolean is supported. No native build was run during this audit.
