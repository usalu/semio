# Offline worker read audit

The staged worker validates retained response bytes and origin responses against the asset length and SHA-256 metadata before use. Concurrent repairs can duplicate requests, hashing and writes; successful writes represent the same expected bytes. Cache writes are awaited before returning a repaired response.

The repair path reconstructs a fetch from the request URL and therefore does not forward the original signal, request headers, cache policy or mode. An aborted cache-miss request does not cancel its origin transfer and validation. The route admits GET requests with Range or conditional headers but serves the whole cached resource without applying those headers. Assess whether those request forms are within the shell contract and test cancellation if required.

The worker does not call skipWaiting. Normal service-worker activation waits until the previous worker has no controlled clients before activate deletes obsolete version caches. Browser lifecycle and cache behavior require actual browser tests. Each cache hit clones, buffers and hashes the entire response; benchmark representative release assets and concurrent loads.
