# House stair-flight quantity vectors

IfcOpenShell independently inspected the three IfcStairFlight instances and their actual IfcElementQuantity relationships in both retained IFC4 exports. All values, tags, IDs and GlobalIds below agree. Run 20261213T090330192Z-73579-x0l75p. The four rows per group are Length, Width, Qto_StairFlightBaseQuantities, and relation, in that order.

| Product / tag | Rows | Treads × tread | Width | Length | Quantity GlobalId | Relation GlobalId |
|---|---|---:|---:|---:|---|---|
| #2062 sr-cellar:flight0 | #4842–4845 | 12 × 0.22 | 0.9 | 2.64 | 1rljg$4olQHLeOU59uTZgx | 2d3UMS22fvSzyzLjnfcRkU |
| #2076 sr-main:flight0 | #4846–4849 | 7 × 0.26 | 0.9 | 1.82 | 0L9RE_VgANgrSv9yEw6dI4 | 0fYU8iGSs3gus1p_w6HBjo |
| #2082 sr-main:flight1 | #4850–4853 | 6 × 0.26 | 0.9 | 1.56 | 2Geau4BRpkgY_CCUOwy24r | 3ghZvSPQK4rZ$uaueXAnzd |

Warm stair-run code calculates straight flight.length = treads × tread; the IFC writer takes that scalar and run.width. Thus length is horizontal travel, not the 3D stair length or mesh bounding-box extent. For example, IfcOpenShell measures the first flight body bounding box as 0.9 by 2.66 in plan, not 2.64; its treads contain physical overhang. The preview capture has no body for #2076, whereas the acceptance capture does; its occurrence and QTO are present in both.

The flight part is issued with tag <stair-id>:flight<index>, but it is not registered in links.elements. The warm data emitter resolves the product ID through that mapping and falls back to #<entity-id>, then appends the quantity set name. The exact raw rooted keys are #2062:Qto_StairFlightBaseQuantities, #2076:Qto_StairFlightBaseQuantities and #2082:Qto_StairFlightBaseQuantities. Independent reimplementation of the warm FNV/mix IFC GUID hash reproduced all six quantity and relation GlobalIds above (run 20261213T090342501Z-73613-tv0dpv). These row-number-based keys describe these two captures; a general writer must derive them from the actual emitted product row.
