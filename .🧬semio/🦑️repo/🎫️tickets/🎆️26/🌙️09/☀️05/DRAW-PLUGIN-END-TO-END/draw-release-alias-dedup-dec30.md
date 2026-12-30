# Draw release asset aliases

Startup and background inventory fills now schedule one transfer for paths with the same published digest and byte length and the same optional decoded gzip digest and byte length. This preserves the four-lane concurrency limit and leaves the largest distinct startup transfers first. Missing (404 or 410) and digest-invalid representatives fall through to another declared alias and verify its bytes before storing them. Aborts, transient HTTP errors and cache write failures keep their existing handling. Shared flights across fill calls still use the requested path. The worker serves the cached bytes with the requested path’s MIME, including for HEAD and offline recovery.

Progress remains measured in logical inventory bytes, including cache hits and covered aliases. On an alias retry, byte progress cannot move backwards or exceed the inventory total. This check covers content availability for the cache. The verified Pages pack continues to check that each physical path is present.

## Measured installed preview inventory

Preview version `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`.

| Inventory | Paths | Distinct representations | Duplicate paths | Bytes repeated in inventory |
| --- | ---: | ---: | ---: | ---: |
| Startup | 42 | 41 | 1 | 4,821 |
| Full | 1,230 | 1,206 | 24 | 3,502,401 |

These are manifest byte totals. A warm cache already covers some duplicate paths, so actual network savings depend on paths sharing a cold fill and were not measured on a production browser.

## Verification

- Before the implementation, the three-alias regression made three transfers and rejected a missing path despite a valid alias. Afterward it made one transfer, and successful fallback verified the final response before publishing.
- Language-neutral fixture `release-aliases.json` covers simultaneous aliases, missing and corrupt responses, decoded alternatives formed with Node’s zlib/crypto APIs, and cache-write refusal.
- Updated the boot concurrency fixture to serve eight distinct files, so it still verifies the four-request bound and abort behavior. Updated the worker flight fixture to pass browser-shaped Request headers.
- Launcher and service worker tests passed 97 of 97 across 18 files, including requested-path MIME and cross-caller cancellation. A controlled Vite release passed staging, digest-pinned promotion, and installed-byte verification in an isolated destination.
