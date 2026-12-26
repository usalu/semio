# Every action, once on one selected box

The acceptance list: every entry of the menus, the context menu and the Shape window's Actions panel, run by `actions-run.mjs` on its own document. The third column is the weak v13 run (does or says anything). The second is what `EXPECT=1 SELECT=0|1|2` of `actions-run.mjs` checks, from `expected-effects.mjs`.

| entry | expected effect | v13: did it do or say anything |
|---|---|---|
| File > View with… | the screen changes | ok: changes the page |
| File > Edit with… | the screen changes | ok: changes the page |
| File > Save In Play | a download or a choice of format | ok: downloads, changes the page; says "Exported “cad.modelspace.step”." |
| File > Import CAD File | asks for a file | ok: asks for a file, changes the page |
| File > Export Document | a file is downloaded | ok: downloads, changes the page; says "Exported “cad-20261225T102245Z.semio-archive”." |
| File > Import Document… | asks for a file | ok: asks for a file, changes the page |
| File > Open Tasks | its form or panel opens | ok: changes the page |
| File > Open Hub and Spaces | its form or panel opens | ok: changes the page |
| Edit > Undo | the last box goes | ok: changes the page |
| Edit > Redo | nothing to do here: a notice, document unchanged | ok: changes the page |
| Edit > Commit Checkpoint… | its form or panel opens | ok: changes the page |
| Edit > Create Alternative… | its form or panel opens | ok: changes the page |
| Edit > Switch Alternative… | its form or panel opens | ok: changes the page |
| Edit > Checkout Checkpoint… | its form or panel opens | ok: changes the page |
| View > Show or Hide the Menu Bar | the screen changes | ok: changes the page |
| View > Set Construction Plane… | its form or panel opens | ok: changes the page |
| View > Standard View… | the camera moves (or its choice opens) | ok: changes the page |
| View > Zoom to All | the camera moves (or its choice opens) | ok: changes the page |
| View > Zoom to Selection | the camera moves to the selection; with none, a notice | ok: changes the page |
| View > Display Mode… | its form or panel opens | ok: changes the page |
| View > Pick Filter… | its form or panel opens | ok: changes the page |
| View > Object Snap… | its form or panel opens | ok: changes the page |
| View > Grid Step… | its form or panel opens | ok: changes the page |
| View > Section Plane… | its form or panel opens | ok: changes the page |
| View > Isolate | only the n selected are drawn; with none, a notice | ok: changes the page |
| View > End Isolation | nothing to do here: a notice, document unchanged | ok: changes the page |
| View > Fullscreen | the screen changes | ok (changes the page) |
| View > Set Layout… | its form or panel opens | ok: changes the page |
| View > Reset panels | the screen changes | ok: changes the page |
| View > Set Driver… | its form or panel opens | ok: changes the page |
| View > Set Appearance… | its form or panel opens | ok: changes the page |
| View > Set Theme… | its form or panel opens | ok: changes the page |
| View > Set Locale… | its form or panel opens | ok: changes the page |
| View > Set Terminology… | its form or panel opens | ok: changes the page |
| Create > Start Tool… | a step, a result or a notice | ok: changes the page |
| Actions > Add Object | one more object, or a notice | ok: changes the page |
| Actions > Translate Selection | a tool step, or a notice | ok: changes the page |
| Actions > Rotate Selection | a tool step, or a notice | ok: changes the page |
| Actions > Scale Selection | a tool step, or a notice | ok: changes the page |
| Actions > Set Projection | the camera moves (or its choice opens) | ok: changes the page |
| Actions > Toggle Sun | the sun is switched | ok: changes the page |
| Actions > Set Sun Azimuth | asks for the value | ok: changes the page |
| Actions > Set Sun Elevation | asks for the value | ok: changes the page |
| Actions > Set Sun Intensity | asks for the value | ok: changes the page |
| Actions > Export Selected | a download of the selection; with none, a notice | ok: downloads, changes the page; says "Exported “cad.selected.spatial.json”." |
| Actions > Export Model… | a download or a choice of format | ok: changes the page |
| Actions > Clear Selection | nothing selected | ok: changes the page |
| Actions > Select All | all objects selected | ok: changes the page |
| Actions > Set Selection Mode… | its form or panel opens | ok: changes the page |
| Actions > Set Granularity… | its form or panel opens | ok: changes the page |
| Actions > Patch Object | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Patch Selection | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Delete Object | the n selected objects go; with none, a notice | ok (changes the page) |
| Actions > Duplicate Object | n more objects; with none, a notice | ok: changes the page |
| Actions > Group | two selected: grouped without a change of shape; fewer: a notice | ok: changes the page; says "No selected object belongs to a group." |
| Actions > Ungroup | nothing to do here: a notice, document unchanged | ok: changes the page; says "No selected object belongs to a group." |
| Actions > Add Node | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Rename Node | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Drag Annotation | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Edit Annotation | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Delete Annotation | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Rename Construction Plane | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Delete Construction Plane | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Add Layer | a layer is added | ok: changes the page |
| Actions > Rename Layer | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Set Layer Colour | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Set Layer Material | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Set Layer Hidden | asks what is missing or says why not; no change by itself | ok: changes the page; says "The action" |
| Actions > Set Layer Locked | asks what is missing or says why not; no change by itself | ok: changes the page; says "The action" |
| Actions > Move Layer | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Delete Layer | asks what is missing or says why not; no change by itself | ok: changes the page |
| Actions > Hide Selected | the n selected objects are not drawn; with none, a notice | ok: changes the page |
| Actions > Hide Others | only the n selected are drawn; with none, a notice | ok: changes the page |
| Actions > Show All | nothing to do here: a notice, document unchanged | ok: changes the page |
| Actions > Lock Selected | n more objects locked; with none, a notice | ok: changes the page |
| Actions > Unlock Selected | nothing to do here: a notice, document unchanged | ok: changes the page |
| Actions > Unlock All | nothing to do here: a notice, document unchanged | ok: changes the page |
| Actions > Set Active Example… | its form or panel opens | ok: changes the page |
| Actions > Copy | document unchanged; with none selected, a notice | ok: changes the page |
| Actions > Cut | the n selected objects go; with none, a notice | ok: changes the page |
| Actions > Paste… | empty clipboard: a notice, document unchanged | ok: changes the page |
| Window > Shape | that window is focused | ok: changes the page; says "Shape window focused" |
| Window > Building | that window is focused | ok: changes the page; says "Building window focused" |
| Window > Energy | that window is focused | ok: changes the page; says "Energy window focused" |
| Window > Structure Classic | that window is focused | ok: changes the page; says "Structure Classic window focused" |
| Window > Artifact | that panel opens | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > Catalogue | that panel opens | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > Inspection | that panel opens | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Window > History | that panel opens | FAULT: "This app does not declare that action." (page fault, fixed in ~/.sbc/w for v15+) |
| Help > Keyboard Shortcuts | its form or panel opens | ok: changes the page |
| context > Translate Selection | a tool step, or a notice | ok: changes the page |
| context > Rotate Selection | a tool step, or a notice | ok: changes the page |
| context > Scale Selection | a tool step, or a notice | ok: changes the page |
| context > Duplicate Object | n more objects; with none, a notice | ok: changes the page |
| context > Clipboard and groups > Copy | document unchanged; with none selected, a notice | ok: changes the page |
| context > Clipboard and groups > Cut | the n selected objects go; with none, a notice | ok: changes the page |
| context > Clipboard and groups > Paste | empty clipboard: a notice, document unchanged | ok: changes the page; says "The clipboard holds something this app cannot paste. Copy from this app or a compatible on" |
| context > Clipboard and groups > Group | two selected: grouped without a change of shape; fewer: a notice | ok: changes the page; says "No selected object belongs to a group." |
| context > Clipboard and groups > Ungroup | nothing to do here: a notice, document unchanged | ok: changes the page; says "No selected object belongs to a group." |
| context > Visibility and lock > Hide Selected | the n selected objects are not drawn; with none, a notice | ok: changes the page |
| context > Visibility and lock > Hide Others | only the n selected are drawn; with none, a notice | ok: changes the page |
| context > Visibility and lock > Show All | nothing to do here: a notice, document unchanged | ok: changes the page |
| context > Visibility and lock > Isolate | only the n selected are drawn; with none, a notice | ok: changes the page |
| context > Visibility and lock > End Isolation | nothing to do here: a notice, document unchanged | ok: changes the page |
| context > Visibility and lock > Lock Selected | n more objects locked; with none, a notice | ok: changes the page |
| context > Visibility and lock > Unlock Selected | nothing to do here: a notice, document unchanged | ok: changes the page |
| context > Visibility and lock > Unlock All | nothing to do here: a notice, document unchanged | ok: changes the page |
| context > View > Zoom to Selection | the camera moves to the selection; with none, a notice | ok: changes the page |
| context > View > Zoom to All | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Top view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Bottom view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Front view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Back view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Left view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Right view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Isometric view | the camera moves (or its choice opens) | ok: changes the page |
| context > View > Actions > Shaded | shaded; already so, a notice | ok: changes the page |
| context > View > Actions > Shaded with edges | shaded; already so, a notice | ok: changes the page |
| context > View > Actions > Wireframe | the shading changes | ok: changes the page |
| context > View > Actions > X-ray | the shading changes | ok: changes the page |
| context > View > Actions > No section | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Section along X | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Section along Y | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Section along Z | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Section on or off | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Flip section side | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Move section forward | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Move section back | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Pick everything | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Pick objects only | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Pick faces only | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Pick edges only | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Pick vertices only | the view setting changes, or a notice | ok: changes the page |
| context > View > Actions > Next pick filter | the view setting changes, or a notice | ok: changes the page |
| context > Delete Annotation | asks what is missing or says why not; no change by itself | ok: changes the page |
| context > Delete Object | the n selected objects go; with none, a notice | ok: changes the page |
| panel > Arc | that tool starts: a step, or a notice | ok: changes the page; says "m Next mode - c Center, start, end - p Start, end, through - t Start, tangen" |
| panel > Circle | that tool starts: a step, or a notice | ok: changes the page; says "m Next mode - c Center and radius - d Two-point diameter - p Three points -" |
| panel > Construct Curve | that tool starts: a step, or a notice | ok: changes the page; says "l Line - p Polyline - a Arc - c Circle - i Interpolate - w Pick existing cur" |
| panel > Control Point Curve | that tool starts: a step, or a notice | ok: changes the page; says "[ Lower degree - ] Raise degree - c Closed on/off - u ⌫ Back one step - x Es" |
| panel > Ellipse | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Helix | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Interpolated Curve | that tool starts: a step, or a notice | ok: changes the page; says "c Closed on/off - u ⌫ Back one step - x Esc Cancel / Step: Click the first p" |
| panel > Line | that tool starts: a step, or a notice | ok: changes the page; says "b From the middle on/off - u ⌫ Back one step - c Chain on/off - x Esc Cancel" |
| panel > Regular Polygon | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Polyline | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the first point." |
| panel > Rectangle | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Rectangle by 3 Points | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Rectangle from Centre | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Slot | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first centre" |
| panel > Construct Surface | that tool starts: a step, or a notice | ok: changes the page; says "g Rectangle - p Pick face - e Line + extrude - l Loft curves - w Sweep 1 - t" |
| panel > Extrude Curve | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepCurves: 0s Select - u ⌫ C" |
| panel > Loft | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSection curves: 0! Still" |
| panel > Network Surface | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this step! Network curves: 0Connec" |
| panel > Planar Surface | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Plane | that tool starts: a step, or a notice | ok: changes the page; says "e From center on/off - u ⌫ Back one step - x Esc Cancel / Step: Click or dra" |
| panel > Sweep (1 Rail) | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepPicks still needed: 2s Ta" |
| panel > Sweep (2 Rails) | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepPicks still needed: 3s Ta" |
| panel > Box | that tool starts: a step, or a notice | ok: changes the page; says "m Next mode - p Corner to corner - d Diagonal - t Three points - v Height fi" |
| panel > Cone | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Cylinder | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the center of th" |
| panel > Pipe | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Prism | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Pyramid | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Revolve | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Sphere | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Click or drag from the center of th" |
| panel > Torus | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre" |
| panel > Tube | that tool starts: a step, or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the centre of the base" |
| panel > Offset Curve | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Trim Surface | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Boolean Difference | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0✓ Keep (base): 1! Subtract (cutters): 0s Select - f ⏎ Next: second" |
| panel > Boolean Intersection | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0✓ First set: 1! Second set: 0s Select - f ⏎ Next: second group - Ri" |
| panel > Boolean Union | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0! Objects to unite: 1s Select - u ⌫ Clear selection - x Esc Cancel" |
| panel > Draft | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Offset Solid | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Shell | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Chamfer | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0Pick edges of the solidCurves selected: 0s Pick edges - u ⌫ Clear s" |
| panel > Explode | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0✓ Objects to explode: 1s Select - f ⏎ Explode - RightClick Explode" |
| panel > Extrude Wire | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepu ⌫ Clear selection - x E" |
| panel > Fillet | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0Pick edges of the solidCurves selected: 0s Pick edges - u ⌫ Clear s" |
| panel > Join | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this step! Parts to join: 0s Selec" |
| panel > Offset Surface | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepu ⌫ Clear selection - x E" |
| panel > Split | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0✓ Objects to split: 1! Cutting objects: 0s Select - f ⏎ Next: secon" |
| panel > Trim | that tool starts: a step, or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepSelected: 0u ⌫ Back one s" |
| panel > Duplicate | n more objects; with none, a notice | ok: changes the page |
| panel > Delete | the n selected objects go; with none, a notice | ok: changes the page |
| panel > Group | two selected: grouped without a change of shape; fewer: a notice | CRASH: guest panic "child emission preparation dropped" (fixed in v14 by patch 22) |
| panel > Ungroup | nothing to do here: a notice, document unchanged | ok: changes the page; says "No selected object belongs to a group." |
| panel > Copy | document unchanged; with none selected, a notice | ok:  |
| panel > Cut | the n selected objects go; with none, a notice | ok: changes the page |
| panel > Paste | empty clipboard: a notice, document unchanged | ok: changes the page; says "The clipboard holds something this app cannot paste. Copy from this app or a" |
| panel > Hide Selected | the n selected objects are not drawn; with none, a notice | ok: changes the page |
| panel > Hide Others | only the n selected are drawn; with none, a notice | ok: changes the page |
| panel > Show All | nothing to do here: a notice, document unchanged | ok:  |
| panel > Lock Selected | n more objects locked; with none, a notice | ok: changes the page |
| panel > Unlock Selected | nothing to do here: a notice, document unchanged | ok:  |
| panel > Unlock All | nothing to do here: a notice, document unchanged | ok:  |
| panel > Grid Array | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Linear Array | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Polar Array | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected: 1f ⏎ Continue - RightClick Continue - u ⌫ Back one step -" |
| panel > Mirror | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Move | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Rotate | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Scale in 1D | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Scale in 3D | a tool step, or a notice | ok: changes the page; says "Picked: 0Selected objects: 1s Select - f ⏎ Finish selection - RightClick Fin" |
| panel > Aligned Dimension | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click the first point" |
| panel > Angle | a step, a result or a notice | ok: changes the page; says "u ⌫ Back one step - x Esc Cancel / Step: Pick the first corner" |
| panel > Angle Dimension | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click the corner of the angle" |
| panel > Area | a step, a result or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Distance | a step, a result or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Linear Dimension | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click the first point" |
| panel > Note | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click where the note goes" |
| panel > Radius Dimension | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click the centre" |
| panel > Volume | a step, a result or a notice | ok: changes the page; says "Picked: 0Volume: 1.68 m³Picks: 1f ⏎ Accept - u ⌫ Start over - x Esc Cancel" |
| panel > Zoom to All | the camera moves (or its choice opens) | ok: changes the page |
| panel > Zoom to Selection | the camera moves to the selection; with none, a notice | ok: changes the page |
| panel > Isolate | only the n selected are drawn; with none, a notice | ok: changes the page |
| panel > End Isolation | nothing to do here: a notice, document unchanged | ok:  |
| panel > Top View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Bottom View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Front View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Back View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Left View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Right View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Isometric View | the camera moves (or its choice opens) | ok: changes the page |
| panel > Shaded | shaded; already so, a notice | ok: changes the page |
| panel > Shaded with Edges | shaded; already so, a notice | ok:  |
| panel > Wireframe | the shading changes | ok: changes the page |
| panel > X-ray | the shading changes | ok: changes the page |
| panel > Sun | the sun is switched | ok: changes the page |
| panel > Import CAD File | asks for a file | ok: asks for a file |
| panel > Export Selected | a download of the selection; with none, a notice | ok: downloads, changes the page; says "Exported “cad.selected.spatial.json”." |
| panel > Export STEP (exact solids) | a file is downloaded | ok: downloads, changes the page; says "Exported “cad-spatial-shape.step”." |
| panel > Export IFC (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "IFC (triangles, tolerance 0.1): solids are written as building element proxi" |
| panel > Export glTF (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "glTF (triangles, tolerance 0.1): exact surfaces were written as triangles wi" |
| panel > Export GLB (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "GLB (triangles, tolerance 0.1): exact surfaces were written as triangles wit" |
| panel > Export OBJ (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "OBJ (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export STL (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "STL (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export PLY (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "PLY (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export DWG (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "DWG (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export DXF (triangles, tolerance 0.1) | a file is downloaded | ok: downloads, changes the page; says "DXF (triangles, tolerance 0.1): the file states no unit; its numbers are met" |
| panel > Export JSON (model space) | a file is downloaded | ok: downloads, changes the page; says "Exported “cad-spatial-shape.spatial.json”." |
| panel > Export PNG (picture only) | a file is downloaded | ok: downloads, changes the page; says "PNG (picture only): the file is a picture of the model and holds no geometry" |
| panel > Export SVG (line drawing of this view) | a file is downloaded | ok: downloads, changes the page; says "Rendering images — progress and cancel in Task Manager. / Exported “cad-spat" |
| panel > Create Anchor | a step, a result or a notice | ok: changes the page; says "f ⏎ Place anchor - u ⌫ Pick another host - x Esc Cancel / Step: Click the an" |
| panel > Plane from Face | a step, a result or a notice | ok: changes the page; says "Picked: 0The selected object does not fit this stepx Esc Cancel / Step: Sele" |
| panel > Plane from Three Points | a step, a result or a notice | ok: changes the page; says "x Esc Cancel / Step: Click the origin of the plane" |
