# Cold Draw startup under stalled browser storage

Draw now opens online automatically when the optional offline cache probe, a cache read or a cache write stalls on first startup. The read and open use the service worker's existing three-second budget and writes use its ten-second budget. Draw cancels its speculative offline download after a cache failure. A native cache operation that is already in progress may still settle later. The user can also choose Open online immediately or pause and retry a download as before.

A healthy first startup reuses the already opened cache for download, removing a second browser storage call. An explicit retry reacquires the cache as needed. Returning tabs already controlled by the service worker retain their existing immediate-start path.

- Before the change the three stalled cache phases had no automatic deadline, and the healthy fixture opened the cache twice (`20261230T033240680Z-88247-3ddcnn`).
- Full launcher and worker tests passed 144/144 in `20261230T033336300Z-24903-keu4tr`. Neutral fixture cases exercise the actual startup control functions with controlled browser storage calls and timers.
- Current package staging, digest-pinned promotion, installed byte verification and packaged worker checks passed in `20261230T033336294Z-24902-xuzcgm`. These used a controlled fixture.
- A supported locale with underscores now formats library dates and renders previews. The mounted library and adjacent suites passed 95/95. [Library locale verification](draw-library-locale-date-dec30.md)
- The pinned Pages smoke checks served manifest bytes against the SHA-256 from the admitted local candidate before using its asset inventory. Pinned smoke commands now supply `--manifest-sha256`, and pinned upgrades also supply `--upgrade-manifest-sha256`. Forged inventory and independent digest vectors passed in the helper tests. [Browser pin verification](draw-release-browser-pin-audit-dec30.md)
- A stationary pen dab grows with increased pressure in the brush source. An independent raster oracle passed for the neutral fixture; the Rust geometry and DrawingSession regressions still require native admission. [Stationary brush scope](brush-stationary-pressure-dec30.md)

The exact build and Chromium sessions remained in the native queue. The managed frontend output still has its December 28 timestamp and lacks the current source witness. The existing Pages preview was left in place.
