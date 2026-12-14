# Curved Window Opening History

Both SHA-pinned IFC captures agree. Bay 1: #1078 anchor (10.495321132,1.556504144,.6), #1079 tangent (.50319779,.86417127,0), #1080 axis and #1081 local placement. Bay 2: #1105 anchor (10.749999534,2.501321466,.6), #1106 tangent (-.000704782,.999999752,0), #1107 axis and #1108 local placement. Bay 3: #1126 anchor (10.493989605,3.445778864,.6), #1127 tangent (-.504415394,.863461122,0), #1128 axis and #1129 local placement. Each local placement is parented by #699 and each void links host #706.

New rectangles #1082, #1109 and #1130 have dimensions .9 by .37 and reuse axis2 #929. New extrusions #1083, #1110 and #1131 reuse default axis3 #2 and up #522 at depth 1.6; the enclosing local placement supplies rotation. Fill placements reuse #974. The first frame reuses point rows #939, #940, #944 and #945, appending its remaining points. Later frames reuse those points and #1098 glazing axis but append new curves, profiles, solids, representations, windows and fill relations.

OriginalIfcCurvedWindowProof derives a tangent with frame_at and sided center offset. Its curved path calls opening_placement with standard=false and returns Some(tangent); the None default belongs to the standard branch. The source matches the construction pattern; no numerical proof parity test or build was run.
