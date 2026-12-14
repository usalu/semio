# Historical House Ramp Sequence

Both captures in [ground-bay-history.vectors.json](ground-bay-history.vectors.json) agree. This is historical evidence, not execution of private cut d75297d512efa02b7cba60b5cca06c628b22b47959c4525bb903e7a13548ddc7.

Authored rp-entry is on st-ground, with path (8.9, −5.2) → (2.9, −5.2) → (2.9, −0.2), width 1.2 m, thickness 0.2 m, base offset −0.5 m, unconnected rise 0.5 m, start/end/turn landing lengths 1.5 m, maximum slope 1/12 and both integrated railing flags false. The preceding separately authored hosted railings are distinct.

#2125 is a placement relative to #488 with axis #2; #2126 is the unshaped rp-entry IFCRAMP TWO_STRAIGHT_RUN_RAMP. Two 8-point, 12-triangle bodies follow: #2127–2132 flight0, #2133–2138 flight1. #2139–2144 is landing0, also 8 points and 12 triangles. Each child sequence is point list, face set, Body/Tessellation representation, definition, ground placement and typed product. Landing1 and landing2 end at #2150 and #2156. All three inspected bodies share the same 12 triangle index tuples.

Flight0 top corners are (7.4,−4.6,−0.5), (3.65,−4.6,−0.211538462), (3.65,−5.8,−0.211538462), (7.4,−5.8,−0.5); flight1 top corners are (3.5,−4.45,−0.211538462), (3.5,−1.7,0), (2.3,−1.7,0), (2.3,−4.45,−0.211538462). Bottom corners are 0.2 m below respective top corners. Landing0 spans x 7.4–8.9, y −5.8–−4.6 and z −0.7–−0.5.

Independent IfcOpenShell inverse inspection run 20261213T000915791Z-60527-lx2a8r confirms #4130 aggregates #2126 → [#2132,#2138,#2144,#2150,#2156] in both files. Root also has containment #4133, material #4169, and property relations #4896/#5390. Child quantity relations are #4873/#4877/#4881/#4885/#4889.

Warm `🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs::ramp` lines 27–78 requires the inferred solid and RampRun, uses `strip_of`, `stations_of`, `body_mesh`, emits all flights before all landings, and queues aggregation, material, quantities and authoring. These are synchronous source seams, not evidence of an original paid producer. The minimal next route needs a graph-bound paid run/station and bounded body mesh, then reuse the existing paid point-list/face-set, shape and placement primitives and add typed ramp/flight/landing receipts, preserving deferred graph links and retirement.


## Hosted ramp railings

Warm `element_solids::rail_hosts::host_paths` lines 168–175 resolves the authored ramp and its inferred run, calls `stations_of(strip_of(ramp), run)`, offsets the selected edge by `edge_path`, and adds railing base offset to each height. `stations_of` collects segment ends and flight/landing boundaries, sorts/deduplicates marks and calls `run.z_at(s)`; `edge_path` interpolates corresponding edges at the clamped inset fraction. `railing_meshes` uses each point height for posts and swept rail. The existing private first rectangular source explicitly refuses hosted railings and assumes a single base and top; a shared funded route must retain the breakpoints and sampled elevations. A `HostEdgeRun` type was not found in the inspected prior cut, so its availability or sufficiency is not established.

Historical #2113 and #2119 each have 106 points and 172 faces: 80 first points form ten post prisms and the remaining 26 encode the rail. At the first post local Z is −0.5 to 0.36; later base heights include −0.403846154, −0.307692308, −0.211538462, −0.105769231 and 0, and rail depth is 0.04. Each prism starts with triangles (1,2,3), (4,5,6), (1,7,2), (4,6,8), preserving the full historical face and first-seen weld order when generalized.


## Component writer source audit

Private inventory 4c156470c87ff703445ba6f1ed6031a2b66262a1e7292ebd9e92fe0d1283309d uses typed predecessor receipts to enforce the root, two flights and three landings in order. The fixture checks historical IDs and closes each source weld before retiring the shared run, station and receipt owners. Landing1 has 12 points and 20 triangles; the other four parts have 8 points and 12 triangles. No concrete signature mismatch or mounted 64-work starvation was found in the scoped source review. No compile, fixture execution or mounted progress was performed.
