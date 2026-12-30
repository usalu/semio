# IFC4.3 AdvancedBrep cube boundary diagnostics

The original buildingSMART cube #181 has four 2D IfcPolyline boundaries attached to 3D IfcVertexPoint pairs. The paths are edge #49 → curve #48, #53 → #52, #57 → #56, and #61 → #60. The existing bounded boundary inspector now records that authored dimensional difference. The localized message asks for a verified mapping and preserves the existing generic AdvancedBrep finding. No preview geometry or write command is added. Selection Focus and PNG remain disabled for this unsupported body, and native IFC downloads exactly match the original.

The schema describes the original asset and all four edge/curve pairs. WebIFC 0.0.81 independently traversed the shell and both endpoints of each curve. The implementation uses the same bounded cancellation and graph custody as the existing B-spline diagnostics. Tests cover a valid independent 3D point-list control, mixed-dimensional input, a missing entity, bounded traversal and cancellation.

| Evidence | Managed run |
| --- | --- |
| Source red with independent WebIFC agreement, ordinary owner missing all four findings | `20261230T060407825Z-52709-3cddvs` |
| Neutral contract, independent WebIFC and cancellation or malformed controls | 3 cases and 13 assertions, `20261230T060603928Z-58433-tc20cj` |
| Exact R321 packaged browser red after waiting for its existing generic diagnosis | `20261230T060603924Z-58435-hyspnd` |
| Combined strict and independent builds over the exact R322 profile candidate | `20261230T060707480Z-61425-z6p9be`, `20261230T060712807Z-61717-1dm49z` |
| Combined Chromium original cube and basin, I-profile details and invalid source diagnostic | 5 cases and 57 assertions, `20261230T060721370Z-62145-d33ggh` |
| Stock Firefox 162.0.1, original cube in German and source-exact native IFC | `20261230T060721369Z-62144-px9d67` |

The isolated combined package has nine assets and 6,755,538 bytes, pin `df36d673933808faf85b5d41f9c2baa9f144d3668f19896ed249fe655f3f2993`. Ordinary source awaits the release cut. [Dimensional authority](ifc-cube-advanced-brep-dimension-authority.md) · [R322 base](ifc-r322-release.md)
