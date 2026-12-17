# Canvas Painter Retirement Slices

Four ticket-only retirement cursors now retain their original owners and quote the next release before doing it. Each admitted step releases at most one string allocation, one empty item, or the container backing. An underfunded grant leaves the owner unchanged. Their terminal-drop guards prevent accidental ordinary destruction of retained work; abandoning one while unwinding leaks its owner rather than running unbounded recursive destruction.

| Slice | SHA-256 | Native verification |
| --- | --- | --- |
| [Scope plan](canvas-scope-plan-retirement-dec13.rs) | `158b557f9bbffe1466bb8544d4fdb30d13d7b37c66e2ca5cb83a3b1846cef5d4` | Two tests, `20261213T032448789Z-3885-9xtit6` |
| [Raster request collector](canvas-raster-requests-retirement-dec13.rs) | `ba1f436422b525438968d1569faef193a84f6a421e3b2660ece7913dcd259781` | Two tests, `20261213T032554068Z-4902-9tslqp` |
| [Source list](canvas-source-list-retirement-dec13.rs) | `abd46dadef7ed7152dcddfcde7f49f6fc226d829f8c58206734f00dc96a10d74` | One test, `20261213T032657086Z-5845-tsd3wc` |
| [Layer group ancestry](canvas-group-list-retirement-dec13.rs) | `a955b820d8f76c91a9661c2fc0c9edff1fc3cad20011e581932296d018dc4f43` | One test, `20261213T032811083Z-7195-o5jili` |

The native harnesses compile the staged scope and group data declarations or actual raster collector with small grant and queue doubles. A counting global allocator compares each release receipt with the actual allocator layout released during that step, including empty strings and empty containers that retain backing. These checks do not prove source-matched crate integration or establish a third-party behavioral oracle.

The [stepped painter draft](wgpu-group-stepped-painter-dec13.patch) now takes a sorted, unique vector of raster sources instead of a `BTreeMap`, whose internal node releases are not exposed by the standard API. The caller must validate and build that list under admission; the revised painter passed the pinned nightly parser in `20261213T032657086Z-5845-tsd3wc`. The cursors have not been spliced into the painter or frame payload. `CanvasLayer` still owns other nested allocations, including path and clip vectors, style and text structures, image data and arbitrary JSON. Those need measured incremental retirement, as do the painter's stack and candidate draw. Painting and cancellation must remain held until a coordinator retains every original owner and implements all close phases. No shared source or signed artifact was changed.
