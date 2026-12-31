# IFC offline release navigation audit

Scope: read-only review of `ifc-offline-shell-consistent-navigation-portable.ts`, `ifc-offline-update-status-overlay.ts`, and the current prototype worker. No browser tests or benchmarks were run as part of this audit. The coordinator reports the R330 Chromium scenarios passed.

## Release gate

- A distinct online 200 HTML response is returned if `usableOfflineEntry()` cannot verify the entire active closure. Evict one old dependency while retaining the old entry, then navigate online with a newer waiting release: the newer entry can execute under the old worker. This can recreate the observed R327-to-R328 draft problem. The delayed path has the same outcome if the closure is unavailable. Do not admit a distinct entry as a safe fallback unless the new release and its required closure have been activated coherently. An exact active entry can be repaired, but that does not establish that its dependencies are intact.
- A deadline necessarily hides a 404 or redirect that arrives after the deadline if an offline fallback is served first. Specify and test this tradeoff explicitly. Early non-HTML, non-200, redirect and 4xx responses pass through; 5xx responses prefer a usable fallback. Test 404, redirect, and 5xx both before and after the deadline.
- The abort listener is removed when navigation resolves to a Response, not when its body completes. A later client cancellation is not forwarded to the upstream fetch. Explicitly dispose of an unselected response body and verify cancellation of the upstream stream after headers, including a stalled response and a response whose verification branch was cloned. Avoid awaiting a single tee branch cancellation while the other branch remains unread.
- The cache-closure check verifies all other assets concurrently on each fallback using `matchesAsset`, which allocates an asset-sized array and hashes each body. Foreground cost is O(total closure bytes) with peak allocations potentially proportional to the entire closure; stream tee buffering can add to this. Benchmark p50/p95 load latency, peak memory and slow or missing asset behavior on representative low-memory devices, and bound concurrency. An earlier check alone does not establish current completeness after eviction.

## Lifetime and updates

`respondWith(navigation(event))` synchronously extends the fetch event until its response promise settles. The two `waitUntil` calls are made before that promise settles, so their asynchronous placement is consistent with the specification; cross-browser tests are still required. Test service-worker termination and cache repair completion.

The banner correctly avoids forced activation and warns to close all editor tabs. Browser lifecycle timing and background tabs mean a plain reload is not a reliable activation mechanism. If an explicit update action is added, durable flush and coordinated readiness across every controlled editor must precede activation; retain resources needed by old live clients or reload them safely. Ensure the warning is present and localized when an update is already waiting and after it finishes installing.

## References

- [Service Workers specification: event lifetime and respondWith](https://www.w3.org/TR/service-workers/)
- [Service worker lifecycle](https://web.dev/articles/service-worker-lifecycle)
- [MDN caching and eviction](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Caching)
