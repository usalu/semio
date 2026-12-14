# First IFC4 Structural Beam

Warm structural analysis iterates source-derived analytical members in key order. After the world-relative analysis placement and root at #3599–3600, the first House member is the straight beam at #3601–3606: two world points, an open polyline, an axis-context Reference/Curve3D shape, a product definition, and an IFCSTRUCTURALCURVEMEMBER using the existing up direction. The column immediately follows; surface members have a different path and are out of this donor scope.

The beam source proof compares the first beam key bytewise with the first raw keys in the other three structural families. It conservatively rejects an earlier or equal key even when that other member might later prove ineligible. It requires the already sealed straight-level I-beam plan and storey levels, which establishes valid beam profile, axis and absence of joins. It examines all 24 swept-section vertices one per turn to match the warm solid bounds before world transformation. Curved, sloped, joined, and other profiles need separate proofs.

Ticket-local staged files, rustfmt-parsed only:

- `🗑️generated/ifc-first-structural-beam-source.rs`: `d330c4129b988c118f21adb5c7c53e268f9de151550e19ba1bd5701f73686578`.
- `🗑️generated/ifc-structural-curve-row.rs`: `1c98ce3da56fc27635aa0936636b6db09e12a502b5ba1bf9c3347112d6f61521`.
- `🗑️generated/ifc-original-first-structural-curve.rs`: `5cee06298249eff4b695a747a7600897012c03a1cebaed456a324e08f5c658b4`.

IfcOpenShell run `20261213T055038975Z-27253-3529ah` independently checked the captured IFC member against authored House ordering, world transform, profile and shape. This validates the fixture and formulas rather than executing the private Rust donors. Compilation, a paid 64-unit fixture, mutation rejection and downstream structural families remain required.
