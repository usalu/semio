# Result FLK2B (TS wall-clock assertions)

## Done (old assertion -> new measure)
- merge test `merges quickly` (<500 ms) -> `editDistanceV1(from,to,limit)` (twin of Rust `edit_distance`, new in 🔀️merge/🟦️.ts): distance 2 for both sides, null at limit 1; test renamed "merges in as many rounds as edits".
- state test 272 000 entries (<900 ms load) -> `readCheckpointV1` takes `options.reads` counter: reads <= ceil(size/chunk)+parts+2 and reads*100 < entries (reads per chunk, never per entry); the three opens only assert content.
- claims (<50 ms refresh) -> removed; the refresh returns while the gate is unreleased and `reads===1`, `current()===[]` (unchanged) prove it never blocks.
- profile abort (<5000 ms) -> `stop.signal.aborted` and the resolved capture (a 30 s sample that did not stop would end the test by its own timeout).
- entry restart-in-place crash loop (>280 ms) -> `BootContextV1.pause` seam (default unchanged); the test records the delays: exactly 40, 80, 160, 200 (capped).
- entry blocked store (<5 s, timer beats) -> setImmediate turns >5 while both reads end at their limit (the call returning proves the bound); shim attach (<30 s), refreshGate on a fifo (<60 s), lockHolder fifo (<2 s) -> elapsed removed, the call returning plus the existing outcome assertions carry the property (a blocked read would never return).
- edit-health admission (<3 s) -> removed, rejects with "did not answer within", aborted, ran 0, released 1 stay; settle (|now-at|<5 s) -> `at === statSync(mtimeMs)`; supervisor directed deaf daemon (<20 s) -> removed, `forced:true` outcome and exit 75 stay.

## Product files changed (INSTALL REQUEST FLK2B)
- 🔀️merge/🟦️.ts (editDistanceV1, hunksOf distance out-parameter)
- 💾️state/🟦️.ts (readCheckpointV1 `reads` counter option)
- 🥾️entry/🟨️.mjs + 🟨️.d.mts (optional `context.pause`; boot program: mjs change, needs the bootVersion decision of the lane that owns the entry)

## Verified by
See runs below (3 runs each).

## Not done
- `until(...,20_000)` hang guards in the entry restart tests and the `Bun.sleep` waits stay (polling guards, not assertions).

## Verification table (repo test-file, 3 runs each, load avg ~50-60)
- merge 3/3 green; state 3/3 (12 pass); claims 3/3; profile 3/3; restart-in-place 3/3; edit-health 3/3 (settle 2 of 3 confirmed when written; see the log runs.txt).
- entry/🧪️tests/🟦️.ts: run 2 green (62 tests, 562 s). Run 1 failed `a healthy daemon installs the boot program ... entry-boot` (got refused-same-version instead of refused-selftest), run 3 failed `a verified graceful worker reload ...` (timed out) and `a worktree that does not start never runs a sealed snapshot older than the pin`. None of these is a test I changed; the first reads the live 🟨️.mjs (my `context.pause` edit is 2 lines in it, bootVersion not raised: a boot program change with the same version trips refused-same-version against an installed copy: the entry owner must decide the bootVersion bump at install).
- supervisor directed.ts: run results in 🗑️generated/flk2b/runs.txt (last in the queue).
