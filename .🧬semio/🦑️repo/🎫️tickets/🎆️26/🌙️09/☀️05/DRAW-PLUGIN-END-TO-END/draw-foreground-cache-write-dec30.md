# Draw serves verified assets while offline storage is writing

A foreground request already had the correct bytes after digest verification, but the service worker held the response until CacheStorage finished its write. A request that joined an offline refill waited on the same write.

The shared transfer now makes its immutable byte factory available immediately after verification, including to requests that join while the write is pending. The fetch event keeps the write alive, and the offline refill still waits for publication before reporting readiness. Consumers receive independent response bodies. Digest failures, cancellation and offline readiness retain their existing handling.

- Both held-write cases previously timed out before the verified bytes could be read. Red run `20261230T050608394Z-5395-3ludqc`.
- Independent Node ran both cases with a controlled CacheStorage port, one real digest-verified transfer, and a late joining request. Both passed in `20261230T050643283Z-23952-qjtoht`. The full Bun startup and worker suites passed 188 tests in `20261230T050643290Z-23953-nhhbm6`.
- The synthetic Vite-built package passed release identity, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery in `20261230T050643285Z-23951-k3jfcn`.
- The [geometry import audit](draw-missing-solid-cut-port-dec30.md) identified a live repository claim for the overlapping host boundary. It did not find an existing compatible browser-side cutter module. The production build and live browser run are still in host admission.
