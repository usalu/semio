ready to land: TG1 (/Users/ueli/semio-wave-sp/1205/TG1, 7 files, queued first and solo, no `after`, precheck prints OK): the typecheck gate classifies declaration drift against the live baseline like errors, and a suite's test process can no longer put its `bun test` banner into the JSON result.

# TG1 (12/05): why FR1d was refused on live reds, and the banner

## 1. Typecheck gate: what was really missing
- The live baseline already existed (`landTypecheckSplitV1`, stored verdicts, ledger `live-reds.json`). It refused the whole result as "unreadable" (`undefined`, nothing excused) whenever the totals line said `drift > 0`. FR1d's record (B040812) has 15 errors and 2 declaration drifts (`resident/service/host/.d.mts`: `sliceProgressTextKeyV1`, `sliceQuietSinceV1` not declared), so none of the 15 live TS errors was ever excused.
- Fix in the owning module `📒️baseline/🔬️typecheck/🟦️.ts` (no parallel module):
  - `landTypecheckParseV1` reads the drift rows (undeclared, phantom, arity) in en and de, with a `drifts` list next to `rows`.
  - A drift is a diagnostic of its declaration file: code `drift.<kind>`, message made of name/script/counts only (`landTypecheckDriftKnownV1`), no anchor. Same key rule as errors (file, code, anchor or normalized message, never line); a second copy of a drift is new.
  - `landTypecheckSplitV1` judges errors and drifts together. It is unreadable only for a missing totals line, a cut tail, a row count different from the error count or from the drift count. Refused drift rows get the existing bilingual reason text.
  - The live port reads drift rows of the live run per declaration file (`interpret`). The live key of a declaration now includes the digest of its script (drift depends on both files).
  - `landTypecheckNormalizeV1` also removes the checkout roots in the escaped form the compiler prints (`\uD83E...`), so a root with emoji/accents matches.
  - `landTypecheckSplitV1` no longer throws when the overlay is gone (realpath falls back to the path).
- Baseline schema: `Diagnostic.code`/case code accept `drift.(undeclared|phantom|arity)`; new `SplitCase`; text `typecheck.unreadable` (en/de) no longer says drift makes a result unreadable.
- The stage contains the GVF1 parts of this module (`width` cut, `refused` names) because their base is the same code; GVF1 itself is not queued (refused 09:42 by suite-law), so TG1 is based on live and has no `after`. GVF1 must be restaged on top of TG1 for the module and its test (its gate-side changes are untouched).

## 2. Banner in the result JSON
- Root cause: `runProcessTestSuiteV1` ran its function, launcher and type-check children with `runOwnedCommand` without `stdout:"stderr"`; by contract the stdout of such a child is forwarded to the real result stream, also under `--json`. In B040812 the suite-law gate ran suite `route-table-processes` this way and its first `bun test v...` line became line 1 of `land-B040812.out`. The old train script then copied `.out` to the `.json` because the result variable was not honoured yet.
- Fix: `{stdout:"stderr",...}` at the three calls in `🔨️modules/🏃️process/🧪️testing/🗂️suites/🏃️run/🟦️.ts`. With LB1 landed the result file is also written atomically by the command itself and the LB1 train script no longer copies `.out`.

## 3. Proof (one overlay `~/.l-H403/o/3f08/TG1`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, pinned bun 1.4.2 direct, `--timeout 120000`, pinned Python 3.14.4; deleted, no mounts)
- Red before: the new typecheck test file does not load against the old module (no `landTypecheckDriftKnownV1`); the banner test against the old runner fails (stdout carries `bun test v0.0.0 (banner)` before the JSON).
- After: typecheck baseline tests 21/21 (388 expects); banner test passes in the suites test file (new test in an existing, already routed file; no new test file to register).
  - Independent oracle: Python `🐍️.py` (own regexes, en and de) reads the rendered text and gives the same verdicts and pass/unreadable for 9 split cases as the TS rule, among them the recorded FR1d gate (15+2 live-red, passed), one extra drift (only it is new), second copy of a drift, error next to a live drift, German, arity counts, escaped emoji root, drift count mismatch, no totals. Also the escaped-root normalize case.
  - Real replay of the recorded FR1d typecheck output with the real live baseline (live `repo typecheck` of the 10 files, 3600 s budget): `passed: true`, `refused: []`, 10 files live-red (all 15 errors and the `.d.mts` drifts), not unreadable. Under the stock 600 s budget the same replay returned "no verdict (compiler.timeout)" because of host load and refused as unknown, as designed.
  - Stage-restricted type check (gate code, 5 TS files): passed, 16 files (11 importers), 0 errors in them, 582 s.
  - In the suites test file 2 tests fail with and without TG1 (`only one named nested Repo target...`, `every test file of the process module belongs to exactly one suite...`): same failures with the live files, so live reds.
- Precheck: OK.

## Notes and risks
- An `unknown` live verdict (compiler timeout under load) still refuses the stage as "caused"; a host failure should be `unverified`/infrastructure (IN1 style) rather than red. Not changed here (gate contract); follow-up candidate.
- LB1, IN1: no shared files with TG1.

## Files (7)
`🚉️land/📒️baseline/`: `🔬️typecheck/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🔬️typecheck/{🟦️.ts,🔣️.json,🐍️.py}`; `🔨️modules/🏃️process/🧪️testing/🗂️suites/`: `🏃️run/🟦️.ts`, `🧪️tests/🟦️.ts`. Scripts: `T/🧰️scripts/TG1/{replay.ts,tsc.ts}`.
