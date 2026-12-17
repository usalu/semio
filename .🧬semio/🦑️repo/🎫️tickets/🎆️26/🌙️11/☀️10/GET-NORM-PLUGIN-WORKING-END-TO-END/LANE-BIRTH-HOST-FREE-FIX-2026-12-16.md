# Lane birth refused `host-free` forever: fit-down and bounded wait (2026-12-16)

## Symptom and root cause
`[repo cargo] no room for the image of the new lane pXXXX yet (host-free); waiting N s` forever with 0 rustc running (twice, hours of stalled release builds). Measured on a 228 GiB volume with 32.4 GiB free: `nativeImageShardCapacityV1` demanded `want = need x (1 + headroom 100%) = 16 GiB` for the rust lane root (need 8 GiB) but the room was `hostFree - hostFloor = 32.44 - 22.83 = 9.66 GiB`, so it refused `host-free` although room >= need (the image is sparse: capacity costs nothing until written). `laneBirthVerdictV1` then waited for a refused birth without bound, and the disk warden's reclaims were futile (nothing reclaimable), so nothing ever changed.

## Fix 1: the shard fits down (schema-first, pure)
`nativeImageShardCapacityV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts`) now compares every ceiling (cap, host room beyond the floor, budget room, commitment room) with the working set of the key (need, aligned, never below the protocol minimum) instead of need plus headroom. The shard is born at `min(cap, room, budget, commitment)`; it refuses (`cap`, `host-free`, `budget`, `commitment`) only when a ceiling is below the working set. The image grows later through the existing grow path (`nativeImageShardGrowTargetV1`). The `headroomPercent` parameter left the signature (headroom still sizes the wanted capacity elsewhere). Docstring updated.

Vectors (language-agnostic): `.../🧩️shard/🧪️tests/📏️volume/capacity.json` (11 rows: repro fit-down 8 GiB need / 10 GiB room, cap, exact need, host-free refusal, cap refusal, rule maximum, budget fit-down and refusal, commitment fit-down and refusal, protocol minimum). `capacity.test.ts` checks the derived cap and floor against the real functions, the TypeScript result against the vectors and an independent SQL computation (bun:sqlite).

## Fix 2: bounded wait, targeted reclaim, actionable failure
- Policy (schema-first): `hostFreeWaitMilliseconds` = 600000 in `🏊️pool/📍️placement/🔣️.json` and its schema.
- `laneBirthVerdictV1` gains `detail` and `reclaimed` inputs and the verdict `reclaim`: a fresh lane refused for `host-free` waits below the bound, asks for one reclaim at the bound, and fails when still refused after it. Refusals for other reasons (`commitment`, `budget`) still wait (their room returns when running builds end); an image that errored still fails after `birthWaitMilliseconds`. New pure `laneHostFreeDeficitBytesV1` = need + host keep - free. Vectors in `📍️placement/🧪️tests/🧫️fixtures/🔣️.json` (`verdict`, `deficit`), Python oracle extended.
- New module `🏊️pool/🆘️host-free/🟦️.ts`: `hostFreeReliefPortV1` runs `repo cache gc --reclaim=<deficit bytes> --json --language=en` (same ledger collector as the derived-area reclaim: LRU first, never held units, cancellable), `summarizeHostFreeReliefV1` sums the freed bytes and ranks the three biggest consumers, `hostFreeShortTextV1` renders the refusal. Tests with vectors plus an SQL oracle in `🆘️host-free/🧪️tests/`.
- `acquirePooledLaneV1` (`🏊️pool/🟦️.ts`): on `reclaim` it reports `poolBirthReclaiming`, runs the port (option `relieve`, replaceable in tests; a failing gc counts as freed 0), retries the image once; born -> proceeds, still short -> `ENOSPC` error `poolBirthShort`, bilingual en / de, naming the deficit in GiB, what the reclaim freed, the biggest consumers and the command to free more. Messages in `unit-cache/🧬️schema/🔣️.json` (`poolBirthReclaiming`, `poolBirthShort`, `poolBirthNoConsumers`).
- Tests in `🏊️pool/🧪️tests/⏳️birth-wait/🟦️.ts`: still-short path (deficit 5.0 GiB, consumer named, both languages, one reclaim call) and room-returns path (born). The two old assertions "a refused birth never fails after hours" were replaced by the bounded contract.

## Also fixed
`converse` in `unit-cache/🧹️gc/🦀️native/🟦️.ts` was imported by the derived-area reclaim but not exported (every importer failed to load with `Export named 'converse' not found`); it is exported now.

## Not done
No live end-to-end run (release run in progress, no cargo builds started). The reclaim is a plain `repo cache gc --reclaim` without `--area`; if the collector refuses an arealess request on some machine the port counts it as freed 0 and the failure message still names the deficit.

## Also changed: the older shard corpus
`.../🧩️shard/🧪️tests/🐍️.py` (independent oracle) now uses the aligned working set instead of need plus headroom for the cap, host-free and budget refusals, and `🔣️.json` gained one capacity row (need 8 GiB, 42 GiB free on a 400 GB volume -> 10 GiB fit-down).

## Test results (`repo test-file`)
Passed: `capacity.test.ts` (new), shard pure tests (31 tests incl. oracle; run from a temporary copy with the two real-`hdiutil` tests skipped), placement tests (12), `🆘️host-free` tests (3), `birth-wait` (6, 2 new), pool-model, admission, claims, fit, flavour-need, restart-hold, sessions, lane-reaping, product-retention, host-room, enforcement `🧩️shards`.
Not passing, not caused by this change: the two real-`hdiutil` shard tests in `.../🧩️shard/🧪️tests/🟦️.ts` ran into the 300 s budget on this loaded machine (420 s, killed); `🏊️pool/🧪️tests/💾️disk-admission/🟦️.ts` imports `laneDemandBytesV1`, which exists nowhere in the tree; `🔐️pool-claims/📥️worker/🟦️.ts` is a worker helper that is not a test.
