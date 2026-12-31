# Envelope Stroke Matches White House Silhouette

## Problem

Beat1 red Hülle still misses the white section outline: `house_section.outer`
jumped from the wall–roof junction straight to the eave tip, so the stroke did
not follow the roof slab (underside → eave end → ridge) and read as an offset
glow past the white walls/roof.

## Fix

Rebuild `outer` as the exterior silhouette of the white fills:

floor → left wall outer → roof underside to left eave → eave end → ridge →
right eave → underside back to right wall → floor.

Beat1 keeps `set_points_as_corners(hs["outer"])`; slightly tighter stroke so
the line sits on the white edge.
