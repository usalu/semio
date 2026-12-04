ready to land: /Users/ueli/semio-wave-sp/1204/GV1/GVF1 (gate check pending (train); queued at head, solo; PN1c and N5d queued after it)

# GV1 - why B160451 refused PN1b and N5c at the typecheck gate

## Root cause (read from `land-B160451.json`, reproduced in overlays)
The "excused live reds still fail" bug was not the cause. `landTypecheckSplitV1` passes a run whose errors are all live reds (existing test, and a new one for several files). Both refusals were real, but invisible:
1. **N5c really adds errors.** Its `offload/🟦️.ts` makes `OffloadSessionV1.breaker` and `.probe` required. Five untouched importer files build sessions without them: `checkout-test/🧪️tests/🟦️.ts` (249, 368), `checkout-test/🧪️tests/🌐️scheduler` (26), `🔮️need-and-wait` (11), `remote-operation/🧪️tests` (215): TS2739, not on live. Overlay run of N5b (`repo stage typecheck`, 2 files): exactly these 5, plus the known live reds.
2. **PN1b is innocent.** Run 1 judged all 5 stages together; the gate lines named `checkout-test/🧪️tests/🟦️.ts`, a file PN1b writes, so `landBlameV1` blamed PN1b and dropped it without a bisect. The cause was N5c's declaration (run 4, N5c alone, shows the same TS2739). Overlay run of PN1b's staged scripts plus the 4 importers: no TS2739; the 8 errors are live reds or untouched drift.
3. **Why the log was silent.** (a) `judgeTypecheck` printed only the excused warnings, never the refused rows. (b) The refused rows were `file(l,c): error ...message [reason]` cut at 400 characters, so the reason suffix was cut off and only the first 20 rows kept. (c) `batch.detail.red` named only gate ids ("failed: typecheck") and no cause.
4. **Blame heuristic bug.** `landBlameV1` tokenised every detail line, including the excused "live tree too" warnings, and blamed a stage when ANY error file was one it staged, even when other errors sat in files no stage wrote (the signature of a declaration changed by another stage).

## GVF1 (land tool, TDD; 7 files, all under 🧰️framework/.../🚉️land)
- `📒️baseline/🔬️typecheck`: refused rows are cut inside the display width (reason always survives); the split result names `refused` files.
- `🔬️gates`: a failed typecheck gate carries `named` (files of the stage's own errors); every refused row and warning is printed to the log; every FAILED gate prints `gate: cause: <first diagnostic line>` or the typed `gate.cause-none` text (en/de).
- `🧺️batch`: `landBlameLinesV1` blames by `named` only when every named file is staged, else the search halves the list; `landCauseV1` puts "first cause: ..." into `batch.detail.red` (en/de).
- Schema: `Gate.named`; texts `gate.cause`, `gate.cause-none`, `batch.detail.red`.
- Tests: 3 new in `📒️baseline/🧪️tests/🔬️typecheck` (cut keeps reason; many live reds pass with no `named`; unreadable result says why) and 2 in `🧪️tests` (blame lines/cause; end-to-end batch: the innocent stage lands, the real cause is refused naming the first error). In the overlay: baseline test file 19/19, the new batch tests pass, the whole batch file 75/76 before I fixed my own off-by-one expectation (re-run of the 2 batch tests green). Not done: red-first run against the old code, and an independent Python oracle (the rule is a two-line predicate, not a table).
- Stage typecheck (`repo stage typecheck GVF1`): passed, 24 files, 0 errors. After that live moved: `gates`, `schema`, `texts` were 3-way merged again by hand (live `too-large` reason kept); only a syntax transpile of the merged files was run, the land gate typechecks them.

## Requeue
- `GVF1` at head, no afters; added to `solo.txt`.
- `PN1b` -> **PN1c** (`/Users/ueli/semio-wave-sp/1204/PN1/stage`, after GVF1): one stale test file merged (stage `checkoutTestPinOrderV1` import kept with live's `fleetCheckoutReplicaV1`), no other change; PN1c was not red.
- `N5c` -> **N5d** (`/Users/ueli/semio-wave-sp/1204/GV1/N5d`, after GVF1): `breaker?:...|undefined; probe?:boolean`, `probing=session.probe===true`; the 3 stale bases 3-way merged onto live (`📜️script.ts` had one hand-resolved hunk: stage `fallbackCause` and spans kept, live `ranMs:number|undefined` kept). Overlay typecheck of the 8 staged scripts plus the 5 importers: 9 errors, all the ledger's live reds, no TS2739.
- `US1b` and `N6` afters: N5c -> N5d. Precheck OK for GVF1, PN1c, N5d, US1b, N6.

## Not proven
- N5d and PN1c tests were not re-run (only typecheck); N5c's tests were proven by RS14. `repo stage` uses the staged content for stale files, not the merge; N5d was merged by hand so it is exact, PN1b's proof ran before its last merge.
- Typecheck errors in `launcher/🟦️.ts` (TS7053 `lock`) of run 1 are another stage's or a peer's live edit, not PN1b or N5c.
