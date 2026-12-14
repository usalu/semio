# Canvas2d Raster Owner

The typed scene catalog declares `Canvas2dScene.rasterSourcesJson`. The Rust owner had lost that field and its `RasterSources` lane while the transient window guard, borrowed-page test, scene reconciler and renderer still depended on them. Restored the optional field through serde, pack, value conversion and lane split/merge, with matching TypeScript model and shared lane fixture. The guard remains intact. Updated two scene literals and the value round-trip test.

The existing borrowed-page scene-resource test through the verified repo binary (run `20261212T100541643Z-32857-2c1p1l`) failed with E0609 before it was stopped to return capacity. Its Cargo source at `/Users/ueli/.lv/o/3f08/s/repo-4` contains the old Canvas2dScene without the raster field, whereas the live owner contains it. The snapshot therefore does not prove or disprove the live repair; warm Editor verification is owned by the main task.

A search of framework Rust, TypeScript and JSON found the separate canvas overlay helper and carrier only in the TypeScript lane test, with no production references; no overlay implementation was inferred from that test.
