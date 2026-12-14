# Viewer Raster References

Viewer image records emit `assetId`, `width`, and `height` in that order. The ID comes from the asset index verified by SceneBindings. RasterSources continues to emit each asset ID and URI once; editor output is unchanged.

A neutral two-image fixture and a focused source-field test cover repeated references and distinct dimensions. The managed Rust formatter parsed the source, and JavaScript checked the fixture. The Rust test has not run under the current capacity constraint. The receiving viewer must consume the paired RasterSources lane and resolve `image.assetId`.
