ready to land: /Users/ueli/semio-wave-sp/1203/U3d/stage (queued `U3d ... K1e` at line 1; if GX1b lands first, gates/🟦️.ts moves again and U3d needs one more rebase: both edit `judge`)

# U3d: U3 rebased onto K1e, plus the verdict and line-order fix of the gates (12/03)

## 1. Why "every red excused" still printed FAILED
- Reproduced the B210917 shape (24 nameless crashes that fail on live too, one more that live passes). The pure-excused case already passes with the old verdict expression (`fresh=[]`, `expired=[]`, `bound+excused>0`), so the expression is right. What was wrong is what the gate PRINTS: `judge` built `lines` as `[shown, deferred, warnings (one per excused red), fresh reasons]` and `timed` cuts the row to 20 lines. With 20+ excused warnings the refusals sat behind the cut: the row (and the batch `reason`, joined from the cut row) showed 20 excused lines and `tests: FAILED`. In land-B210917.json, H419r's tests row has exactly 20 lines, all excused, and its refusal names no file.
- Same order in the typecheck split (`warnings` before `refused`).
- A red run with `failures:[]` (command died without any row) returned `passed:false` with NO line at all (the outcome lines were dropped in the failed branch).
## Fix (gates/🟦️.ts, baseline/🔬️typecheck/🟦️.ts, texts)
- `judge`: lines are `[fresh refusals, outcome lines or new text tests.failed-silent when nothing else explains the red, not-verified/expired, deferred, excused warnings]`. `passed` unchanged in meaning (`!silent && fresh=0 && expired=0`), where `silent` is the old `bound+excused===0` case with no reason.
- `landTypecheckSplitV1` returns `[...refused, ...warnings]`.
- New bilingual text `tests.failed-silent` (en/de).
- Tests (in `📒️baseline/🧪️tests/🩹️retry/🟦️.ts`, real `landRunV1` + `landBaselineV1`): 24 live-red crashes pass and each is named in the notices; 23 live-red + 1 refused fails and `detail[0]` is the refusal (before the fix: detail[0] was an excused line, test red); a failed run without rows prints a reason (red before the fix). 3 new tests, 7 pass in the file.

## 2. Rebase of U3
Copy of U3's stage; only `gates/🟦️.ts` had moved (K1e). 3-way merge (base bc27f6…) had the two conflicts you named (retry call: kept U3 `fresh:` + K1e `language,notice`; timed: kept U3 `seconds` max + K1e `staleImplementationOfV1` throw). `bases` updated (gates, texts), `base/` files refreshed.

## 3. Why ~15 live test files fail "without a named test" in ~30 s
One shared cause, owned by SR1 (not duplicated here): every one dies with `failed Stale loaded Source revision reader; restart required` (visible in the TC1b detail lines of land-B210917.json, 15 files). The reader's own-file digest guard throws in any process not inside an implementation pin when a peer edits the reader source while it runs; each test file is its own process, so they all fail within a second. SR1 (result-SR1.md) removes that path for the Source revision reader; its "not done" list names sibling `requireCurrent*` guards (Rust descriptor reader `📥️descriptor/📖️read`, exact Source reader, data load, ...) that still throw the same family of text. Run today on live: staged-schema and limits pass (limits 12 pass); the failure is time-dependent, not a broken import. Ambient env was fine. So these reds come back whenever a peer edits those readers during a gate run, and are excused only because live fails the same way at the same moment.
- Side finding: at ~21:37 live's `🔬️test-file/🔣️.json` briefly declared a `🌎️hub/🗂️suites` table that does not exist; every `repo test-file` run then fails `table.invalid` (my overlay, built in that window, showed it; GX1 got refused by it). Gone since 21:37; not in B210917.

## Proof (overlay boot-U3d at nice 10, deleted; load 30-65)
- baseline tests (4 files) 41 pass + fill test green after refreshing the transient policy: 17 pass over fill, half-edited-gate, suite-law, first-wait-line, capacity-not-run; land tests, gate-queue, grant-wait, health, predicted-wait: 83 pass 0 fail; retry file 7 pass.
- `landTypecheckV1` on the 7 touched ts files: passed (21 files, 14 importers; 9 errors elsewhere not counted).
- Not run: `repo land check`, whole suites.

# U3f (12/03 22:50): restage after U3e refusal
ready to land: /Users/ueli/semio-wave-sp/1203/U3f/stage (queued `U3f ... K1e` at line 1: SR1d was not in the queue file, it is the batch in flight)
- Rebased onto GX1b (gates + texts clean 3-way). `tests.failed-silent` dropped: GX1b's early return with `tests.unexplained` already covers a red run without rows, so the stage no longer touches the texts file; my test now expects the `tests.unexplained` sentence. GX1b's table test encoded "a touched file is never excused", which U3's identity rule removes: its table (rows 5,6) and Python model now expect identity (excused when live fails alike); 5 pass.
- Missing live typecheck verdict, root cause: `landTypecheckLiveKeyV1` returns undefined when the import closure exceeds `maximumClosureFiles` (512, verdict-reuse policy; graph/load is bigger) and the baseline then did not measure such files at all, so they became `unknown` = "caused by this stage". Now new pure rule `landTypecheckMeasureV1` (cached: no; keyed: yes; unkeyed: only if the file exists on live, first `typecheckUncachedMaximumFiles`=16 per request) feeds the one bounded live run; unkeyed verdicts are returned but never stored. Table `measure` in the fixture + schema `MeasureCase` + Python model agree with the TS rule; an integration test with a 520-file chain proves measure-once-per-request, no cache, absent file stays unknown.
- Proof (overlay deleted): baseline tests 43 pass; land tests + GX1 table + suite-law + capacity-not-run 86+5 pass; landTypecheckV1 on the touched files passed (22 files). Needs BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 in a fresh overlay (bun's transpile cache pointed an import at a deleted boot-LP1 overlay).
