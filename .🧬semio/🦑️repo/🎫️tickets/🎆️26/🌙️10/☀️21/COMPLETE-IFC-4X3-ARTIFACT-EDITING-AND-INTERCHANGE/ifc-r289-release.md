# R289 straight indexed IFC4.3 section paths

Native straight horizontal directrices now admit ordered collinear intermediate vertices in both IFC polylines and indexed polycurves. Indexed line segments follow their explicit connected source indices. The straightness proof is shared with grid placement and uses the exact authored binary64 coordinates. Uploaded sources with direction reversal, repeated points, vertical slope, a bend as small as one represented coordinate step, an indexed arc, or inconsistent segment connectivity retain a scoped diagnostic.

The neutral fixture's diagonal directrix measures 20 m and sweeps the same 48 m³ body in all four valid encodings. Exact Chromium runs confirmed identical preview PNG bytes for the two-point polyline and multi-segment indexed curve. Both downloads retained their own original IFC bytes. WebIFC independently verified the authored point order, 20 m length, eight end vertices and analytic side planes. Its tessellation inserts an intermediate ring on the same six planes and reports 48.00000066757201 m³.

| Evidence | Managed run |
| --- | --- |
| Initial red, all three new encodings absent | `20261230T011023803Z-49535-12j6wy` |
| Neutral differential and refusal checks, 10 tests and 30 assertions | `20261230T011250508Z-57861-i8pitn` |
| Existing section and grid native invariants, 24 section cases and six grid cases | `20261230T011135226Z-53678-z60tmm`, `20261230T011158367Z-54972-cev9hk` |
| Independent WebIFC 0.0.81 on exact IFC source | `20261230T011348819Z-60676-6iy9xi` |
| Exact Chromium indexed PNG comparison, source export, tapered solid, curved refusal and official grid, 5 tests and 29 assertions | `20261230T011242416Z-57417-h5gal5` |
| Virtual strict TypeScript and independent package agreement | `20261230T011144644Z-54237-iuewog`, `20261230T011226713Z-56446-1fbttw` |

The authenticated candidate contains nine files totaling 6,607,363 bytes with inventory `7d5338ba158006d102f1e45e54db84c02475a6824ebec26d68cd8c1428df58fc`.

The buildingSMART release URLs currently redirect to its IFC4.3 working-draft rendering. [IfcIndexedPolyCurve](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcIndexedPolyCurve.htm) · [IfcPointByDistanceExpression](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcPointByDistanceExpression.htm)

Stock Firefox 162.0.1 rendered 83,608 nontransparent pixels and downloaded exact indexed source SHA-256 `458bcf0ff1b54fc6ca90f160c0a062b1e4743c8952ebcc77a4e211336392164f` (`20261230T011413524Z-61861-mjd0fw`). Ordinary strict TypeScript passed and 30 native-source tests passed with 136 assertions (`20261230T011606754Z-68225-vhhozp`, `20261230T011605579Z-68226-4wfaro`). Source reproduced the candidate asset bytes (`20261230T011620891Z-69059-qvs24z`). The Pages stage and independent comparison both passed (`20261230T011624992Z-69313-ayro4y`, `20261230T011633629Z-69806-symvvc`). The exact cumulative Chromium sweep started under `20261230T011611848Z-68611-ifkbdz`.

The full exact Chromium regression passed 302 cases and 2,997 assertions across 228 files (`20261230T011611848Z-68611-ifkbdz`, verified `20261230T012447044Z-11494-aikm6w`).
