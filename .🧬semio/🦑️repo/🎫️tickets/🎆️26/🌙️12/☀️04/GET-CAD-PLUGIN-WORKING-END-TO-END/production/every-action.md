# Every action, once on one selected box

The acceptance list: every entry of the menus, the context menu and the Shape window's Actions panel, run by `actions-run.mjs` on its own document. Results of v13 (25 Dec), with the two script faults rerun.

| entry | result |
|---|---|
| File > View with… | ok: changes the page |
| File > Edit with… | ok: changes the page |
| File > Save In Play | ok: downloads, changes the page; says "Exported “cad.modelspace.step”." |
| File > Import CAD File | ok: asks for a file, changes the page |
| File > Export Document | ok: downloads, changes the page; says "Exported “cad-20261225T102245Z.semio-archive”." |
| File > Import Document… | ok: asks for a file, changes the page |
| File > Open Tasks | ok: changes the page |
| File > Open Hub and Spaces | ok: changes the page |
| Edit > Undo | ok: changes the page |
| Edit > Redo | ok: changes the page |
| Edit > Commit Checkpoint… | ok: changes the page |
| Edit > Create Alternative… | ok: changes the page |
| Edit > Switch Alternative… | ok: changes the page |
| Edit > Checkout Checkpoint… | ok: changes the page |
| View > Show or Hide the Menu Bar | ok: changes the page |
| View > Set Construction Plane… | ok: changes the page |
| View > Standard View… | ok: changes the page |
| View > Zoom to All | ok: changes the page |
| View > Zoom to Selection | ok: changes the page |
| View > Display Mode… | ok: changes the page |
| View > Pick Filter… | ok: changes the page |
| View > Object Snap… | ok: changes the page |
| View > Grid Step… | ok: changes the page |
| View > Section Plane… | ok: changes the page |
| View > Isolate | ok: changes the page |
| View > End Isolation | ok: changes the page |
| View > Fullscreen | ok (changes the page) |
| View > Set Layout… | ok: changes the page |
| View > Reset panels | ok: changes the page |
| View > Set Driver… | ok: changes the page |
| View > Set Appearance… | ok: changes the page |
| View > Set Theme… | ok: changes the page |
| View > Set Locale… | ok: changes the page |
| View > Set Terminology… | ok: changes the page |
| Create > Start Tool… | ok: changes the page |
| Actions > Add Object | ok: changes the page |
| Actions > Translate Selection | ok: changes the page |
| Actions > Rotate Selection | ok: changes the page |
| Actions > Scale Selection | ok: changes the page |
| Actions > Set Projection | ok: changes the page |
| Actions > Toggle Sun | ok: changes the page |
| Actions > Set Sun Azimuth | ok: changes the page |
| Actions > Set Sun Elevation | ok: changes the page |
| Actions > Set Sun Intensity | ok: changes the page |
| Actions > Export Selected | ok: downloads, changes the page; says "Exported “cad.selected.spatial.json”." |
| Actions > Export Model… | ok: changes the page |
| Actions > Clear Selection | ok: changes the page |
| Actions > Select All | ok: changes the page |
| Actions > Set Selection Mode… | ok: changes the page |
| Actions > Set Granularity… | ok: changes the page |
| Actions > Patch Object | ok: changes the page |
| Actions > Patch Selection | ok: changes the page |
| Actions > Delete Object | ok (changes the page) |
| Actions > Duplicate Object | ok: changes the page |
| Actions > Group | ok: changes the page; says "No selected object belongs to a group." |
| Actions > Ungroup | ok: changes the page; says "No selected object belongs to a group." |
| Actions > Add Node | ok: changes the page |
| Actions > Rename Node | ok: changes the page |
| Actions > Drag Annotation | ok: changes the page |
| Actions > Edit Annotation | ok: changes the page |
| Actions > Delete Annotation | ok: changes the page |
| Actions > Rename Construction Plane | ok: changes the page |
| Actions > Delete Construction Plane | ok: changes the page |
| Actions > Add Layer | ok: changes the page |
| Actions > Rename Layer | ok: changes the page |
| Actions > Set Layer Colour | ok: changes the page |
| Actions > Set Layer Material | ok: changes the page |
| Actions > Set Layer Hidden | ok: changes the page; says "The action" |
| Actions > Set Layer Locked | ok: changes the page; says "The action" |
| Actions > Move Layer | ok: changes the page |
| Actions > Delete Layer | ok: changes the page |
| Actions > Hide Selected | ok: changes the page |
| Actions > Hide Others | ok: changes the page |
| Actions > Show All | ok: changes the page |
| Actions > Lock Selected | ok: changes the page |
| Actions > Unlock Selected | ok: changes the page |
| Actions > Unlock All | ok: changes the page |
| Actions > Set Active Example… | ok: changes the page |
| Actions > Copy | ok: changes the page |
| Actions > Cut | ok: changes the page |
| Actions > Paste… | ok: changes the page |
| Window > Shape | ok: changes the page; says "Shape window focused" |
| Window > Building | ok: changes the page; says "Building window focused" |
| Window > Energy | ok: changes the page; says "Energy window focused" |
| Window > Structure Classic | ok: changes the page; says "Structure Classic window focused" |
| Window > Artifact | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > Catalogue | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > Inspection | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > History | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Help > Keyboard Shortcuts | ok: changes the page |
| context > Translate Selection | ok: changes the page |
| context > Rotate Selection | ok: changes the page |
| context > Scale Selection | ok: changes the page |
| context > Duplicate Object | ok: changes the page |
| context > Clipboard and groups > Copy | ok: changes the page |
| context > Clipboard and groups > Cut | ok: changes the page |
| context > Clipboard and groups > Paste | ok: changes the page; says "The clipboard holds something this app cannot paste. Copy from this app or a compatible on" |
| context > Clipboard and groups > Group | ok: changes the page; says "No selected object belongs to a group." |
| context > Clipboard and groups > Ungroup | ok: changes the page; says "No selected object belongs to a group." |
| context > Visibility and lock > Hide Selected | ok: changes the page |
| context > Visibility and lock > Hide Others | ok: changes the page |
| context > Visibility and lock > Show All | ok: changes the page |
| context > Visibility and lock > Isolate | ok: changes the page |
| context > Visibility and lock > End Isolation | ok: changes the page |
| context > Visibility and lock > Lock Selected | ok: changes the page |
| context > Visibility and lock > Unlock Selected | ok: changes the page |
| context > Visibility and lock > Unlock All | ok: changes the page |
| context > View > Zoom to Selection | ok: changes the page |
| context > View > Zoom to All | ok: changes the page |
| context > View > Top view | ok: changes the page |
| context > View > Bottom view | ok: changes the page |
| context > View > Actions > Front view | ok: changes the page |
| context > View > Actions > Back view | ok: changes the page |
| context > View > Actions > Left view | ok: changes the page |
| context > View > Actions > Right view | ok: changes the page |
| context > View > Actions > Isometric view | ok: changes the page |
| context > View > Actions > Shaded | ok: changes the page |
| context > View > Actions > Shaded with edges | ok: changes the page |
| context > View > Actions > Wireframe | ok: changes the page |
| context > View > Actions > X-ray | ok: changes the page |
| context > View > Actions > No section | ok: changes the page |
| context > View > Actions > Section along X | ok: changes the page |
| context > View > Actions > Section along Y | ok: changes the page |
| context > View > Actions > Section along Z | ok: changes the page |
| context > View > Actions > Section on or off | ok: changes the page |
| context > View > Actions > Flip section side | ok: changes the page |
| context > View > Actions > Move section forward | ok: changes the page |
| context > View > Actions > Move section back | ok: changes the page |
| context > View > Actions > Pick everything | ok: changes the page |
| context > View > Actions > Pick objects only | ok: changes the page |
| context > View > Actions > Pick faces only | ok: changes the page |
| context > View > Actions > Pick edges only | ok: changes the page |
| context > View > Actions > Pick vertices only | ok: changes the page |
| context > View > Actions > Next pick filter | ok: changes the page |
| context > Delete Annotation | ok: changes the page |
| context > Delete Object | ok: changes the page |
| panel > Arc | ok: changes the page; says "m Next mode - c Center, start, end - p Start, end, through - t Start, tangen" |
| panel > Circle | ok: changes the page; says "m Next mode - c Center and radius - d Two-point diameter - p Three points -" |
| panel > Construct Curve | ok: changes the page; says "l Line - p Polyline - a Arc - c Circle - i Interpolate - w Pick existing cur" |
| panel > Control Point Curve | ok: changes the page; says "[ Lower degree - ] Raise degree - c Closed on/off - u ⌫ Back one step - x Es" |
| panel > Ellipse | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Helix | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Interpolated Curve | ok: changes the page; says "c Closed on/off - u ⌫ Back one step - x Esc Cancel / Step: Click the first p" |
| panel > Line | ok: changes the page; says "b From the middle on/off - u ⌫ Back one step - c Chain on/off - x Esc Cancel" |
| panel > Regular Polygon | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Polyline | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the first point." |
| panel > Rectangle | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Rectangle by 3 Points | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Rectangle from Centre | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Slot | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first centre" |
| panel > Construct Surface | ok: changes the page; says "g Rectangle - p Pick face - e Line + extrude - l Loft curves - w Sweep 1 - t" |
| panel > Extrude Curve | ok: changes the page; says "Picked: 0The selected object does not fit this stepCurves: 0s Select - u ⌫ C" |
| panel > Loft | ok: changes the page; says "Picked: 0The selected object does not fit this stepSection curves: 0! Still" |
| panel > Network Surface | ok: changes the page; says "Picked: 0The selected object does not fit this step! Network curves: 0Connec" |
| panel > Planar Surface | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Plane | ok: changes the page; says "e From center on/off - u ⌫ Back one step - x Esc Cancel / Step: Click or dra" |
| panel > Sweep (1 Rail) | ok: changes the page; says "Picked: 0The selected object does not fit this stepPicks still needed: 2s Ta" |
| panel > Sweep (2 Rails) | ok: changes the page; says "Picked: 0The selected object does not fit this stepPicks still needed: 3s Ta" |
| panel > Box | ok: changes the page; says "m Next mode - p Corner to corner - d Diagonal - t Three points - v Height fi" |
| panel > Cone | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Cylinder | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the center of th" |
| panel > Pipe | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Prism | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Pyramid | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Revolve | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Sphere | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the center of th" |
| panel > Torus | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Tube | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Offset Curve | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Trim Surface | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Boolean Difference | ok: changes the page; says "Picked: 0✓ Keep (base): 1! Subtract (cutters): 0s Select - f ⏎ Next: second" |
| panel > Boolean Intersection | ok: changes the page; says "Picked: 0✓ First set: 1! Second set: 0s Select - f ⏎ Next: second group - Ri" |
| panel > Boolean Union | ok: changes the page; says "Picked: 0! Objects to unite: 1s Select - u ⌫ Clear selection - x Esc Cancel" |
| panel > Draft | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Offset Solid | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Shell | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Chamfer | ok: changes the page; says "Picked: 0Pick edges of the solidCurves selected: 0s Pick edges - u ⌫ Clear s" |
| panel > Explode | ok: changes the page; says "Picked: 0✓ Objects to explode: 1s Select - f ⏎ Explode - RightClick Explode" |
| panel > Extrude Wire | ok: changes the page; says "Picked: 0The selected object does not fit this stepu ⌫ Clear selection - x E" |
| panel > Fillet | ok: changes the page; says "Picked: 0Pick edges of the solidCurves selected: 0s Pick edges - u ⌫ Clear s" |
| panel > Join | ok: changes the page; says "Picked: 0The selected object does not fit this step! Parts to join: 0s Selec" |
| panel > Offset Surface | ok: changes the page; says "Picked: 0The selected object does not fit this stepu ⌫ Clear selection - x E" |
| panel > Split | ok: changes the page; says "Picked: 0✓ Objects to split: 1! Cutting objects: 0s Select - f ⏎ Next: secon" |
| panel > Trim | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Duplicate | ok: changes the page |
| panel > Delete | ok: changes the page |
| panel > Group | CRASH: guest panic "child emission preparation dropped" (fixed in v14 by patch 22) |
| panel > Ungroup | ok: changes the page; says "No selected object belongs to a group." |
| panel > Copy | ok:  |
| panel > Cut | ok: changes the page |
| panel > Paste | ok: changes the page; says "The clipboard holds something this app cannot paste. Copy from this app or a" |
| panel > Hide Selected | ok: changes the page |
| panel > Hide Others | ok: changes the page |
| panel > Show All | ok:  |
| panel > Lock Selected | ok: changes the page |
| panel > Unlock Selected | ok:  |
| panel > Unlock All | ok:  |
| panel > Grid Array | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Linear Array | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Polar Array | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Mirror | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Move | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Rotate | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Scale in 1D | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Scale in 3D | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Aligned Dimension | ok: changes the page; says "x Esc Cancel / Step: Click the first point" |
| panel > Angle | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Angle Dimension | ok: changes the page; says "x Esc Cancel / Step: Click the corner of the angle" |
| panel > Area | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Distance | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Linear Dimension | ok: changes the page; says "x Esc Cancel / Step: Click the first point" |
| panel > Note | ok: changes the page; says "x Esc Cancel / Step: Click where the note goes" |
| panel > Radius Dimension | ok: changes the page; says "x Esc Cancel / Step: Click the centre" |
| panel > Volume | ok: changes the page; says "Picked: 0Volume: 1.68 m³Picks: 1f ⏎ Accept - u ⌫ Start over - x Esc Cancel" |
| panel > Zoom to All | ok: changes the page |
| panel > Zoom to Selection | ok: changes the page |
| panel > Isolate | ok: changes the page |
| panel > End Isolation | ok:  |
| panel > Top View | ok: changes the page |
| panel > Bottom View | ok: changes the page |
| panel > Front View | ok: changes the page |
| panel > Back View | ok: changes the page |
| panel > Left View | ok: changes the page |
| panel > Right View | ok: changes the page |
| panel > Isometric View | ok: changes the page |
| panel > Shaded | ok: changes the page |
| panel > Shaded with Edges | ok:  |
| panel > Wireframe | ok: changes the page |
| panel > X-ray | ok: changes the page |
| panel > Sun | ok: changes the page |
| panel > Import CAD File | ok: asks for a file |
| panel > Export Selected | ok: downloads, changes the page; says "Exported “cad.selected.spatial.json”." |
| panel > Export STEP (exact solids) | ok: downloads, changes the page; says "Exported “cad-spatial-shape.step”." |
| panel > Export IFC (triangles, tolerance 0.1) | ok: downloads, changes the page; says "IFC (triangles, tolerance 0.1): solids are written as building element proxi" |
| panel > Export glTF (triangles, tolerance 0.1) | ok: downloads, changes the page; says "glTF (triangles, tolerance 0.1): exact surfaces were written as triangles wi" |
| panel > Export GLB (triangles, tolerance 0.1) | ok: downloads, changes the page; says "GLB (triangles, tolerance 0.1): exact surfaces were written as triangles wit" |
| panel > Export OBJ (triangles, tolerance 0.1) | ok: downloads, changes the page; says "OBJ (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export STL (triangles, tolerance 0.1) | ok: downloads, changes the page; says "STL (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export PLY (triangles, tolerance 0.1) | ok: downloads, changes the page; says "PLY (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export DWG (triangles, tolerance 0.1) | ok: downloads, changes the page; says "DWG (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export DXF (triangles, tolerance 0.1) | ok: downloads, changes the page; says "DXF (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export JSON (model space) | ok: downloads, changes the page; says "Exported “cad-spatial-shape.spatial.json”." |
| panel > Export PNG (picture only) | ok: downloads, changes the page; says "PNG (picture only): the file is a picture of the model and holds no geometry" |
| panel > Export SVG (line drawing of this view) | ok: downloads, changes the page; says "Rendering images — progress and cancel in Task Manager. / Exported “cad-spat" |
| panel > Create Anchor | ok: changes the page; says "f ⏎ Place anchor - u ⌫ Pick another host - x Esc Cancel / Step: Click the an" |
| panel > Plane from Face | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Plane from Three Points | ok: changes the page; says "x Esc Cancel / Step: Click the origin of the plane" |
