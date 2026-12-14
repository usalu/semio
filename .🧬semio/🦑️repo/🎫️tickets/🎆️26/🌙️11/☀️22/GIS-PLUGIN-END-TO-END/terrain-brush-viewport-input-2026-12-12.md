# Terrain Brush Viewport Input

The standard Surface owner published the prototype WASM with SHA-256 `d3af8281c554d62a65e4968882d100081a545502d24ae18e4b810327640330be`. Its six browser tests checked the canonical rectangular grid and Three.js pick. The ordinary GIS3D runtime served the same bytes over HTTP.

Chrome runs `20261212T202950110Z-32476-88wtlm` and `20261212T203140349Z-33932-o3f7eh` still failed on the first brush click. The viewport received a primary down/up, the imported terrain was painted beneath the click, and history showed no edit. A subsequent diagnostic run instrumented the actual transformed terrain layer and observed no mesh pointer-handler entry. The existing raster import and replay passed in each run.

The terrain brush now captures primary input at the world canvas event source. It projects the viewport pointer through the current camera and uses the existing Surface elevation-grid pick. It keeps the original stroke recorder and sends the same one-shot edit request on release. The move-position mesh interaction continues to use its original event flow. The brush chooses the elevation grid directly while armed, including where a nearer scene object overlaps the terrain.

Chrome run `20261212T205458661Z-46072-pp76f5` proved one click edits the raster and Undo and Redo replay its exact bytes. Its Escape case exposed a drag commit after cancellation was requested. Escape now registers in the window capture phase before shell key handlers can consume it. The diagnostic harness measures history before opening the export panel and independently compares the raster bytes after cancellation.

Corrected Chrome acceptance `20261212T205928756Z-64323-812y1t` exited 0. The independent raster fixture verified 1,089 input samples and checksum 52,272. A single click changed 69 samples. The full drag changed 205 samples and added one edit entry. Escape kept the history cursor and exported bytes unchanged. Undo and Redo restored the exact raster bytes. GeoJSON picker and export also round-tripped all three fixture features. The diagnostic runner waits for the panel fold to enter shell history before measuring the brush gesture.
