ready to land: /Users/ueli/semio-wave-sp/1203/RB1/R7b (queued as `R7b <stage> U1c,U5,K1b`; script fixes (c) are live ticket scripts, no landing)

# RB1: R7b restage, red triage of B174504, honest batch-end

## (a) R7 -> R7b
- Cause of "stale": U5 (R7's base) landed at 17:45; live's four rust-change files (`gate/🟦️.ts`, `🧪️tests/🟦️.ts`, `🔣️.json`, `📖️texts/🔣️.json`) are U5's content. R7's tree is U5 + R7, so a 3-way merge (`git merge-file` on temp copies, base blob from the stage, live, R7's tree) conflicted only where both sides added the same U5 lines. In every conflict and in every clean hunk live's side is a subset of R7's side (checked line by line), so the merged result is byte-identical to R7's tree; only the bases changed.
- Stage `/Users/ueli/semio-wave-sp/1203/RB1/R7b` (real copy, 0 symlinks): tree unchanged, the 4 bases now the live hashes (blobs in `base/`), id `stage-R7b-rust-gate-warm-door-local-closure-and-core-floor` (the old id plus `b` is 65 chars, over the 64 limit).
- Proof at nice 10 in overlay `boot-RB1` (live + R7b, built with landBuildOverlayV1, load 25-30): `rust-change/🧪️tests` + `seed/🧪️tests`: 30 pass, 0 fail, 462 expects (same as R7). No land check, no typecheck rerun (files are identical to the ones typechecked in R7).
- Queue: `R7b .../RB1/R7b U1c,U5,K1b` appended; D1's `after` rewritten `N4,U5,R7` -> `N4,U5,R7b`. WR1 and V1 no longer name R7.

## (b) Reds of B174504 (U3b, H419r)
The land JSON (`land-B174504.json`) already classifies them; I confirmed by running both test files in an overlay that holds live + R7b only (neither U3 nor H419r):
- "this file process receives the envelope of the orchestrator" (`test-file/🧪️tests/🧫️fixtures/📨️envelope`, 4x in the log, the gate lists it "red on the live tree too"): fails the same without either stage (3 fail: this test, `(unnamed)`, and the platforms one). Neither stage touches `test-file`.
- "the platforms of every suite follow its evidence" (`testing/🗂️suites/🖥️platforms`): fails the same without either stage; both stages' suite-law rows say "red on the live tree too, not caused by this stage".
- Only other non-capacity failure, U3b alone: `remote-operation/🧪️tests` "Cannot find module '../🧾️native-source/🎯️selection/🟦️.ts'". Live holds that module (written 18:45 clock time) and the test file changed on live at 19:03, after the overlay `o/3f08/U3` was built at the start of the 98-minute land; the overlay lacked the new module while the gate judged against current live, hence "green on live: caused by this stage". U3 does not touch `remote-operation` (its 11 files are all in `land/📒️baseline`, `land/🔬️gates`). A fresh overlay for U3c has the module.
- Everything else was `NOT RUN (capacity)` (K1b's case).
Verdict: neither stage causes a real red; `U3c` and `H419s` stay queued unchanged (after K1b), no fixed stage needed.

## (c) batch-end.py honesty (`T/🧰️scripts/H403/batch-end.py`, `selftest-batch.py`: `selftest ok`)
- A member left out as `red` whose every failing gate lists only `NOT RUN (capacity)` rows and rows excused as "red on the live tree too, not caused by this stage" (at least one capacity row) goes back to the queue with its original `after`, and the log gets `REQUEUE <id> capacity n/3 ...` instead of `DONE <id> rc=1`. After `CAPACITY_RETRIES` (default 3) requeues it becomes `DONE rc=1 (capacity)`, so a never-granted stage cannot loop forever. Any other failing row (a real red, "failed without a named test", unknown text) keeps `DONE rc=1`.
- A stale member now gets `DONE <id> rc=1 ... (stale) restage needed (rebase N file(s) onto live, update the bases): <last two path segments>` and a line `HH:MM:SS id stage file1,file2` in `T/🗑️generated/H403/stale.txt` for a restager.
- Selftest cases (each a hand-written batch JSON): capacity+live-red requeues; capacity+real red refuses; live-red only refuses; fourth try refuses; retries raised by env requeues; stale names files and writes stale.txt.
- The running runner calls batch-end.py fresh per batch (python3 -I), so the change is active from the next batch without a restart.

## Cleanup
`~/.l/3f08/boot-RB1` deleted, no process left, `T/🗑️generated/RB1` removed. Stage root `/Users/ueli/semio-wave-sp/1203/RB1/` keeps `R7b`, `boot.ts`, `batch-end.py.orig`.
