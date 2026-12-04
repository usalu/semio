ready to land: /Users/ueli/semio-wave-sp/1203/U3/stage (gate check pending, train checks)

# U3 land gates judge failures by identity against the live baseline

Findings (from land-H467c/H479b/H481b/L4):
- The baseline machinery already existed, but it excused too little: a test the stage touches and an error in a file the stage touches or in an importer of a changed declaration were NEVER excused, even when live had the identical failure (H481b: the 9 profile-test TS errors sit in importers of a changed declaration, so they were refused as `declarations`).
- Suite-law reds printed "caused by this stage" for whole-tree laws (suite tables oracle): their cached "passed on live" verdict is keyed on the file closure, but the laws read the whole tree, so any peer landing made the cached green stale (R1: "caused by the in-flight live tree, not the stage").
- Gate lines are cut at limits.diagnosticCharacters, which hid the refusal suffix of typecheck rows in the logs.
- "tests: FAILED (0 s)" with tests run: the tests gate is started in parallel at the beginning and awaited after suite-law, so the measured wait was ~0 s although the worker ran for minutes. No test-less run exists. Fixed: the row now carries max(wait, remote seconds).

Changes (stage, 11 files):
- baseline/🟦️.ts: verdict is identity only (names); `touched` verdict and landBaselineTouchedV1 removed; request/split `fresh` files bypass the cache (the gate passes limits.gates.suiteLaw.tests); a test file absent on live gets `unknown` (never run).
- baseline/🔬️typecheck/🟦️.ts: classify/split per (file, code, normalized message) with count; touched/declarations verdicts, landTypecheckDeclarationsChangedV1, importers and changeset inputs removed. Stage passes when it introduces no new diagnostic.
- gates/🟦️.ts: wiring (fresh, no importers), `seconds` kept from the fleet verdict.
- schema: Case/TypecheckCase lose touched/affected, DeclarationCase removed, texts (en/de) removed/added (`unknown.new-file`).
- tests: fixtures regenerated, both Python oracles (independent) updated, new tests for touched-file identity, importer identity, fresh files, absent files.

Proof (boot-U3 overlay of live + stage, repo bun, nice 10, load 50-75):
- bun test baseline tests + typecheck tests: 29 pass 0 fail; retry + fill tests: 10 pass 0 fail.
- landTypecheckV1 on the 6 touched files: passed (19 files, 13 importers).
- Not run: repo land check, whole suites.
Note: stage-caused suite-law reds still refuse (they are real: new test file / suite table drift); U1 fixes those tables.
