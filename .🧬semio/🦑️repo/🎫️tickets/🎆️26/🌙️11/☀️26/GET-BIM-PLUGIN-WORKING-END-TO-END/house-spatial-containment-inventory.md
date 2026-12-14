# House Spatial Containment Inventory

Independent IfcOpenShell inspection run 20261213T062127750Z-33856-iebg4p compared the two retained historical IFC4 captures Family-House.ifc and ifc-flight-without-body.ifc. All five hosts, ordered child IDs and IFC classes match. These are capture observations, not current Rust runtime evidence.

| Row | Authored host | IFC host | Children | Child IFC classes and counts |
| --- | --- | --- | ---: | --- |
| 4131 | st-attic | #483 | 7 | Wall 4, Slab 1, Roof 2 |
| 4132 | st-basement | #487 | 17 | Wall 7, Door 1, Window 5, Column 1, Beam 1, Slab 1, Stair 1 |
| 4133 | st-ground | #489 | 60 | Wall 9, Window 9, Door 5, Member 7, Slab 1, Covering 2, Stair 1, Railing 3, Ramp 1, SanitaryTerminal 2, Furniture 5, BuildingElementProxy 1, LightFixture 2, CableCarrierSegment 1, Annotation 11 |
| 4134 | st-upper | #493 | 30 | Wall 10, Door 3, Window 11, Slab 1, Covering 2, Railing 1, Furniture 2 |
| 4135 | bldg-1 | #479 | 1 | Grid 1 |

Ground children are in occurrence emission order: walls, opening fills in authored order (doors/windows interleaved), wall sweeps, slab, ceilings, stair and railings/ramp, hosted families, cable tray, and eleven annotations. Child IDs are strictly increasing in these captures, but this is an observation rather than an ordering contract. Space occurrences and assembly children do not appear in these containment lists; their relationships are earlier aggregates.

Warm emit_links in 🚪️io/📤️export/🏗️ifc/🧬️data/🦀️.rs consumes the storey-keyed contained map first, then the building-keyed in_building map, then type relationships, material associations, quantities, authoring and user property cohorts. The keys are authored host keys; rooted GUID input is IFCRELCONTAINEDINSPATIALSTRUCTURE: plus the key. Source context appends each child when its product is emitted, so preserve that order rather than sorting IDs as an assumed rule. These five rows immediately follow #4116 declaration and #4117–4130 aggregations, preceding #4136–4168 type links and #4169–4226 materials.

A paid solution needs a source-scoped per-host compact occurrence inventory populated as products commit, retaining typed ID, host identity, graph nonce, source ordinal and occurrence order. IFC storey receipts and IfcGridProduct can authenticate hosts and grid; IfcAnnotationProduct.storey authenticates annotation host. Existing writer-specific product receipts cover many categories, but IfcSpaceInventory contains spaces only and is not a containment inventory. A bounded two-pass scan over authenticated receipts can create the variable-length child list; the five-child SpatialLinkRow donor is insufficient for the 60-child ground list. Retain compact proofs before retiring large mesh/source owners.
