# Remodel product-route offline boot

The regression was a stale test fixture, not evidence of a production bug. The real React boot now fetches and admits the selected plugin descriptor before mounting. The fixture supplied a synthetic `example.test` module URL but no descriptor response, so it reached DNS. The route test already replaces the shell consumer, but exercises the actual dev entry, renderer and descriptor admission.

The fixture now supplies a language-neutral descriptor and exact URL. A strict local fetch substitute serves only that descriptor, records both boot requests and rejects every other URL. The existing authored-product and whole-shell assertions remain unchanged. A separate real-boot rejection test confirms a foreign descriptor owner cannot mount the shell.

- Original full-suite failure: `20270102T030037229Z-32035-a560cq`.
- Focused reproduction: `20270102T030612060Z-34776-m3kfjk`, failed on DNS.
- Focused corrected test: `20270102T031212328Z-38861-ref7ic`, 2 passed.
- Full Remodel suite: `20270102T031318312Z-40241-zhmgai`, 8 files and 1,611 tests passed.
- `repo limits` passed for the changed fixture and test.
- Focused `repo typecheck --local --no-importers` did not run the compiler: memory admission remained unavailable for over five minutes, so the queued request was cancelled (`20270102T031422114Z-41720-wkwuki`).

Changed: `✏️s/🔌️plugins/📸️remodel/🧪️tests/🛍️product-route/🔣️.json` and `✏️s/🔌️plugins/📸️remodel/🧪️tests/🛍️product-route/🟦️.test.ts`. This scoped work leaves the parent Remodel ticket open for its owner.
