# Scene Raster Lease Compile Fix

Scene raster support now supplies `RasterSourceLease::Contiguous` around its existing retained raster leases to the affine sampler and compositor. The pending publication and funded scene table own the same lease type, preserving their rollback and controlled-retirement route. The child-handoff test still checks the exact pixel pointer inside the contiguous owner.

The managed native build reported two type mismatches at these boundaries. The central build owns the rerun.
