ready to land: /Users/ueli/semio-wave-sp/1207/TH2/a (TH2a, precheck OK, queued at position 2 right after TP1c, dep TP1c)

# TH2: baseline-on-live verdicts are reused while their inputs are unchanged

## What changed (land/📒️baseline, no clock)
- No wall-clock expiry any more: `passedMaximumAgeMs` (24 h), `failedMaximumAgeMs` (30 min) and `typecheckMaximumAgeMs` (6 h) are removed from the schema Policy. A stored verdict is reused iff its key (existing verdict-reuse key: file, import closure, member folder incl. fixtures, toolchain; typecheck: closure fingerprint) equals the live key now. `landBaselineHitV1` is the one reuse rule.
- Suite-law files (`gates.suiteLaw.tests`, already passed as `fresh`) were measured on every run. They are now keyed by the key AND a scope digest (`landBaselineScopeV1`): SHA-256 of the sorted path/content-digest lines of every route table / project.json / platforms json the rule names, the declared extra input (`scopeInputs`: publication catalog), and every `/🧪️tests/*.ts` source of the live checkout (walk without links, hidden and skipped folders). The digest is built by `setup.scope`, wired in `landFleetPortsV1` (⌨️command); no digest means no reuse (as before). Walk cost measured 6.5 s at load 22 (framework only), once per baseline request that names a law file.
- Correctness: reuse only ever replaces the live measurement; the stage-vs-live comparison per file (`landBaselineClassifyV1`, names) is untouched, so a cached red excuses only failing tests that fail on live too. New test proves a cached red refuses a new failing test, and a failing test or crash on a cached-green file. Host-dependent verdicts are `volatile` (all failing tests timed out, a crash without a named test (the TH1 json-schema-traverse case), a workspace-bound failure, a scoped file with no digest): stored for the ledger/`--list`, never reused. Therefore a stale red from a broken dependency cache cannot mask a stage crash after the cache is repaired.
- Rows: schema `Row` gains optional `scope` (Digest) and `volatile` (const true). Typecheck baseline: TTL removed, same key.

## Files (stage TH2a, 10 paths)
📒️baseline: 🟦️.ts, 🧬️schema/🔣️.json, 🔬️typecheck/🟦️.ts, ⌨️command/🟦️.ts (clock port removed); land ⌨️command/🟦️.ts (scope wiring); tests: 🧪️tests/🟦️.ts and 🧺️fill/🟦️.ts (TTL assertions replaced; a crash-without-name file is re-run on the second fill), new 🧪️tests/♻️reuse/{🟦️.ts,🔣️.json,🐍️.py}. gates/batch/texts are NOT touched (TP1c's hunks); the dep on TP1c is declared only for the requested order.

## Proof
- Oracle: `♻️reuse/🐍️.py` (stdlib only) re-implements the reuse rule, the volatility rule and the scope digest by os.walk over a temp tree built from the fixture (symlinks, hidden/skipped folders, noise); TS digest == Python digest, 10 hit rows, 5 volatile rows, 9 digest-move cases.
- Red: `1207/TH2/a0` (new tests only on live code): `Export named 'landBaselineHitV1' not found`.
- Green: `repo capacity run --memory=3584 -- repo stage test .../TH2/a`: 24 files selected, 23 green (reuse 7 pass, baseline 16, fill 6, land tests 78, typecheck baseline 18, retry 7, unverified 7, suite-law 6 ...); extra named run (unanswered-test-file, staged-schema, half-edited-gate, gate-queue) 4 files green. Only red: `⏱️load-timeout/🟦️.ts` 2 fail, IDENTICAL on live (`repo test-file` on live: 3 pass 2 fail; fixture row "no live verdict" expects `failure`, live code returns `load-timeout`): not mine, not touched.
- Precheck (full queue, TH2a at position 2): `TH2a OK`, `TP1c OK`. At the queue tail it reported chain-conflict@GI1k and @FX18h (both stages edit baseline/🟦️.ts); at the head none, because refined merges apply. Note for owners: GI1k and FX18h touch baseline files; their landing after TH2a relies on the refined three-way merge (FX18h edits the crash-measured-once-more path near my `interpret`/volatile hunk: check after landing).

## Expected saving per batch (estimate, not measured on a run)
TH1: baseline-on-live reruns = 10.2 h of 32.9 h test-file seconds over 51 batches = about 720 s per batch (779 runs of only 129 distinct files). With no TTL a file is measured once per live revision of its inputs: reuse of about 75-85 % of those reruns, minus volatile files (timeouts/crashes) and files whose inputs change, so about 540-610 s (9-10 min) of local test-file time per batch; law baselines add about 100 s per batch (suite-law 3.6 h/day, baseline half, reused 1.8 of 2.8 runs per batch) at a cost of a 7-15 s digest walk per run that names a law file. Net about 9-11 min per batch, plus fewer capacity-grant waits. Typecheck: the 6 h age no longer forces a re-run of unchanged files (small).

## Not done
- `repo land baseline` (fill) does not pass `fresh`, so its law rows are unscoped; a gate re-measures a law file once after a fill (harmless).
- Fleet-first `measure` (fix 4 of TH1) untouched; fix 5/6 of TH1 untouched.
