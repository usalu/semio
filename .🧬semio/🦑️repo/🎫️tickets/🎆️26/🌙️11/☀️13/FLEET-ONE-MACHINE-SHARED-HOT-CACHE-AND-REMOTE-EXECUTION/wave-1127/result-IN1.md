ready to land: IN1 (/Users/ueli/semio-wave-sp/1204/IN1/stage, 15 files, queued last, after BS1,LC1c, precheck prints `IN1 OK`): a Rust gate group that exits without a compile error or a word about the sources is typed inconclusive (never an anonymous red), and a batch run with no failed gate and one unverified gate is infrastructure, not red.

# IN1 (12/05): why B040812 lost an hour and what was already covered

## 1. "source.inventory.imports takes 47 minutes": it does not (covered by SI1d)
- Code: `🏗️build/📥️source/🔏️closure/🏗️compiler/🟦️.ts` line 27 runs the imports projection synchronously inside `capture`; the door heartbeat names the phase STARTED last, and nothing starts a phase after it. SI1 measured the real sinks (disk-recovery collector walk 975 s down to 0.3 s) and made the heartbeat truthful. I did not repeat the 190k-file measurement: SI1d (queued, after JH1b) covers phases, bounded collector walk and the door containment. My log read agrees: the B040812 heartbeat still prints the old text because the sealed door implementation (cf6679bb05c2) predates it.
- New fact from B040812 that SI1/LC1 did not have: both groups ran `repo cargo` concurrently from the LIVE door over `/Users/ueli/.l-H403/o/3f08/warm-1`, which lies outside the door root. SI1d's `rustDoorV1` sends such an overlay to the overlay door, so after SI1d lands this path (and its late "Cargo workspace path escapes repository") is gone.

## 2. Exit 1 without a named crate: the real defect was the verdict, not only the tail
- `rustGateV1` turned every non-zero exit without a parsed compile error into a fault, and `rustVerdictV1` made each fault a failure of crate `(cargo)` with status `failed`. A door stall, a capacity expiry, a SIGKILL, or a refusal of the door all became a red against the stage. In a batch a red run without file names is blamed by guess, which is how B021118/B040812 refused stages that nothing had judged.
- LC1c (tail and snapshot off) and LB1 (exceptions of a run) do not cover this; GVF1 is typecheck-only. No queued stage touches the verdict, so IN1 adds it.
- Fix (wired into `rustGateV1` -> `landRustV1` -> gate row -> `landBatchV1`):
  - `rustFaultKindV1` + policy `gate.sourceFaults` (cargo's own words: manifest, lock file, resolution, build script, `could not compile`, `error[E...]`): such a fault stays `failed` as before. Every other fault is `inconclusive`.
  - A verdict with only inconclusive faults is `unverified`, `reason: "inconclusive"`, `inconclusive: [...]` (schema-first: Verdict gains `inconclusive`). With any real failure the verdict stays `failed` and still lists them.
  - `rustLinesV1` starts with `scope.inconclusive` (en/de, the first cause), no "split the stage" advice. The gate result carries `reason: "inconclusive"`; the land row type, schema enum and `landUnverifiedKeyV1` get `inconclusive` with its own text `gate.inconclusive` (en/de) instead of "host budget expired".
  - `rustPublishOutcomeV1` no longer puts an inconclusive run on the refused board.
  - `landBatchV1`: a run with no failed gate and an unverified one returns the LB1 plan verdict `{passed:false, reason:"infrastructure", cause:"<gate>: <first line>"}`, recorded in `runs[].cause` (this also covers capacity-expired test gates, which used to be blamed red). A failed gate still wins and blames as before.

## 3. Snapshot-bound gate reading live ("138 files changed on live")
- LC1c already switches the snapshot off for the live door (and SI1d keeps overlays outside the door root on the overlay door, whose root does not churn). Nothing to add; IN1 is stacked on both (`after BS1,LC1c`). Open: the overlay door still takes a snapshot of a 190k-file overlay per group; not measured, not changed.

## Proof (one overlay `~/.l-H403/o/3f08/IN1`: cp -cR of framework modules/products + chain of OV1, JH1, SI1, LC1, LB1, GVF1, BS1 trees; nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned python 3.14.4)
- Red before: old `rustVerdictV1` on the recorded B040812 tail gives `failed [(cargo)]`; the new test file fails to load against the old verdict (no `rustFaultKindV1`); the new batch test fails against the BS1 batch (A lands, B is blamed red for an unverified typecheck).
- After: new rust test 5 pass (classification of 11 recorded fault tails equals an independent Python reading; verdict states; gate en/de; land text keys; lines), new batch test 2 pass, rust-change main 26 pass, LB1 infrastructure 7 pass, capacity-not-run 2 pass, land main 76 pass and 2 fail, the same 2 fail with all IN1 files replaced by their bases (overlay artifact of the chain: a new-file case), so not caused by IN1.
- Stage-restricted `tsc` over the 8 TS files: 0 errors in them (1 unrelated: missing `.storybook` file in the clone).
- Not proven: a real hour-long gate. The first real run after landing shows `unverified ... inconclusive` instead of red for a stalled group.
- Overlay deleted (no mounts); live untouched; no sub-agents.

## Files (15)
`🦀️rust-change/`: `🟦️.ts`, `🔣️.json`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json`, `🛡️guard/🟦️.ts`, `🚦️gate/🟦️.ts`, new tests `🧪️tests/🧭️inconclusive/{🟦️.ts,🔣️.json,🐍️oracle.py}`; `🚉️land/`: `🧺️batch/🟦️.ts`, `🔬️gates/🟦️.ts`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json`, `📖️texts/🟦️.ts`, new test `🧺️batch/🧪️tests/🛟️undecided/🟦️.ts`. Bases: BS1 trees for gate, batch, gates, land schema and texts json; live for the rest.

## Notes
- Landing order: after BS1 and LC1c; D1 (held) edits the same gate file region.
- A genuinely broken stage whose cargo output says none of the source words (a crash with no output) now returns "land again later" instead of red; repeated inconclusive runs are the signal to look at the host, not the stage.
