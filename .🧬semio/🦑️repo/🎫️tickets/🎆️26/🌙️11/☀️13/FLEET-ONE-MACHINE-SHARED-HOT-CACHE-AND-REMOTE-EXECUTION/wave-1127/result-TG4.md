ready to land: TG4 (/Users/ueli/semio-wave-sp/1205/TG4, 9 files, queue line 4, after TG2b; precheck prints `TG4 OK`): the test gate runs the live baseline in the placement of the stage run, and a test that is red with the stage and green on live is repeated on both sides before it is `caused`.

# TG4 (12/05): the gate must not call a flaky test "caused by this stage"

## 1. Root causes (read from the code, TG2b tree)
- **Different environment.** The stage side ran the tests locally in the overlay (`landTestsV1`, state = live `.cache`). The live baseline (`landBaselineV1.measure`) asked an idle fleet worker first (`remote` with no delta, the plain checkout test of the live replica) and ran locally only as a fallback. A test that needs the repository compiler store (caller-birth: `Cannot destructure property 'host'`) is green on a worker replica and red in an overlay, so the baseline said "green on live: caused by this stage" for a test that is red on live too (TG3: 6 of 6 red on live under direct bun). The same placement difference explains Bazel and remote-operation.
- **One sample each side.** Red with the stage + green once on live = `caused`; TG3 measured Bazel red 2 of 3 and remote-operation 1 of 3 on live.
- **Cached verdicts mixed placements.** A fleet-run green verdict answered a local question for a whole day (`passedMaximumAgeMs`).

## 2. Fix (extends `📒️baseline`, no parallel module)
- **Same placement.** `LandBaselineRequestV1.placement` (`fleet|local`). The gate passes `outcome.ran?.kind ?? "local"` of the stage run; `local` never asks a worker. Stored rows carry `placement`; a row answers only a request of its own placement (no placement asked = any: the `fill` command). Schema `Row.placement` (required), `Placement`.
- **Flake-aware verdict** (`🎲️flake/🟦️.ts`, pure): per test, `live-red` as soon as live was red once; `caused` only with >= 2 runs each side, stage red every time and live green every time; else `unverified` (too few runs, or a stage red only sometimes). Rounds repeat both sides (stage via `ports.tests` on the overlay, live via the baseline port with `fresh`), at most `flakeRuns` 3 per side, and a round is affordable only while the average cost of the rounds so far fits the rest of `flakeBudgetMilliseconds` (1800 s; the first round needs a budget > 0). All numbers in the baseline schema Policy.
- **Gate row.** caused -> gate `failed`/`caused` + suffix "confirmed by repeating ..."; live-red (flaky) -> counts in the bilingual warning `flake.live-red`, file goes to `preexisting`, gate passes with verdict `live-red`; unverified -> gate `unverified`, cause `baseline`, `refusal: infrastructure`: the train requeues without a restage (TG2 path), the line says "this is not a verdict on the change".
- **History in the live-red ledger.** `Ledger.flaky[]` (`Flake`: file, key, name, summed stage/live runs and reds, since, checkedAt). `landBaselineFlakyRecordV1` writes it (key of the file on live, 7 days, 4096 rows, missing files skipped), `landBaselineFlakyKnownV1` reads it: a test the history knows red on live is classified `live-red` ("known flaky") with no repeat. Both ledger writers (`landBaselineLedgerV1`, `landTypecheckLedgerV1`) now keep `flaky`.

## 3. Before / after (`T/🧰️scripts/TG4/simulate.ts`: real `landRunV1` + `landBaselineV1`, one run per sequence; TG2b tree vs TG4 tree)
| stage / live | before (TG2b) | after (TG4) |
|---|---|---|
| RRR / GGG | failed, caused, 1+1 runs | failed, caused, refusal caused, 3+3 runs |
| RRG / GRG | failed, **caused**, 1+1 runs | checked, gate passed, verdict live-red, 2+2 runs |
| RGG / GGG | failed, **caused**, 1+1 runs | gate unverified (cause baseline), refusal infrastructure, 3+3 runs |
| RGG / GRG | failed, **caused**, 1+1 runs | checked, live-red, 2+2 runs |

## 4. Proof (one overlay `~/.l-H403/o/3f08/TG4` = APFS clone of live `🧰️framework` + TG1b + TG2b trees + TG4; nice 15 via `proof-slot.sh`, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned Python 3.14.4; deleted, no mounts)
- New test `📒️baseline/🧪️tests/🎲️flake/` (10 tests): language-agnostic table `🔣️.json` (13 flake sequences incl. RRR/GGG caused, RRG/GRG live-red, budget and missing-run cases; 3 placement; 6 history) validated by the schema under Ajv with mutations; independent Python `🐍️.py` (own model of the rounds, budget and history) agrees with the hand-written table and with the TS split driver on verdict, observed counts and number of repeats; en/de counts; known-flaky without repeat; history add-up/forget/survive both writers; placement lookup and "local never asks a worker"; whole-landing runs RRR/GGG, RRG/GRG, RGG/GGG in both languages. 10/10.
- Existing: baseline tests 16/16, unverified 7/7, retry 7/7, load-timeout 4/4, fill 6/6, typecheck baseline 18/18, unanswered-test-file 5/5 (only the fixture `Row` got `placement`).
- Stage-restricted tsc (6 TS files, 28 files, 22 importers): passed, 0 errors (a first run found one `string|null` in my test, fixed).
- Precheck: `TG4 OK`, `TG2b OK`, `TG1b OK`.

## 5. Notes and risks
- A local baseline costs a run on the live tree per red file (no reuse of the fleet-run verdicts of `repo land fill`); a fleet-placed stage run still uses a worker.
- The repeat adds up to two extra runs of each red file per side (bounded by the 1800 s budget; typical files take seconds). A stage that is red only sometimes while live is green stays `unverified` (retried up to 6 times by the train, then reported not at fault) rather than caused.
- Stage-side crashes without a named test and file-level timeouts keep their existing retry path (`flaky`, `load-timeout`); the flake step covers named failing tests.
- `repeat` is optional on `landBaselineSplitV1` (the unit tests of the old split call it without); the only production call (the tests gate) always passes it.
- Not done: the caller-birth test remains red in overlays on its own faults (compiler store); it is now `live-red` on a local live run, not "caused".

## Files (9)
`🚉️land/📒️baseline/`: `🟦️.ts`, `🧬️schema/🔣️.json`, `🔬️typecheck/🟦️.ts`, new `🎲️flake/🟦️.ts`; `🔬️gates/🟦️.ts`; tests: `📒️baseline/🧪️tests/🟦️.ts`, new `📒️baseline/🧪️tests/🎲️flake/{🟦️.ts,🔣️.json,🐍️.py}`. Scripts: `T/🧰️scripts/TG4/*`.
