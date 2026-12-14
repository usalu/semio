# House material relationship frontier

Read-only source and two historical capture comparison, 2026-12-13 UTC. The two retained IFC4 exports have identical 58 IFCRELASSOCIATESMATERIAL rows (#4169–4226), including GUIDs, ordered members, and definitions.

## Warm construction

The warm export data/🦀️.rs emit_links builds ids from links.elements mapping entity ID to original element key, then extends it with links.types mapping each type entity to {kind}-type:{authored type key}; absent IDs fall back to #<entity id>. It drains links.materials in its map order and emits IFCRELASSOCIATESMATERIAL rooted with key(elements[0]), with the member vector unmodified and the material definition as the last argument. Thus GUID input is the IFC entity name plus the FIRST associated element’s resolved original key, not the material key. For type elements the key includes the type-family prefix; roof layer products are created by product() but never registered by contain(), so their relation keys use the # fallback. Definition ordering is numeric definition ID, not occurrence order.

Direct cohort GUID source keys in order: `rp-entry`, `#1971`, `#1965`, `#2009`, `column-type:ct-chs-168`, `#1985`, `ws-cross-wall`. The roof layer IDs rather than their tagged names are used because horizontal/🦀️.rs creates parts without adding them to links.elements; wall sweeps call contain and register their run keys.

## Census

- #4169–4175: 7 direct IFCMATERIAL cohorts, definitions #114, #138, #150, #186, #210, #222, #234; members in captured order below.
- #4176–4188: 13 IFCMATERIALLAYERSET type cohorts: six wall types, three slab types, two ceiling types, two roof types. One related type each, in definition ID order.
- #4189–4218: 30 IFCMATERIALLAYERSETUSAGE wall occurrence cohorts, one wall each, in wall product emission order.
- #4219–4222: 4 slab usage cohorts, attic, basement, ground, upper.
- #4223–4226: 4 ceiling usage cohorts, kitchen, living, child, master.

## Direct cohort capture

```ifc
#4169=IFCRELASSOCIATESMATERIAL('0p8m3TvexTMwnAHS8v3L4n',$,$,$,(#2126),#114);
#4170=IFCRELASSOCIATESMATERIAL('07ISbeEEXy3RzjotB9olAI',$,$,$,(#1971,#2003),#138);
#4171=IFCRELASSOCIATESMATERIAL('1DfUjRvJ12hsVqN8Gha$FC',$,$,$,(#1965,#1997),#150);
#4172=IFCRELASSOCIATESMATERIAL('0wKvfQRIVN$W80uj0$T0Re',$,$,$,(#2009),#186);
#4173=IFCRELASSOCIATESMATERIAL('2mERuZUoZZhJKnDOH1nI4P',$,$,$,(#343,#350,#1864,#1872,#2112,#2106,#2118,#2124),#210);
#4174=IFCRELASSOCIATESMATERIAL('34gA35sirt$6o8JHBxblAm',$,$,$,(#1985),#222);
#4175=IFCRELASSOCIATESMATERIAL('3CmwMRnlXDtSlM4XcHwQX3',$,$,$,(#1733,#1752,#1771,#1790,#1809,#1828,#1847,#1977,#1991,#2100,#2094),#234);
```

## Existing proof routes and lifetime

Writer bootstrap owns source-indexed material and type receipts, including wall/slab/ceiling/roof layer-set associations, and column/beam profile cursors. The staged 0700 ramp material binding introduces a typed ramp-to-material path. Existing IFC wall usage carriers include IfcWallMaterialUsage with verify_first_wall_material_receipt_step, verify_swept_wall_material_receipt_step, verify_west_wall_material_receipt_step, verify_curved_wall_material_receipt_step, verify_ground_curved_wall_material_receipt_step and verify_upper_curved_wall_material_receipt_step. Horizontal usages use IfcFirstSlabLayerUsage and IfcCeilingLayerUsage; roof layer products use IfcRoofLayerProduct. IFC direct member and circulation material bindings still need compact typed proofs for every member, not only the containment occurrence ID. Preserve such evidence before carrier retirement; the 0644 fixture retires repeated ceiling product/body/usage within its loop. This is a source inventory, not evidence that all those proofs are exposed by current accessors.
