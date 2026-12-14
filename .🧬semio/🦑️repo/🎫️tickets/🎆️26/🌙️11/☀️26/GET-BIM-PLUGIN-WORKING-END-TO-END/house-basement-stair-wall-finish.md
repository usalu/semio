# Cellar stair room wall finish

In both retained IFC4 exports space sp-b1 / IfcSpace #2335 has an extruded rectangle whose closed outline is (0.185,0.185), (3.475,0.185), (3.475,7.815), (0.185,7.815), with height 2.3. Perimeter 21.84 gives gross wall area 50.232. Its quantity row #4979 records NetWallArea 47.232; the deduction is 3.0. IFC placement matrices were read independently with IfcOpenShell, run 20261213T093919234Z-84663-alk7y8. Coordinates below are building-local, before the common building placement.

| Authored opening / host | Boundary face midpoint | Width × vertically clipped height | Count | Deduction |
|---|---|---:|---:|---:|
| o-b-light-s1 / w-b-south | (1.8, 0.185) | 0.8 × 0.5 | 1 | 0.4 |
| o-b-light-n2 / w-b-north | (1.8, 7.815) | 0.8 × 0.5 | 1 | 0.4 |
| o-b-light-w / w-b-west | (0.185, 5) | 0.8 × 0.5 | 1 | 0.4 |
| o-b-door / w-b-spine | (3.475, 2) | 0.9 × 2 | 1 | 1.8 |

The other south and north windows are at x=7 and their face midpoints are outside this room. The first three host walls are 0.37 thick, the spine is 0.25 thick, so the opposite faces are well outside the 1e-4 m boundary distance tolerance. All three windows occupy local vertical interval [1.75,2.25], and the door [0,2]; the room interval is [0,2.3], so vertical clipping reduces none. Authored wall and opening records and window/door types were inspected in runs 20261213T093901147Z-84599-dbi45y and 20261213T093910557Z-84627-rjoa4q.

Warm finishes/🦀️.rs faces_on checks both face midpoints against every clamped outline or hole segment within FACE_TOLERANCE 1e-4, then opening_area sums count × full frame width × clipped vertical height for each valid same-storey wall-hosted opening. It does not horizontally clip a frame to an edge or union overlapping rectangles. The four selected openings here lie on distinct edges and are vertically inside, so a geometrical rectangle union gives the same 3.0; this is not a general equivalence. The space quantity writer uses the resulting Wall finish area, not the wall-opening union used by wall QTO.

## Staged paid receipt audit

Read-only inspection of house-paid-basement-room-opening-finish-area-delta found the frame transform follows warm flip-facing, side offsets, elevation and sill. The rectangular census tests two faces against four clamped edges at tolerance 1e-4, clips vertically, and accumulates faces × width × height in authored opening order. The fixture retains the six basement frame receipts to the room calculation and retires them afterward. The frame view does not charge a retained item before the census copies its frame, allowing one retained item per turn. No definite compilation error or 64-work stall was established; transitive proof and 24-unit frame capture costs remain unexecuted.

The census requests a proof for every same-storey wall-hosted opening. Invalid or unsupported frames without a receipt have no terminal skip in this bounded stage and can remain pending indefinitely; all six relevant House basement openings have captured valid proofs. This is a general scope limitation, not evidence that the tested House case stalls.

## Curved sibling extension

The same-storey census, requested host/opening receipt, frame clipping, 1e-4 face distance and additive area phases can be shared between the rectangular and curved room; no second census state machine is needed. Generalize the current fixed four-point ring input to a source-bound count/point reader. Retain the verified count and in the edge phase read point(edge) and point((edge+1)%count), one edge per turn for each face. Canonical curved point access is O(1), charges two work units per read, and a count read charges two; two point reads plus count and the existing 16-unit distance calculation cost about 22 units before cover checks, within 64 on the inspected calls. The two point reads return values without retained-item charges; a single retained state update advances the edge. For the zero-hole House room, finish after 2×907 edge comparisons per applicable frame. A generalized API must explicitly reject holes until it can enumerate all inner rings, because warm finish logic scans both the outline and holes.

The current fixture retires basement_finish_frames immediately after sp-b1; to consume the same six scoped receipts for sp-b2 it must keep them alive through the curved-room census and retire afterward. For sp-b2 the expected deduction 2.6 consists of south o-b-light-s2 0.4, north o-b-light-n1 0.4 and the opposite face of o-b-door 1.8. No House basement opening is hosted by w-b-bay: the existing straight-frame receipt covers all six same-storey openings. OriginalFinishOpeningFrame currently rejects a curved host, so non-House curved-host openings require an independently authenticated curved-frame path. The current census also has no terminal invalid-frame skip. No new paid path or runtime result was produced by this review.
