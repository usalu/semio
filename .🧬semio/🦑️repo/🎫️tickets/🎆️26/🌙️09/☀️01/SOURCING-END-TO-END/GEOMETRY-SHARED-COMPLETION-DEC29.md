# Shared geometry completion and stale stops

The active preview cache permits two app instances to hold the same definition/value/detail key. If one instance cancels while the other completes the shared evaluation, the completed entry is usable but the first instance’s stopped-key marker previously remained. A later normal cache eviction could remove that ready entry; requesting the same geometry then recreated unfinished work still marked stopped, so it did not resume.

The completion turn now clears stopped markers for that exact key after the entry is ready. Pending work still respects cancellation, and stops on different geometry remain intact. This is a cache-owner lifecycle fix; the existing geometry job drives the legacy evaluator and this change does not claim that evaluator is fully funded.

The mounted scene-library law exercises real shared requests from two instances, cancellation, evaluation completion, the same removal used by cache eviction, recreation, and preservation of an unrelated stopped key. The neutral state fixture passed an independent lodash set oracle. Static checks confirm the law is under the existing cfg-test scene mount. Native Rust execution remains deferred; the coordinator owns the next source census.
