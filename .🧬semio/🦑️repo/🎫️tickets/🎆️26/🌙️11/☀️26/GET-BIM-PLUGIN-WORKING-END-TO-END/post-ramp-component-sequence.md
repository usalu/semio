# Historical Post-Ramp Component Sequence

Both captures in [ground-bay-history.vectors.json](ground-bay-history.vectors.json) were independently parsed using IfcOpenShell in run 20261213T002418796Z-70978-e408sf. This is historical output evidence, not execution of the current private cut.

#2157–2161 are fam-basin Family, Parameters and Solids JSON single values, a Semio_Authoring set, and IfcSanitaryTerminalType. #2162–2169 are cmp-basin: an eight-point, twelve-triangle mesh, Body shape and definition, point (1.7275, 6.4, 0.8), axis using #522 and #926, local placement relative to #488, and IfcSanitaryTerminal.

#2170–2174 introduce fam-bed in the same three-row authoring/type pattern as IfcFurnitureType. #2175–2182 emit cmp-bed-child: 22 points, 36 triangles, Body shape and definition, point (8.5, 4.5725, 0), axis using #522 and #973, upper placement #492, and IfcFurniture. #2183–2186 immediately serialize its length and width overrides in Semio_ComponentOverrides and define that set on the occurrence.

Warm `🚪️io/📤️export/🏗️ifc/🪑️components/🦀️.rs` defines `family_type`, `component` and `emit`. The family type is shared by family and occurrence kind; its authored parameters and solids are canonical JSON. The component uses inferred geometry transformed into its placement frame, queues containment, typing, quantities and authoring, and emits optional override rows immediately. `schema::inferences::components` declares dependencies on components, overrides, families, parameters, solids, materials, walls and levels.

The least repetitive paid phase needs a source-bound ordered family/type cache, bounded canonical family-row serialization, an incremental occurrence mesh and placement producer, optional override emission, and retained deferred links. The first concrete target is the basin and its single cuboid; this source inspection does not establish a complete paid family evaluator or mounted output.


## Child and Master Bed type reuse

Independent IfcOpenShell run 20261213T013616582Z-35583-bzstk9 confirms in both pinned captures that Child Bed #2182 and Master Bed #2194 share IfcFurnitureType #2174 through IfcRelDefinesByType #4162. The exact 5a2af… Child Bed override owner scans the selected component identity/key incrementally and emits length and width plus the set and relation in historical order. The scoped source review found no definite new signature or 64-turn failure, but does not establish compilation, mounted progress or complete deferred relationships. At 01:36:33 UTC Data had 3,544,952 KiB free and swap used was 29,496.81 MiB; no safe admitted exact-cut compile was established.


## Chair and frame startup review

Independent IfcOpenShell run 20261213T020549842Z-60847-ocq6gt confirms both captures have chair occurrences #2207, #2218, #2226 and #2237 sharing type #2199 through relationship #4163. The exact d8a88204e4636e11e51a6e799b3dba577e1fe876b212935dfdbc86b9b742385a staged source has first-two support; this is not proof of all-four or final type relation. Its family schedule explicitly rejects more than 16 parameters or comparison work above 63, a supported-scope limit for other families. Scoped static inspection found no definite new API or one-item/64-work startup deadlock, but no build or mounted fixture ran. Door FrameSolid still invokes the legacy path and needs bounded continuation.


## Exact leaf-axis and four-chair cut

Scoped source review of private inventory 27a041d3f0cec47bceb49d0a7eb3d240b4cf6279f1c647b6b7545272ad43f922 found no new definite leaf-axis or Chair-four signature or authority failure. The following leaf-profile path still invokes the legacy whole-work writer and cannot establish mounted 64-work completion; later leaf datum, solid, shape and publication remain unproven. No exact-current installed browser or registered Stdio runtime was established. At 02:12:54 UTC the direct coordinator-store marker remained g1-m15 retired for stale-base-write, and Data had 5,013,524 KiB available (run 20261213T021254854Z-66729-syp2ec). No build or browser launch.
