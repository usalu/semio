# House railing quantity vectors

IfcOpenShell independently inspected both held IFC4 exports: all four products, quantities, relationships and values agree (run 20261213T090430182Z-73922-sadp87). Each four-row group is Length, Height, Qto_RailingBaseQuantities, relation. Widths below are not involved; all measures are lengths in metres.

| Product / tag | Rows | Length | Height | Quantity GlobalId | Relation GlobalId |
|---|---|---:|---:|---|---|
| #2094 rl-cellar | #4854–4857 | 5.9 | 1 | 0PdZr6qJyloJRhgRXDPZG$ | 3obxMiUAsxp_QoaK9MaH$d |
| #2106 rl-main | #4858–4861 | 4.7 | 1 | 0FIdtjnsaKIsHYMsEYeqr1 | 1NVPWGb8NOB2Ugr636SAXZ |
| #2118 rl-ramp-left | #4862–4865 | 12.119202405 | 0.9 | 2Jeb721kx3bFxknYBNIlch | 1U_9De1IaTZEY7MYQPFE0Q |
| #2124 rl-ramp-right | #4866–4869 | 9.919202405 | 0.9 | 3dTbkJtMaqbpmkoUZbxRME | 2YSS9a$1WwTq4AHbAXtYXV |

The warm writer emits and contains each primary railing using its authored ID, recording it in links.elements. Their raw rooted set and relation keys are respectively rl-cellar:Qto_RailingBaseQuantities, rl-main:Qto_RailingBaseQuantities, rl-ramp-left:Qto_RailingBaseQuantities, and rl-ramp-right:Qto_RailingBaseQuantities. Independent reimplementation of the warm GUID hash reproduced all eight captured IDs (run 20261213T090449561Z-74004-f4t57e). Registration remains true even though the cellar railing aggregates infill #2100 and the main railing aggregates baluster #2112.

The two unhosted source paths sum to 2.5+0.9+2.5=5.9 and 2.8+1.9=4.7. The two ramp railing authoring records have empty paths and identify host rp-entry on Left and Right sides respectively; warm hosted quantity uses host-generated paths, so using the empty authored path would incorrectly give zero. Height is the authored railing height.

The immediate successor is two Qto_RampFlightBaseQuantities groups: #4870–4873 for #2132 rp-entry:flight0, Length 3.75 Width 1.2; #4874–4877 for #2138 rp-entry:flight1, Length 2.75 Width 1.2. These are aggregate parts of ramp #2126 under #4130 and are not contained products; their fallback rooted keys are #2132:Qto_RampFlightBaseQuantities and #2138:Qto_RampFlightBaseQuantities. The same independent hash matches their four stored GUIDs.
