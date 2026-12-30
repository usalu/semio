# Browser model retention and acquisition

Decoded GLBs now use a separate ready cache limited to 64 models and 128 MiB of estimated retained inputs. Estimates account for encoded input and URL size, unique decoded geometry buffers, image expansion and scene metadata. One working assembly can separately reuse its model group references and cached cutter output within a 192 MiB estimate. The inactive cache’s entry limit therefore does not cause a 65-model shot to download its entire assembly again after a camera or order change.

Each drawing owns its download interest. Failure cancels its pending model requests when they have no other subscribers. Cancelling one drawing still lets another drawing finish a shared download. An abandoned load cannot repopulate the ready cache, and a later retry can fetch it again.

A cropped triangle also exposed a renderer crash. The frustum writer now reserves room for the clipped polygon before obtaining the backing array. A five-corner fill regression checks the exact projected vertices and independently rasterizes the SVG with Sharp.

The full renderer run `20261230T054713324Z-4842-970cwa` passed 172 tests and 15,937 assertions. Independent checks use lru-cache for byte eviction and hit order, Three.js objects for shared buffer and image accounting, and Sharp for clipped fill pixels. Tests cover a 65-model working assembly, shared download cancellation, batch failure and retry, B-rep GLB projection, and Chromium WebGL previews and PNG exports. Release preflight resolved imports for 106 pinned sources and both release gating laws passed.

Native work staged funded merge transfer and funded model-range input for the cutter. These are uncompiled, and projection metadata custody and real host routing remain open. The checked label-shift plan rejects overflow without mutation; existing merge callers have not been migrated. Its six boundary cases matched independent BigInt and decimal.js checks.

The pinned renderer stage and the fresh browser component run are both still live and capacity queued. No renderer candidate receipt is present, and the previous Pages package remains installed. The two free fleet hosts had no usable execution role: one is operator-disabled, the other has stale readiness. A local leaked-process dry run was queued and has not produced a cleanup finding. No commit or push was made.
