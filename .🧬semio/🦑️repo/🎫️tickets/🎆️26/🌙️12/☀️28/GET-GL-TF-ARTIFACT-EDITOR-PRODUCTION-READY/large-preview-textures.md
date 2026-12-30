# Cancellable decoding for large preview textures

Large viewport textures previously decoded the entire Base64 string in the acquisition call, before yielding to the browser. The image store now processes at most 128 KiB of encoded characters per host turn before handing the finished bytes to the browser's image decoder. The decoder carries incomplete quartets across turns, accepts the existing whitespace and unpadded-tail forms, and reports invalid interior padding. It writes into a single output allocation.

The image store still shares in-flight work among active viewports. If the last viewport releases its lease during the paged work, the next turn retires the partial bytes before starting native image decoding. The store checks the exact active entry so a delayed turn from a retired image cannot affect a new lease under the same key. The existing texture controls can cancel while Base64 conversion is in progress.

The first focused run reproduced synchronous decoding. The final store and material suite passed 15 cases, including exact comparison to independent Node Buffer bytes, padded and unpadded tails, malformed padding, shared leases, cancellation and reacquisition. The mounted retry and focus suite passed 4 cases. A standalone Chromium WebGL check rendered the expected green pixel using a 223,086-byte PNG behind a corrupt optional WebP, through the actual browser decoder and mesh appearance code. Sharp separately verified the PNG bytes and the browser harness passed strict TypeScript.

The packed Pages import and export journey now includes the same large fallback GLB and checks original image bytes on export. Full packed-browser execution is still pending.
