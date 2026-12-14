# Historical House Railing Sequence

Both captures listed and SHA-pinned in [ground-bay-history.vectors.json](ground-bay-history.vectors.json) agree on this row structure. This is historical output evidence, not execution of cut 5292db196d4842b19d20670421ba0e8147c07e4bfecdea4a90ce90fef3f2b77d.

| Rows | Authored tag | Product | Points / triangles | Parent placement |
| --- | --- | --- | --- | --- |
| 2089–2094 | rl-cellar | IFCRAILING GUARDRAIL | 80 / 124 | #488 |
| 2095–2100 | rl-cellar:infill | IFCPLATE SHEET | 56 / 84 | #488 |
| 2101–2106 | rl-main | IFCRAILING GUARDRAIL | 58 / 92 | #492 |
| 2107–2112 | rl-main:baluster | IFCMEMBER POST | 280 / 420 | #492 |
| 2113–2118 | rl-ramp-left | IFCRAILING GUARDRAIL | 106 / 172 | #488 |
| 2119–2124 | rl-ramp-right | IFCRAILING GUARDRAIL | 106 / 172 | #488 |

Every six-row sequence emits Cartesian point list, triangulated face set, Body/Tessellation shape using context #5, product definition, local placement relative to the shown storey with axis #2, then the typed product. The tags after the colon are generated companion product tags. IfcOpenShell inverse inspection confirms #4128 aggregates #2094 → #2100 and #4129 aggregates #2106 → #2112 in both captures. The first railing GUID is 1zFrX_h8kitfcHGgWxWKl9.

The first integration target is source-authorized rl-cellar ordered mesh, transferred through paid point-list and face-set receivers, followed by typed shape, definition, ground-storey placement and IFCRAILING receipt. Retain the source and graph until all borrowed mesh output has been paid and published; defer the separately emitted infill without claiming a completed railing family. Existing stair mesh and roof tessellation paths are candidates for shared paid receiver work, but exact reuse and authored geometry authority remain to be verified against this cut.

Inspection used light managed run 20261212T235947994Z-54278-pd07n9. No compilation or live source edit was performed.

The warm writer is `🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs::railing` lines 86–107: it uses the authored row and inferred solid, excludes BALUSTER and INFILL in `mesh_where`, emits companions through `part_of`, records aggregation, containment, authoring, material and quantity obligations. Its `emit` iterates authored railings. This is synchronous warm source; it does not prove a paid source producer exists.

Independent IfcOpenShell inverse run 20261213T000056407Z-55435-lvh37f: #2094 has aggregation #4128, containment #4133, material #4175, and property relations #4857 and #5378; #2100 shares #4128 and #4175. #2106 has aggregation #4129, containment #4134, material #4173 and property relations #4861 and #5381; #2112 shares #4129 and #4173. #2118 and #2124 each have #4133 containment and #4173 material, plus property relations #4865/#5384 and #4869/#5387 respectively.


## Authored ordinal and current receipt

The retained ordered-map core stores strictly key-ordered pages. Its `get_index` and `iter` traverse the same page and slot order; warm `circulation::emit` iterates the same map. Therefore the source JSON insertion order does not determine export order: the four House keys sort rl-cellar, rl-main, rl-ramp-left, rl-ramp-right, matching these historical groups. This assumes the ordinary map invariant.

In private `house-bcf-stairs-and-first-guardrail`, root `first_railing_mesh_issued`, `railing_body_issued` and `railing_product_issued` signatures match the lower writer entry points and callback shapes under source inspection. The lower product carries ordinal zero, graph nonce, storey placement and committed body. No concrete signature mismatch was found; compilation and mounted execution remain unproven.
