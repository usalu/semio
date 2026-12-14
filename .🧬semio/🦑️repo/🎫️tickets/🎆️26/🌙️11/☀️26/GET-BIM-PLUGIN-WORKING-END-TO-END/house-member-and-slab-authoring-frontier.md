# IFC4 member and slab authoring frontier

The independent IfcOpenShell oracle [verify-member-slab-authoring.py](verify-member-slab-authoring.py) matched both retained Family House exports. After opening #5339 the next two groups belong to a column and beam; all four slab groups carry a thermal-derived marker.

| Rows | Product | Phase | Derived marker |
| --- | --- | --- | --- |
| 5340–5342 | c-b-support, #1864 | Existing | none |
| 5343–5345 | bm-b-support, #1872 | Existing | none |
| 5346–5348 | sl-a, #1881 | New | Pset_SlabCommon.ThermalTransmittance |
| 5349–5352 | sl-b, #1904 | Existing | Pset_SlabCommon.ThermalTransmittance |
| 5353–5355 | sl-g, #1930 | New | Pset_SlabCommon.ThermalTransmittance |
| 5356–5358 | sl-u, #1956 | New | Pset_SlabCommon.ThermalTransmittance |

Warm energy inference emits this slab marker only after positive floor or ceiling energy surface with slab holder, computed thermal value and absence of an authored override. The captured rows alone do not authenticate that inference for arbitrary inputs. A paid slab envelope witness remains necessary.

A private source-bound phase writer and source adapter are staged with a separate fixture splice; they have been parsed by rustfmt only. The snippet must be inserted before retirement of previous_upper_door, and beam_authoring must remain live as the first slab predecessor. No compiler or runtime verification was performed.

The warm horizontal source divides each room region by neighboring-storey rooms, creates an interior sample per resulting part, then chooses a same-storey slab containing that sample (thickest valid type, ties by key). A void can trigger a geometric overlap fallback. Each selected part contributes only when its layer stack admits the thermal construction and the sum of corresponding part areas is positive. Consequently a bounded witness must preserve the partition and selection rules, including competing slabs and holes; neither IFC product quantities nor a positive overall slab area proves the warm marker. The private slab writer supports both phase and marker decisions but has no concrete applicability adapter yet. A separate paid source cursor tests the authored override key in source order.

In the authored House snapshot all four slab types have nonempty layers, positive finite thickness and conductivity, and no occurrence-level Pset_SlabCommon.ThermalTransmittance override. The private slab thermal-stack donor authenticates those conditions one key byte and layer at a time; it does not by itself prove a warm surface. The source cursor and typed writer are staged separately and remain uncompiled.

The private ordered 1453 suffix is in 🗑️generated/slab-suffix-1453.json. Native source-extension verification completed with 583 overlay files, 407 steps and 17 parsed files; it reported four pre-existing live drift paths and did not compile or execute Rust. Two independent IFC captures and Shapely gave single, hole-free candidate part areas: attic/upper 4.23030625 m², basement (no lower storey) 25.1027 m², ground/basement 15.504125 m², upper/ground 4.18403125 m². This geometric comparison is evidence, not execution of the paid witness.

The new witness composes source-scoped room bounds, unique same-storey slab rectangular core and hole exclusion, a nearest-lower-storey census, and a paid neighbor intersection (or no-lower room gross area). It verifies the bounded-space seed for warm fallback and confines the Boolean result to the paid room box. The adapter also checks the thermal stack and authored override before publishing any slab marker. One-item/64-work source review estimates at most 57 charged units on first-slab pending-row validation; no funded run verifies progress or output. The fixture reconstructs room owners because earlier room owners are retired.
