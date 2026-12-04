# Scheduler Bootstrap Recovery

The observed common scheduler executable predates source proof and fails its proof probe. Cargo returned that stale executable from the shared target; a fingerprint or replicated timestamp interaction is a hypothesis, not a proven cause.

Scheduler compilation now uses target and build lanes keyed by scheduler source digest and compiler/environment identity. It checks up to four deterministic lanes and skips those containing an executable with a failed source proof; existing receipt, fleet verification, custody, capacity and source checks remain in force. Both repository Cargo helper and component-pass entry points use scoped lanes.

The language-independent lane corpus covers stable and changed source/identity; the test uses SQLite as an independent equality oracle. Additional cases exercise a stale Windows executable and bounded refusal. The scheduler suite passed all 11 tests on a remote worker with unchanged used files. The Cargo helper suite passed all 7 tests after falling back to the local capacity queue; both suites passed with used files unchanged.

The selector treats a proof mismatch, timeout, nonzero exit, or execution error as unverified. It leaves that existing lane untouched and tries another; four unverified lanes cause refusal. A slow valid executable can therefore trigger an unnecessary isolated rebuild. Corruption arising after lane selection fails the existing post-build proof rather than retrying. An actual cold build and source receipt remain to be verified end to end.

## Actual Cargo bootstrap

Normal `repo cargo` built the prototype scheduler in scoped lane `02476ead3b36e80e6466cca4aa9685f7` and reported publication to the fleet at key `eca99c466b95`. The lane receipt’s three input hashes match the files. A separate probe of the 1,169,592-byte executable confirmed its reported digest `7bdcba62a8d85e47e5aa99c1646c04a91ed90eca704659f810ac5d0370dc02bb`, SHA-256 `871d40cf8511b72bc3eede665584d2a7c3d149dd339f811a298326f21fba9f32`, and the `emitsLink` wire field. Cargo progressed beyond the bootstrap into the scheduled check. I stopped the optional check when its compiler requested 239 MB beyond its reservation, freeing that grant for integrated verification. The two stdio integration targets are queued from the new sealed source.
