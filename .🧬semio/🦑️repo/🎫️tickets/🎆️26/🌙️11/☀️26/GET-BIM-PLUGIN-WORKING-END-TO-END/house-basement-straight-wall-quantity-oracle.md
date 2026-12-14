# Basement straight wall quantity oracle

Independent IfcOpenShell 0.8.4.post1 read and shape calculation on both historical IFC4 captures: acceptance-1796803866284-2d4b3063/Family-House.ifc and house-content-preview/ifc-flight-without-body.ifc. Both yield identical rows #4293–4322, products and computed geometry volumes. This is historical output evidence, not a Rust execution.

| Wall ordinal and product | Length, width, height | Footprint | Gross side / net side | Gross / net volume | Geometry volume | Openings |
| --- | --- | --- | --- | --- | --- | --- |
| 5, #623 w-b-east-1 | 1, 0.37, 2.6 | 0.371060327 | 2.6 / 2.6 | 0.964756851 / 0.964756851 | 0.9647568510190005 | none |
| 6, #635 w-b-east-2 | 4, 0.37, 2.6 | 1.481060327 | 10.4 / 10.4 | 3.850756851 / 3.850756851 | 3.8507568510189962 | none |
| 7, #647 w-b-north | 10, 0.37, 2.6 | 3.7 | 26 / 25.2 | 9.62 / 9.324 | 9.324000000000014 | #970, #1005 |

#647 opening profiles #966 and #1001 are each 0.8 × 0.37, extruded #967/#1002 by 0.5. Their locations have horizontal positions 7 and 1.8 respectively, so their two 0.8 × 0.5 side rectangles are disjoint: union 0.8 m², deduction 0.8 × 0.37 = 0.296 m³. Related window fills #996 and subsequent west fill have 0.8 × 0.5 dimensions. QTO relation IDs are #4302 → #623, #4312 → #635, #4322 → #647; each set owns the preceding eight scalar rows. The wall type is basement wall 37: type #261 with layer set #265 and total width 0.37; authored storey height is 2.6.

Candidate scopes: #623 and #635 are source ordinals 5 and 6, straight, basement flat profiles with no hosted openings, but their joined footprint areas differ from length × width, so use the source join-trimmed footprint and the paid flat swept wall proof rather than a rectangular shortcut. #647 is ordinal 7, straight and flat with two valid openings; the current uncut roof quantity cursor rejects nonempty opening inventory and cannot be reused as a proof of net quantities. It needs a paid union of valid opening rectangles and layer deductions under the same retained wall/opening source. IFC shape volume confirms the net result; the opening shape geometry alone was empty through the generic opening entity iterator in this environment, so dimensions were independently read from its IFC rectangle profile and extrusion.
