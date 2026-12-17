# Raster Clipboard Placement

The compositor maps source image pixels by ancestor_world × raw_layer × [layer_width/source_width, 0, 0, layer_height/source_height, -layer_width/2, -layer_height/2]. The previous Copy recorded only ancestor_world × raw_layer and Paste placed crop origin into a newly centered layer. This shifted original-position pasted pixels.

Copy now records the full source pixel-to-document affine, including configured display dimensions, centering, scaling and ancestor transforms. Paste translates the selection crop in that pixel frame, applies the requested anchor there, then converts its pixel-to-document affine to a new root layer raw affine by adding the transformed half-crop size. For the 32×32 centered identity layer and 7×5 selection at (16,16), original Paste creates raw translation (3.5,2.5), restoring selected pixels to their document coordinates.

Real wasm tests of the direct, rotated, nonuniformly scaled and centered-anchor cases passed 20261213T112359808Z-24373-1gbdlh; the complete live editor passed actual dependency metadata checking 20261213T112427214Z-24776-4vgiwm. The independent compositor reviewer confirmed the transform algebra. The normal React result still needs pixel-exact public verification.
