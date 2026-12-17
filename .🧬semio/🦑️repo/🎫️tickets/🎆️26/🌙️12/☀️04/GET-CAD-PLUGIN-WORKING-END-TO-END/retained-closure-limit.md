# Retained compiler closure file-count limit

## Root cause
`CargoCompilationSnapshotPoolV1.snapshot` (native-build/receipt/retention/snapshot) compared `rows.length`, the whole completed closure roster, with `maximumFiles` (16384, `publication/sources/schema` policy). The roster also holds directory and absent probe rows. Those rows own no retained blob and are already bounded by `maximumEntries` (262144) inside `completedCargoClosureRosterV1`.

Hub CAD evidence: provenance read 12997 files (5265 MB distinct). Intermediate lib, rlib and proc-macro artifacts (about 1105 units) own no roster row. That leaves about 12k real file blobs, which fit under the limit. The directory and absent rows pushed the total past 16384.

## Fix
- `retainedCompilerFileCountV1(rows)` counts distinct sha256 of `kind==="file"` rows only. It is bounded by `maximumFiles-2`, which reserves a slot each for the receipt and the index. The reader already requires `index.files.length <= maximumFiles-2`.
- The refusal is typed (`invalid`) and bilingual (`receipt.retained-compiler-closure-file-count-exceeded`, en and de). It names the observed count and the limit. The cumulative blob check in the copy loop uses the same refusal.
- The 16384 policy stays, with about 4k files of headroom over Hub CAD. It is shared with the publication sources, so widening it was not warranted.

## Residual risk (not fixed here)
The copy loop retains every file row (source files and deliverables) under `maximumRetainedCompilationBytes` (1.5 GiB). The provenance read total of 5.27 GB includes about 1100 intermediate artifacts that are not retained, so the retained bytes should fit. This is unverified: the failed run's roster was not persisted. If the next run fails with a bytes bound, narrow retention to custody "retained" rows plus the files that dep-info needs.

## Tests
- New: `native-build/receipt/retention/tests/🧮️file-count/file-count.test.ts` with `🔣️.json` cases and an independent Python oracle `🐍️.py`. 1 pass, 19 expects.
- `🪟️recheck-window/🟦️.ts` already fails before this change. It expects the old English message, but the typed refusal now renders as a key plus values. It is unrelated to this change.
- Promote was not run because PID 85215 is still alive.
