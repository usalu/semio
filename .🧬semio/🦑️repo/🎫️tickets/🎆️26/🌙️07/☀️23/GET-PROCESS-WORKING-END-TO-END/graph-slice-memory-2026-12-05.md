# Graph slice read memory, 2026-12-05 (partial: measurement still queued)

## Status
- Real measurement NOT done: `repo run @semio-tech/process-js:test --dry-run` (script `graph-slice-measure.sh`, output in `🗑️generated/graph-slice-memory/`) waited over 37 min for a 6104 MB `graph-plan` grant behind 4 other graph-plan requests (the queue itself is the defect under study). The slice-heap diagnostic is armed through `slice-heap.json` (2200 MB) in the machine directory of the repo tools; the summary lands in the folder above when the read is admitted.
- No structural memory cut was made (no evidence yet for the dominant consumer).

## Evidence from earlier host logs (not new measurements)
- Heap census at 4.0 to 5.1 GB resident: managed 2.3 to 2.9 GB, external 1.7 to 2.2 GB, 11.9 to 16.8 M objects; strings 4.7 to 7.9 M, Object 2.5 to 3.6 M, Array 1.8 to 2.1 M, WeakRef 0.7 to 0.9 M, Function/JSLexicalEnvironment about 0.57 M each, SparseArrayValueMap about 0.27 M.
- Heap grows linearly with owners inferred (about 4.0 GB at 100 owners, 6.4 GB at 520); heavy owners (framework-os-dev 287k rows, dsl-derive-rs 227k, s-dev-composition 216k) are inferred in the parent.
- Packed typed-array rows, string sharing and owner-facts page files already exist; what remains resident until the seal are `captured.observations` and per-owner rows (see `graph-plan-pinning.md`, part 3).

## Change made: the learned booking adapts downward
- `🗓️scheduler/📈️learn/🟦️.ts`: `HOST_SLICE_RECENT_SAMPLES_V1=3`, `recentSlicePeakV1`; `learnedHostSlicePeakV1` caps the booking at the highest of the newest 3 recorded peaks (unscoped: plus the estimate margin). Before, a drop needed about 15 newer runs to move the p95/p90 of the 16-sample window.
- Test: `📈️learn/🧪️tests/🟦️.ts` "a measured drop reaches the booking after three loads ..." (8 of 8 pass).

## Next
Read the heap summary from `🗑️generated/graph-slice-memory/` once admitted, name the retainers, then move the dominant resident rows into the packed store / page files.
