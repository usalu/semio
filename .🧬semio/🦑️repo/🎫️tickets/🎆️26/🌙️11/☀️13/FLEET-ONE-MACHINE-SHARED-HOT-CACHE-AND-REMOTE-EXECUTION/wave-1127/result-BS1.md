ready to land: BS1 (8 files, queued last as `BS1 /Users/ueli/semio-wave-sp/1204/BS1/stage LB1,GVF1,SI1c`, precheck prints `BS1 OK`): a land batch now keeps one verdict per gate subject (script, test file, crate) keyed by the digest of its inputs, so bisection prefixes judge only subjects whose key changed; a red test blames the one stage whose files lie in its inputs; the `SEMIO_LAND_RESULT` checkpoint lists every reused verdict.

# BS1 (12/05): bisection re-judging reuses verdicts

## 1. Problem (LB1 section 5, B174648)
Runs 2 and 3 of the bisection re-ran all four gates from scratch on each prefix: 16 349 s of 27 250 s gate time (60 %), tests alone 1929 s + 7565 s, typecheck 561 s, Rust 5118 s. Most subjects had inputs identical to run 1.

## 2. Design (extends the owning modules, no parallel mechanism)
- `🚉️land/🧾️verdicts/🟦️.ts` (new): `landVerdictMemoryV1` (batch-scoped memory: `begin`, `find`, `keep`, `used`, `judged`, `summary`), the keys and the plan/settle pairs of the three gates, and the blame rule. Keys come from the existing digests, not new ones:
  - tests (and suite-law files): `verdictReuseKeyV1` of `🔁️verdict-reuse` (file, resolved import closure, member folder with oracles and fixtures, toolchain, envelope). Reds are kept too and replayed as the failure they were (names, detail, bound flag), so the baseline split and the bound-test deferral judge them again like fresh ones.
  - typecheck: `landTypecheckLiveKeyV1` (file, closure, compiler configuration, toolchain) + language + digest of the declarations, `tsconfig`, `package.json` and `bun.lock` the batch writes. Diagnostics are kept per script; an error in an importer is attributed to every checked script its import closure contains (`landClosureV1`) with the importer's own key as witness, so it is replayed only while the importer is unchanged. A run whose rows cannot be read completely or whose importer rows reach no checked script keeps nothing. The merged result carries a recomputed `totals.failed` line, so `landTypecheckSplitV1` (live-red excuse) reads it like a fresh run.
  - Rust: per crate, digest of the crate folder and its mounted source roots, the workspace manifest and `Cargo.lock`, the toolchain files and the keys of its dependency crates (cycle safe), with raised file and byte bounds. `rustGateV1` gets a `verdicts` port: a scoped crate with a kept pass is not planned again (counted as built); crates are kept only when the whole gate was green; family passes are never skipped.
  - Nothing unjudged is kept: expired, not-verified, unverified, aborted runs and unreadable results store no verdict.
  - Baseline live-red verdicts already persist beside the ledger keyed by the same functions (`📒️baseline`); the batch memory adds the batch's own reds. Not changed.
- Wiring (all call sites): `landBatchV1` creates the memory (or takes `ports.verdicts`), calls `begin` per judged run and hands it to `landRunV1` -> `landRunGatesV1` through the new gate port `verdicts`; `landRunGatesV1` plans typecheck, suite-law and tests before starting the fleet requests (the fleet only gets fresh subjects), settles after the run, and the Rust gate gets the crate port. A single landing has no memory and is unchanged.
- Blame: a failed tests gate carries `inputs` (per failing test file the staged files among its key inputs). `landBlameInputsV1` blames a member only when the files of exactly one member lie in the inputs (several members or none: nobody, the search halves as before). Merged with the line blame of GVF1 (`landBlameMergeV1`); gates with `inputs` no longer blame by the test file's own path.
- Schema (closed, first): `Gate.reused`, `Gate.inputs`, `BatchResult.verdicts` (`ran`, `reused`, per gate, per run, every use: gate, subject, key, from, run, passed). Texts en/de: `verdict.reused`, `batch.verdicts`. `runs[]` is unchanged (existing expectations hold).
- Checkpoint: `done()` carries `verdicts`, so every `request.checkpoint` call (after each judged run, the plan, each applied member) and the final result written to `SEMIO_LAND_RESULT` list the reused verdicts. Proven through the real `landBatchCheckpointV1` file read by a Python oracle.

