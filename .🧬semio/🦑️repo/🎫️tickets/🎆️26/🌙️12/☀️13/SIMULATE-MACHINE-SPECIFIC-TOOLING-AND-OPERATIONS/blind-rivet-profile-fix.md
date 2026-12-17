# Blind Rivet Profile Fix

The installed sleeve meridian is correctly defined in the XZ plane and must revolve about +Z. The failed helper `planar_face_from_wire_sync` explicitly accepts only faces parallel to XY. The sleeve now uses `planar_face_from_points_sync`, whose native constructor computes the true planar normal and closes the meridian, before the existing full revolution and placement translation. The sleeve section, central mandrel lumen and native-volume expectation are unchanged.

The neutral fixture and replay tests already caught the failure and check full B-Rep validation, measured volume, lumen and shank classification. A translated sleeve adds validation, volume invariance, and translated inside/outside classification. The coordinated native lane must rerun both blind-rivet tests; this change has not been runtime-verified here and no broad Cargo build was started.
