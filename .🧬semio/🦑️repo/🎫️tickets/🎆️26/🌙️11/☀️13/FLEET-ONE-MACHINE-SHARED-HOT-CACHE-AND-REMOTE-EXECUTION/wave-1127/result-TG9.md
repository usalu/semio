# TG9: The Seed Emits The Union Of The Roots Of The Last Landings

Stage: `/Users/ueli/semio-wave-sp/1206/TG9` (queued `TG9 ... TG8`, precheck OK, 9 files, 5 new).

## What changed
- New module `🗒️typecheck-roots` (schema first): a bounded ledger `<live>/.cache/land-typecheck-roots.json`. Schema policy keys: `landings` (N = 20), `maximumRootsPerLanding` (600), `maximumRoots` (4000), `directory`, `file`.
  - `landRootsRecordV1`: sorted unique roots of one landing, empty = no change, a landing with the same roots replaces the older row, only the newest N rows stay.
  - `landRootsUnionV1`: newest landings first until `maximumRoots`, sorted.
  - `landRootsAppendV1`: atomic tmp + rename; a failing disk never fails a landing; a damaged ledger reads as empty.
- Gate (`🔬️gates`): records the roots of every warm landing before its check and hands the union to the seed.
- Seed: `roots` in the setup; the child emits the union roots that still exist (the roots of the landing alone when the ledger names none). Grant, admission, watchdog and abort rules are those of TG8, untouched.

## Proof
- Vectors (6 record cases, 4 union cases with policy overrides) match an independent Python oracle; on-disk ledger bounded and damaged file tolerated; seed test for named roots. 3 + 8 + 4 tests green through `proof-slot.sh`.
