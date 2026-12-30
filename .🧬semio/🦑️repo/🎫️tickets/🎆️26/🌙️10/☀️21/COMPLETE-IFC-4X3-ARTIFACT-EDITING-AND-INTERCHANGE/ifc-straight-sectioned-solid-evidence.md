# Straight IFC4.3 horizontal sectioned solids

The supported Body shape follows an explicit two-point horizontal polyline through increasing native length stations. Every station uses the same authored closed area profile and the default transverse axes. The evaluator maps profile X to the horizontal side vector and profile Y to global up, checks native units and exact station ownership, then builds closed caps and faces in the actual IFC placement frame. It accepts explicit closed polylines and indexed profiles already supported by the native profile reader.

The repository's official sectioned-solid sample retains a gradient curve over line, clothoid and circular alignment segments. Its Body #116 is a distinct curved case and still reports its scope diagnostic with the original IFC bytes available. It supplies independent source identities for the future curve evaluator.

| Evidence | Managed run |
| --- | --- |
| Unsupported straight-Body baseline | `20261230T004610113Z-77434-piuoi4` |
| Neutral Three.js bounds, signed volume, closed edges, placement/units and six refusal cases | `20261230T005128176Z-93097-rgf6ah` |
| Exact R286 Chromium straight preview, curved refusal, native downloads and Pages recovery | `20261230T005039764Z-90621-u8ysx1` |
| Strict application and worker compilation | `20261230T005022046Z-89755-9g7zaf` |

The [neutral fixture](ifc-straight-sectioned-solid.json) expects 8 vertices and 12 triangles for a 4 m by 2 m rectangle swept between stations 2 m and 8 m. Three.js independently produces bounds [7, 5, 1] to [13, 9, 3] and 48 m³. A separate test checks millimetre units and rotated local placement.

The IFC model contract is described by buildingSMART. The linked pages redirect to its working draft. [Horizontal sectioned solid](https://standards.buildingsmart.org/IFC/DEV/IFC4_3/HTML/lexical/IfcSectionedSolidHorizontal.html) · [Linear placement axes](https://standards.buildingsmart.org/IFC/DEV/IFC4_3/HTML/lexical/IfcAxis2PlacementLinear.html) · [Distance expression](https://standards.buildingsmart.org/IFC/DEV/IFC4_3/HTML/lexical/IfcPointByDistanceExpression.html)
