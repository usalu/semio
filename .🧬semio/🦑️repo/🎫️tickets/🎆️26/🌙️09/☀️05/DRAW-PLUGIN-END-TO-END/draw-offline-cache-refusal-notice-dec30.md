# Offline refill storage refusal

A controlled release whose background refill cannot open or read CacheStorage, or cannot write a verified response, now reports that specific failure to its scoped clients. The launcher shows a quiet localized offline-save failure with Retry, clears offline readiness, and keeps any higher-priority update or save notice in front. The failure remains available underneath that notice until the current controller confirms a successful refill or retires. A non-storage network failure does not introduce this storage-specific warning.

Retry sends the existing explicit resume request. An explicit retry clears the cache-open refusal backoff; if it arrives during the preceding failure advisory, it waits for that refill to settle before starting another. Automatic retry throttling, worker activation and the shared semio-content-v2 cache identity remain unchanged. The existing verified online fallback is covered by the worker suite.

The neutral cases cover open, read, write and network failures, plus English and German notices. Before the fix, the worker and Boot/JSDOM suite failed all three storage classifications and both localized notices (20261230T052759323Z-11758-w01r68). The final staged-worker and actual Boot renderer suites passed 78/78 (20261230T053035828Z-10149-0bt2ry), including immediate retry ordering, non-controller messages, higher-priority notice preservation, successful readiness, controller retirement and verified online responses. These tests use a staged worker VM, local server and JSDOM, not a live installed Draw release.

## Retry transport refusal

The Retry action previously changed the notice to a saving spinner even when the current controller's postMessage threw synchronously. The current-controller post and ask now return whether posting returned normally; Retry changes to Saving only after that result and a fresh controller-identity check. A missing or retired controller still clears its old notice through the existing retirement path. A normal post does not prove that the worker subsequently completed the refill.

Actual Boot renderer/JSDOM tests for English and German first reproduced the stuck spinner (20261230T054139121Z-92857-lfa626). The final Boot and staged worker suites passed 78/78 (20261230T054215126Z-36711-qzx1wh), including failed post retaining Retry, successful post, missing controller, current-worker readiness and update notices. A neutral transport fixture specifies both outcomes. No live browser was run.
