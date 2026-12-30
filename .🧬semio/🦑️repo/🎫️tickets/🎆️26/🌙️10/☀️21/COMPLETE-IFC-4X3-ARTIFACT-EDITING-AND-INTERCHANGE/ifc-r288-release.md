# R288 varying rectangular IFC4.3 sections

The native occurrence and mapped Type previews render a straight sectioned solid with changing rectangular dimensions at ordered stations. Axis-aligned profile placement admits an authored 2D translation. Intermediate stations contribute their own rings. The neutral IFC4.3 example contains three sections, 12 vertices, 20 triangles and a positive enclosed volume of 292/3 m³, including a translated middle profile. Native source downloads remain byte-exact. The same geometry evaluator serves both previews.

The renderer refuses rotated profiles, mixed profile types, degenerate sections, unordered stations and authored longitudinal offsets. Curved directrices remain outside this support. The Type preview reports its existing geometry-only finding.

| Evidence | Managed run |
| --- | --- |
| Unit red demonstrated absence of support for native variation | `20261230T010405394Z-28850-bzwcvr` |
| Neutral topology, analytic section volume and refusal cases, 14 tests and 87 assertions | `20261230T010504958Z-32240-pryq32` |
| Virtual strict TypeScript and independent package agreement | `20261230T010516880Z-32957-lpbqqm`, `20261230T010632765Z-37017-lcsr2m` |
| Exact Chromium model and Type painting, exact bytes and regression cases, 5 tests and 21 assertions | `20261230T010825099Z-43304-u5l3jr` |
| Stock Firefox 162.0.1 exact occurrence and Type native downloads, both with 105,095 nontransparent pixels | `20261230T010734988Z-40322-scrq02` |
| Independent WebIFC 0.0.81 matches all vertices, side planes and volume despite reporting absent optional profile references | `20261230T010620175Z-36338-w1h3n8` |
| Independent Decimal.js analytic oracle | `20261230T010802960Z-42053-vcmym2` |

The authenticated candidate holds nine files and 6,605,161 bytes with inventory `52beb358ce61f1b49430ae7a86d1aa7146a4a775355f6d9e7192a7d6e8cc1fea`. The installation plan is `dc6df79fe1f891967562500a3a9e381dc31f739e8b07109c0f57a444a8dff92b`. [Independent standards and geometry audit](ifc-rectangular-sectioned-independent.md)

Ordinary topology and strict TypeScript passed (`20261230T011541349Z-67045-qm9t8a`, `20261230T011541346Z-67043-c0xg0l`). Ordinary asset bytes, Pages stage and independent checkout audit agreed (`20261230T011549740Z-67469-depi56`, `20261230T011557475Z-67815-hqtdx2`, `20261230T011605722Z-68227-pp9m9w`). The full inventory covers this feature in cumulative exact R289. [R289](ifc-r289-release.md)
