# Browser Bridge Receipt Contract Audit

The grouped bridge validates factory bases, selects the matching per-factory component receipt, and caches content keys per base. Valid lowercase SHA-256 digests provide the first 32 hex characters as the core URL h parameter. Missing or invalid digests fall back to the original rebuild-versioned URL. The shared layout remains the default. Unknown components are refused.

Existing grouped component tests cover factory selection, per-factory receipt selection, two distinct valid hashes, malformed and absent hashes. The added assertion checks version fallback and content-addressed URL behavior with a simulated browser module URL because Bun strips file import queries from import.meta.url.

Focused grouped test run 20261213T013539285Z-41964-s3k1u9 passed: 2 tests, 32 assertions. The repo launcher used the current retained generation after a separate live stateChargePolicyV1 import failure.
