# Catalog rendition release size, 26 December

The verified Pages build has 2,325 non-realistic style modules. Their JavaScript includes an escaped JSON string parsed by the module. A Node zlib probe read each module, compressed the exact JSON with DEFLATE, encoded the result as base64 and independently inflated it back to the original string. Every round trip passed. [Measurement script](rendition-transfer-size.mjs)

The style modules totaled 753,851,606 bytes. The equivalent packed JavaScript modules totaled 62,257,187 bytes, a reduction of 691,594,419 bytes (91.7%). The largest packed module was 308,575 bytes. This measures file size on disk. HTTP compression and runtime decode overhead require separate checks.

The existing Vite plugin already defers payload materialization and packs realistic asset headers, drawings and volumes. An equivalent style payload can reuse this build mechanism and preserve the authored rendition schema. Include the encoding in the deferred module's content identity so Pages caches cannot serve an older module for the new route bundle. Decode the loaded module through the catalog adapter. Keep the public rendition document stable for drawing, model placement and exports.

Verify every decoded style against its authored file, the four drawing and model scales, styled detail and model selection in Chrome, Firefox and WebKit, staged byte equality and the page's current main-thread responsiveness. Measure the effect of decoding realistic and detailed renditions and of selecting no non-realistic style before changing the load policy.