## 3. Stack
`after`: `LB1` (batch, texts, schema; transitively OV1), `GVF1` (gates, batch, texts, schema), `SI1c` (Rust gate). Bases are those stages' tree files (chain bases). Files (8): `🔬️gates`, `🧺️batch`, `🦀️rust-change/🚦️gate`, `📖️texts`, `🧬️schema`, new `🧾️verdicts/🟦️.ts`, `🧾️verdicts/🧪️tests/🟦️.ts`, `🧾️verdicts/🧪️tests/🐍️oracle.py`. The gate and batch files are also edited by GI1e, TY2c, H445A0i, H469c, H448a8, D1 and LC1c; my hunks are small and disjoint (the precheck merges against live and the chain), and any of them landing first is merged three-way like any stale base.

## 4. Proof (overlay `boot-BS1`: OV1 + GVF1 + LB1 + SI1 trees replayed three-way onto live, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, `SEMIO_TEST_PYTHON_BINARY=/usr/bin/python3` because no pinned 3.14 exists on this host; deleted at the end, every copy checked by `realpath` under `~/.l`)
- Red before: with the predecessors only, the new test file cannot load (`landBlameMergeV1` not exported, no memory), and the replay below shows the old counts.
- After: new file 8/8; `🧪️tests` land main 76 pass, 2 fail (`a new file whose live bytes are the staged bytes...` and `landing a stage whose new file is already live...`: both also fail with the predecessors only, untouched code); LB1 infrastructure 7/7; rust-change 24/24.
- Independent Python oracle (`🐍️oracle.py`, no TS code): the test-file key changes exactly with the file, its import closure, its member folder (fixture, new file), not with unrelated files; the crate key changes exactly with the crate folder or a path dependency; the blame rule on 60 seeded random cases; the per-run replay model of ran and reused counts; the checkpoint file read back as JSON. Ajv and the in-repo validator accept the result and reject `reused:-1`.
- Stage-restricted typecheck of the 5 staged `.ts` files: passed, 35 files (30 importers), 1 error elsewhere not counted, 21.7 s.
- Rust gate scenario (real `rustGateV1`, fixture workspace): run 1 checks base, glob, mid, tester, top; run 2 (the same edit plus an unrelated crate) checks only `lone`, 5 reused; changing `base` re-checks all dependents; a red run keeps nothing.

## 5. Replay and measurement (synthetic batches through the real `landBatchV1` and `landRunGatesV1`; real `bun test` per test file; typecheck and Rust ports counting; 7 test files, 6 scripts; load 43-55, so wall time is noisy)
Scenario 1: stages a, b, c (red: its module is `BAD`), d. Scenario 2: stages a, b, c where a+b together fail one test (a bad combination, no single culprit).

| | gate runs | test-file executions | scripts type-checked | wall time (3 runs / 6 runs) |
|---|---|---|---|---|
| scenario 1 before | 4 | 28 | 12 | 8.9, 11.3, 18.8 s (median 11.3) |
| scenario 1 after | 2 | 8 | 4 | 5.4, 5.7, 6.7 s (median 5.7) |
| scenario 2 before | 4 | 28 | 8 | 6.6 to 14.2 s (median 10.7) |
| scenario 2 after | 4 | 10 | 3 | 6.7 to 25.9 s (median 11.0) |

- Scenario 1: the red test's inputs hold the files of exactly one stage, so run 1 blames c, run 2 is the final green run and judges 1 of 11 subjects. Two runs instead of four.
- Scenario 2: the search still needs four runs (nobody can be blamed), but runs 2 to 4 judge 3, 0 and 0 subjects; the third and fourth run are pure replay (9 reused each).
- Wall time does not show the saving in scenario 2 because a synthetic test file costs about 0.2 s and a gate run is dominated by the overlay build; the executions are the measure. In B174648 a test file cost 82 s on average (16 090 s over 196 file runs), so the 18 executions saved here would be 25 min at that price. Projection, not measured: runs 2 and 3 of B174648 (9494 s of tests, 561 s of typecheck) shrink to the files whose closures changed between prefixes; Rust shrinks to the crates whose keys changed.
- Not measured: a real hour-long batch. The first real batch after landing logs `Gate run N: R verdict(s) taken over...` and `<gate>: K of T subject(s) took over a verdict...`.

## 6. Risks and limits
- A test whose member folder exceeds 512 files or 32 MB (`🔁️verdict-reuse` bounds) has no key and is always judged; same for a typecheck closure over 512 files.
- Typecheck keys do not see ambient inputs other than declarations, `tsconfig*`, `package.json` and `bun.lock` written by the batch; a file outside the closure that changes types globally and is not staged is not a batch effect.
- Rust counts a reuse when `has` answers true, also for a crate whose family pass still runs (the family check is never skipped; only the count is generous).
- The memory lives in the batch process; after a crash the checkpoint lists what was reused but a restarted batch starts with an empty memory (restoring it needs the stored verdict payloads, not only the keys).
- LB1's `train/batch-end.py` is unchanged; it ignores the new `verdicts` field.
