# APFS host commitment faults (g1-m11-120 and 170 siblings, g1-m11-181, g1-m18-232, g1-m12-815, g1-m07-195, g1-m12-40)

## Cause
- Ledger: per account and APFS container, `~/.semio-host-commitments/<containerUuid>.json` (events `reserved`, `bound`, `released`), written by `withDarwinHostCommitmentV1` (`💾️storage/🍎️host/🧮️commitment/🟦️.ts`), charged by `requireHostCommitmentRoomV1` (`🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts`).
- Held commitments: `reserved` rows without `bound` keep their charge (4 GiB growth reserve each). Nothing in the tree ever wrote `released`, so a birth that died between reservation and binding (dead process, failed attach, a lane layout that moved to another target) charged the host for ever: the logs show held 4 GiB and 12 GiB (1 to 3 stale rows) against 30 to 38 GB free and a 24.5 GB floor (8 percent of 233 GB), i.e. refusals with room to spare. Old workers also charged bound images (fixed in the tree before, projection charges unbound rows only).
- Sizing: a birth had to find its whole 4 GiB reserve above the floor, however little the sparse image holds at birth.

## Change
- `♻️abandoned.ts` (new, same folder): `reapAbandonedHostCommitmentsV1` releases (`released`, backing null) every unbound row whose per-target liveness lease (`<ledger>:target:<digest>`, held by the birth for its whole body) can be taken without waiting; the own target is retired when it asks for another amount (the old retry path threw "Original unbound host commitment required for retry"). Bound rows are never touched. `withDarwinHostCommitmentV1` runs it under the ledger lease before admission, so reclaim is automatic and liveness-bound; no schema change (old journals stay readable).
- `hostCommitmentNeededBytesV1`: admission needs only min(request, 1 GiB alignment unit) above the floor and the unbound holds (the plan shrinks to the room instead of demanding the full reserve); below that room the refusal stays exact (`insufficient-free-after-floor` or `held-commitments`).

## Tests
- `🍎️host/🧮️commitment/🧪️tests/♻️abandoned.test.ts` + `♻️abandoned.json`: real lease and journal in a temp dir, dead, live, bound and own rows against a SQLite model, idempotence, own resize.
- `🌍️host-ledger/🧪️tests/capacity-diagnostic.{json,test.ts}`: shrunk admission with SQLite oracle (new rows `shrinks-to-room`, `no-room-above-floor`).
- Run: abandoned 1/1; ledger and commitment suites 9 pass (before the test fixture fix; abandoned re-run green).

## Other blockers
- g1-m12-815 (rust envelope vs total budget): old snapshot; current tree consistent (see `worker-storage-faults.md` section 3). Resolved.
- g1-m07-195 / g1-m04 (directory partition capacity exceeded, c420ba58): read custody in `reclaim` mode (see `worker-storage-faults.md` section 2). Duplicate of g1-m07-98.
- g1-m12-386 (rust image 24640 MiB, 11 GB free): host-capacity representative, unchanged (`leaked-image-reclamation.md`).
- g1-m12-40 (Exact dedicated funded compiler geometry required): compiler lane layout work (`📍️layout`, `🔗️mount/✅️funded.ts`) of another agent; left open.

## Follow-up 1: the rust cache image is optional capacity (g1-m12-386)
- Policy `partitions.rust`: `needBytes` (24 GiB) replaced by `minimumBytes` (8 GiB per platform, schema-declared); the size is `hostSharePercent` (40) of the free bytes above the host floor, aligned down to MiB, never above the declaration (`hostSharePlanV1`, TS; `host_share_plan`, Rust twin; `🐍️plan.py` oracle with `📄️plan-oracle.json` vectors; SQLite-free pure arithmetic, TS and Rust read the same vectors).
- A host whose share is below the minimum is `degraded`: `requireRepositoryPartitionFitsHostV1` throws the typed bilingual `ImageDegradedErrorV1` (code `image-degraded`) for the rust partition only (siblings are not blocked by it), instead of `ImageDoesNotFitHostErrorV1`. The budget and strict-storage capacity of an unborn degraded partition is the minimum, so the envelope stays consistent.
- Tests: `📦️budget/🧪️tests/host-fit.*` (oracle recomputes share, floor and degradation per host), `host-share.*`, `📐️elastic/🧪️tests/plan.test.ts`; TS 5 pass (budget) and 13 pass (commitment, plan); Rust twin `oracle::the_cache_image_plan_matches_the_independent_python_oracle` passes. The older `the_oracle_cases_of_the_typescript_module_hold` fails on a stale read of `elastic.products` in the policy (absent since before this change), not touched.
- NOT done: the consumer of the degraded signal. `🏗️compiler/🟦️.ts` still opens the rust partition and propagates `ImageDegradedErrorV1`; routing it into the unbacked native lane belongs to the native-fallback / cargo lane owner (their files, not touched), so g1-m12-386 stays open until that route exists.

## Follow-up 2: leftover compiler parent (g1-m18-232)
- `withDarwinHostCommitmentV1` takes an optional `leftover` retirement, called while holding the per-target resource (proof that the birth is dead) before the fresh-target requirement; `🏪️parent.ts` passes `retireUnpublishedCompilerParentV1`: an empty directory is removed, an anchor-less one is quarantined and removed through the identity-checked payload removal while unused; a directory holding an image or receipt is kept (only its image owner may retire it).
- Tests: commitment harness row `retired-leftover`, `🧪️tests/leftover.test.ts` (+ `leftover.json`, SQLite model). Typecheck of all touched files: clean.
- No Rust or Python twin exists for the commitment ledger (no `.rs` below `native-build/💾️storage/🍎️`); the SQLite models are the independent oracle.

## Not verified
- No worker run; the reaper reaches workers with the next promotion. Not run: `repo typecheck`.
