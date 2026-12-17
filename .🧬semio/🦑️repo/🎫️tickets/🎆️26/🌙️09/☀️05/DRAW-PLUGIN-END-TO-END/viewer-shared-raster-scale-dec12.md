# Mounted Viewer Shared Raster Scale — December 12

The ticket-only native fixture passed under an explicit 2,048 MB reservation (`20261212T223017500Z-20147-2tznph`). It uses the actual staged paired mounted owner, with one inline prepared raster and repeated authored references. Neutral cases specify the shared ID and 1, 16, 64 and 256 layers. JSON parsing verifies every emitted asset ID, the reference count, exactly one PNG URI in the raster-source lane, no data URI or `src` in the layer lane, and one source table entry. Both owners are retired after each completed mounted job.

| Layers | Layer bytes | Raster-source bytes | Turns | Elapsed microseconds | Bounds |
| ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 637 | 137 | 443 | 4,982 | [5, 7, 10, 10] |
| 16 | 3,457 | 137 | 1,502 | 11,081 | [5, 7, 10, 10] |
| 64 | 12,481 | 137 | 4,925 | 39,322 | [5, 7, 10, 10] |
| 256 | 48,577 | 137 | 18,589 | 157,866 | [5, 7, 10, 10] |

Observed layer bytes are 449 + 188 per layer for this specific fixture; the source lane remains 137 bytes. Times are single fixture observations, not a benchmark. All clones use the same transform, so bounds are expected to remain equal. The runner reuses scene and paint rlibs only after checking their exact hashes from the previous passing parent run. The test uses inline raster data and the cached p43afb hybrid graph; it does not prove browser behavior, actual host blob transport, linked framework adapter behavior, or a fresh source-matched runtime.
