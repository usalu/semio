# Returning to Draw when CacheStorage is denied

Open online previously bypassed the page's optional cache setup, but an installed release worker could still intercept the entry module and fail at cache open or lookup. A cache write refusal could also turn a verified fetch into a failed request. The controlled staged-worker fixture reproduced all three failures.

The release worker now distinguishes storage failure from HTTP and integrity errors. When storage is denied, it can fetch the pinned release asset directly, verify its bytes, and return it without reporting offline readiness. A wrong digest remains a failed response. The neutral fixture uses a real loopback server and checks the delivered MIME type, digest, empty cache, and stale-release response to changed origin bytes. Normal cache hits and refill behavior retain their existing path.

All 82 launcher and offline tests passed. The controlled release passed independent staged inventory and digest-pinned temporary promotion, followed by installed-byte verification. The [application-level audit](draw-cache-denied-application-paths-dec30.md) records independent loader paths that still need their own evidence. The [first-pencil probe](draw-first-pencil-performance-probe-dec30.md) has stronger page lifecycle and viewport checks, and its controlled cases passed. Live browser verification remains open.

The official builds still await host memory. The actual Pages checkout remains at the previous preview.
