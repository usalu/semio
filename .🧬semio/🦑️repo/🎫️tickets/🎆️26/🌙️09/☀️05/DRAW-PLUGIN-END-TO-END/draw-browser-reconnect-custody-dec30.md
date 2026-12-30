# Draw browser acceptance proves reconnect repair in the same page

The offline eviction smoke check previously turned the network back on and immediately reloaded the page. That could pass even if the existing editor failed to restore its offline cache on reconnect.

The check now records the editor's navigation time before reconnecting, waits for its offline-ready confirmation and recovered core cache key without reloading, and verifies that the page still has the same navigation time. It checks the recovered bytes against the compressed or decoded representation admitted by the startup manifest. Pinned runs keep the already verified manifest for this check rather than reading a fresh inventory later. The separate reload-after-eviction path remains available.

- Four independent Node fixture cases cover a compressed core, its authorized decoded representation, altered bytes, and a replacement page. Together with the six release pin cases, all ten passed in `20261230T045428829Z-34880-xrvj2e`.
- The integrated Playwright harness syntax passed in `20261230T045428402Z-34886-2vqb2p`. The neutral checks exercise real hashing and browser-like response bodies through a controlled port. They do not execute the full candidate in Chromium or WebKit.
- The standalone Chromium canvas capture helper now passed after admission. Its synthetic canvas is not a Draw runtime. The two canonical release producers and the joined Chromium Draw checks remain queued. See [the lease and fleet route recheck](draw-lease-route-recheck-dec30.md).
