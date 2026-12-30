# One verified transfer when a Draw cache write fails

The release worker's online fallback used a second HTTP request after it had already downloaded and verified an asset if the browser refused the cache write. The controlled server observed two requests, even though the first response contained the exact release bytes.

The downloader now makes a fresh response available from those same verified bytes. If cache persistence consumes the original body and then fails, the worker can serve the verified asset without downloading it again. The fixture injects that failure, checks only one request was made, and verifies that a later corrupt response is still refused. Cache open and lookup failures continue to use a verified network fallback. The path does not declare offline readiness.

All 82 launcher and offline tests passed. The controlled release passed inventory and digest-pinned temporary promotion, then passed installed-byte verification. The [packed core loader](draw-packed-cache-denial-dec30.md) separately tolerates rejected or synchronous failures in cache operations and verifies the network bytes against their recorded identity. Its focused packed suite passed 22 tests.

The [startup duplicate asset audit](draw-duplicate-startup-assets-dec30.md) identified an earlier HTML stylesheet request that can overlap the startup inventory download. It records source evidence only, without measured transfer timing. The official build jobs were still in host memory admission, and the current Pages checkout remains at the previous preview.
