# Unit Eviction Evidence Tests

The maintained CAS holder suite now exercises six neutral cases through the real `UnitEvictionEvidenceV1` and an independent Python oracle: successful versus failed and absent attempts, duplicate variants, dry run, the 64-key bound, invalid key material, and displacement of a key with duplicate variant observations. Additional checks reject another holder kind, an incorrect shard and an outside path.

The existing real capacity test exercises two independently registered holders and physical deletion, checks the exact keys attached to each holder and matches the actual reclaimed six MiB of blobs to the holder logs. A prior existing shared-object test also verifies that a still-referenced blob survives. Failed unlink and cancellation races remain covered by neutral model semantics rather than a newly injected physical unlink failure.

`repo test-file` passed all 14 holder tests and 396 assertions on source snapshot `3de42e1fb59c`; the repository verified the 342 consumed files unchanged. The Python oracle independently passed all six cases.

## Rotation and physical accounting follow-up

The maintained holder test now fills a real temporary directory-backed log to its schema limit, triggers actual writer rotation, checks the current and previous segment bounds and content, then asks the Cargo reader to aggregate the three records. Existing physical tests now also check per-holder logged reclaimed bytes where a second live entry holds a shared blob and where a workspace hard link protects a blob. The collector has no progress callback between holder-plan construction and unlink; a deterministic physical ENOENT/failure race would require a focused injected hook and remains untested.

The latest combined official holder and adjacent Cargo test request timed out after 300 seconds before producing test output while the mounted Bun receipt was unavailable. A cached native Bun process starts from `/private/tmp`, but loading these workspace modules also stalled; neither run establishes pass or failure. The edited test file passed Bun TypeScript syntax transformation from outside the checkout, and its imports resolve as physical paths. The previous 14-test passing snapshot predates this follow-up.

Updated source roster: `cas/🫂️holders/🧪️tests/🟦️.ts`, `cas/🫂️holders/🧪️tests/🔣️evictions.json`, and `cas/🫂️holders/🧪️tests/🐍️evictions.py`, relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️`.

## Isolated writer and reader verification

The enhanced [isolated verifier](verify-isolated-history.js) extracts the authored holder eviction writer, history rotation functions, Cargo log-path function and `readEvictionsV1` directly from their source, compiles them in memory and injects imports and the actual policy. It ran from `/private/tmp` against a real disposable ticket directory. The holder writer rotated an 8,388,608-byte previous segment, emitted two current records carrying the exact unit key, and the authored Cargo reader reported three records, capacity count 3, 14 reclaimed bytes and times 10–30. Current segment was 412 bytes. Scratch was removed. This executes the actual function bodies under injected dependencies; it does not exercise normal module loading, real collector deletion, concurrent rotation, or replace the blocked official test suites.

## Complete maintained holder suite on an independent volume

On December 4 the unchanged Bun holder test suite passed all 15 tests with 406 assertions in 771 ms, including the 300-case Python model, a genuine collector eviction, receipt history rotation, and the adjacent Cargo reader. The ticket harness stages the current test's 396 authored module and fixture files by content into a disposable directory on the independent ticket-owned APFS volume and runs the pinned user Bun there. The run exercises the actual import graph and filesystem effects. It qualifies the holder suite; it is separate from the integrated release and full Cargo test suites. See verify-physical-holder-suite.py and generated physical-holder-suite.log.

The maintained adjacent Cargo history suite also ran against the physical current-source closure. The selected lookup rotation and eviction/stats cases passed 11 assertions in 65 ms; seven unrelated churn cases were filtered. The standalone harness staged 643 source and fixture inputs.
