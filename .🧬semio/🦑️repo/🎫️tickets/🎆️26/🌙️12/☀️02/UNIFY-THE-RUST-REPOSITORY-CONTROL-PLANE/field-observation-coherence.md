# Field values and recorded input digests

A deterministic edit during field extraction made graph discovery record the first value's digest and return the second value. The regression test failed on the public observation API. The field owner now extracts once, records the digest of that sample and returns the same value or propagates its original error. The independent Python digest model continues to cover both nested values and failure cases.

On the synthetic 100,000-entry Cargo graph with 160 owners, an instrumented cold closure pass fell from 3,368 to 2,527 filesystem calls. Reads fell from 2,203 to 1,362. The 841 saved reads correspond to repeated field extraction. Both figures use the same test world and instrumentation. The existing per-pass cost test also passed with a warm cache.

The seven functional suites passed 39 tests and 2,258 assertions, including native manifest workers, graph discovery, packed snapshot decoding, and the 200-manifest Python oracle. Fixtures used a neutral directory name pointing to ticket-owned storage because the graph deliberately excludes ticket paths from input observations.

[Before](🗑️generated/routes/owner-pass-cost.json) · [After](🗑️generated/routes/owner-pass-cost-corrected.json) · [Reproducer](measure-closure-owner-cost.ts)

A separate settled-file check reproduced a stale package identity after its manifest changed. The previous validator could memoize a projection against the stamp of the source file even though the extractor also read an additional file. Validation now retains such a memo only when every file read is covered by its stamp, and includes the declared paths in the key. Both the live-edit and settled-file cases passed the seven-suite rerun (39 tests, 2,258 assertions).
