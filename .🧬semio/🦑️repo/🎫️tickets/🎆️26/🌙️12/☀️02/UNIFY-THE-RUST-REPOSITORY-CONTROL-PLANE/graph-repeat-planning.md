# Repeat graph planning

The verified full-checkout Rust plan took 575.62 seconds overall. The graph worker took 58.38 seconds and the subsequent run reservation accounted for roughly 490 seconds. The reservation remained in force for the repeat check.

## Profile

The detailed baseline separated owner discovery from persisted memo reads, seeding, checks, and writes. The first inventory spent 0.417 seconds reading the memo, 1.684 seconds seeding 157 owners, 1.019 seconds checking its observations, 32.051 seconds on owner discovery, and 0.424 seconds writing the memo. The previous timing included discovery in the write time. Two later inventories opened and seeded the memo again and spent another 29.046 and 23.621 seconds on owner discovery. The admission-memo phase also included about five seconds outside the measured read, seed and observation checks.

This baseline followed real checkout changes. The first repair named an edited tooling file. Later repairs reported changed owner registry and closure graph facts. It reached the normal bounded seal after four repair rounds and returned a verified reply. I withdrew the baseline client at the next run reservation because the worker measurements were already collected. Its elapsed time cannot be used as an unchanged-source comparison.

## Admission reuse

A selected reader without an exact journal cursor now retains the packed observation rows of an admitted memo for another inventory in the same read. When the read publishes a new memo, it retains the exact rows it published. Before using those facts again, it checks the registry, forgotten paths and every retained source observation using the existing owner. It then performs the usual membership hash, graph freshness check and seal. A stale fact returns to the persisted admission path. The exact-journal read continues to use its existing attestations. The cut is local to one graph read and retains no parsed owner payloads. Graph and run reservations use the existing gate.

An unchanged fixture now opens and closes one selected admission instead of two. Both versions perform two membership reads and publish byte-identical graph and authority receipts. Editing the observed owner manifest causes another admission and rechecks just that owner. SQLite independently verifies the re-observation counts. The repair, inventory, churn and stale-fact suites passed 51 tests with 5,516 assertions. The final targeted comparison passed eight assertions after adding byte-for-byte receipt checks.

The [admission reread benchmark](measure-admission-reread.ts) measured the actual 65,182,992-byte selected memo from the baseline. Its 157 owner questions and 46,858 distinct admission observations took 621–671 ms to reopen and parse even when the owner questions were already known. Reading the existing packed rows and hashing their canonical values took 46–56 ms with the same digest, `cc2b5a11793a61ce6298b66c402cf89997c1cf1d8b9a0a6ecb0cfbbee256ca06`. This measures memo processing. The real source probes and membership hashing remain in the public route. The final repair and journal suite passed 44 tests with 358 assertions.

## Public verification

The optimized public run requested the real `@semio-tech/repo-library-build-graph-rs:test` target with the checkout protected from writes. It received a 2,437 MB graph grant after 236 seconds in the normal queue. The worker completed in 68.63 seconds. Its second inventory reported a retained admission hit in 2.033 seconds with live source checks and hashed membership in 59 ms. It skipped the second memo parse, owner seeding and discovery. It sealed normally with zero repair rounds, and the client verified the reply. The baseline and optimized full-checkout times are not a controlled comparison because the baseline followed live changes.

The proof retained the repeat seal of 20,262,742 bytes with SHA-256 `139bb0c95a3f29511884cdc5108b591922e8d8b06d79c2745df4b2c98912663f`. The independent Python check verified the hash, produced a 526,014-byte projection request, and called the installed Rust worker. The output was again the expected 718 bytes with SHA-256 `874f0581667826fbe8f3c2b728ecad85760d2ecd63a3eea1320ec3076941e272`.

The public repeat reached its 900-second observation limit while waiting for the separate 2,304 MB run grant. It had waited roughly 593 seconds for that grant. The harness cancelled its own client, which exited 130, released its leases, and emitted zero stdout. The earlier full public Rust run completed successfully. [Full-checkout proof](graph-live-observation-memory.md)
