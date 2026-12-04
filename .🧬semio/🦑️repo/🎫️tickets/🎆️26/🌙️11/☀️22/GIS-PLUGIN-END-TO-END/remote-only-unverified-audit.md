# Remote-only unverified result — 2026-12-04

Actual GIS Value and Terrain remote logs each reported top-level passed despite one skipped file, zero passed tests and an unverified managed rust tool. The test-file runner accepted every structured remote ran reply as a completed verdict and copied its skipped row into an aggregate whose normal semantics permit optional skips.

A concurrent peer repair is retained in 🔬️test-file/🏃️run/🟦️.ts: remote-only turns skipped, not-run and unverified passed worker rows into failures with the worker identity and reason, and adds a failure for any selected suite missing a receipt. A real remote failure stays a failure. Nonstrict behavior remains unchanged, including optional skipped rows and existing local fallback on refused remote offers. My overlapping normalization and redundant fixture/tests were removed to avoid changing that behavior or duplicating the peer laws.

The peer language-neutral receipt vectors include verified, skipped, not-run, missing, unverified-passed and optional nonstrict skip. The focused Bun/SQLite oracle and CLI skip-refusal test passed 2/2 (22 assertions); the CLI result explicitly includes the worker and unmet-tool reason. The previously captured pre-concurrent suite passed 24/24 but is not a result on the final source. A later full-suite attempt was stopped after a test failed to progress under current host contention; the final focused verification did not launch local native/fleet work.

Final source SHA-256: runner fca5c14c0242f94b3d464f387ed58fb4e9ff3f1586049cf9dccb3b7951371cca; remote tests 48e472965c5d96001902825ef3e6d692dc45bad5422afafd365e8dfe794a943a; receipt fixture d7e947e5024701d4a9d8397233d2520859b3f8b1f9018a68de30bed95e4e5593.
