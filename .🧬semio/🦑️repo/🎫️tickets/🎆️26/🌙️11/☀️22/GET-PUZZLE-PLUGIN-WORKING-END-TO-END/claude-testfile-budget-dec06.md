# Test-file Original budget and machine-state shared prefixes (Dec 06)

## Task 1: finite Original for test-file children
Cause confirmed: `repo test-file` built its Original with `maximumElapsedMilliseconds: orchestratorBudgetMs()` (0, unbounded), so `launch` in the genuine-birth path refused ("Finite genuine test budget required").

Fix (schema first):
- `🧰️framework/🔨️modules/🏃️process/⏱️budget/🧬️schema/🔣️.json`: added `TestFileOriginalBudget` (derivation `timeout-plus-slack`, minimum timeout 1) and `TestFileOriginalCase`.
- `.../⏱️budget/🟦️.ts`: new `testFileOriginalBudgetMs(timeoutMs, slackMs, env)`. A declared finite `SEMIO_ORCHESTRATOR_BUDGET_MS` is never extended; otherwise the budget is per-file timeout + elapsed slack; a timeout below 1 or a malformed value is refused.
- `.../📦️packages/🟦️typescript/⏱️budget/🟦️.ts`: re-exports it.
- `.../⏱️budget/🧪️tests/🧫️fixtures/🔣️.json`: `testFileOriginals` corpus (6 cases, language-agnostic).
- `.../⏱️budget/🧪️tests/🟦️.ts`: new test validates the corpus against the schema and compares with an independent SQL model.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts`: Original now uses `testFileOriginalBudgetMs(totalMs, rules.elapsedSlackMs)` (same deadline as the guard timer). `launch` is unchanged.

Results:
- execution-budget test file: 9 pass, 0 fail (includes the new law test).
- cpu-profile test file (`🏗️build/⏱️profile/📊️cpu/🧪️tests/🟦️.ts`): still 4 pass, 2 fail with the OLD error. The run uses the sealed implementation snapshot, which does not contain my edit ("The live tree has 76 change(s) that are not promoted"). I tried `SEMIO_REPO_SEAL=promote` and the permission classifier denied it, so I did not promote. After a landing or promotion, rerun `repo capacity run --memory=1500 -- repo test-file -- <cpu test>`; I expect both tests to pass (Original is now finite = 120 s timeout budget + slack), but this is UNVERIFIED.

## Task 2: machine-state shared prefixes `[".cache/b/l", ".cache/b/c"]`
- TS `🏠️machine-state/🟦️.ts` (`machineSharedRootV1`) reads `P.shared.prefixes` from the schema: matches.
- Rust `🏠️machine-state/🦀️.rs` (`shared_root`) reads `SCHEMA...["shared"]["prefixes"]`: matches.
- Go test mirror `🚀️launcher/🧪️tests/🏠️machine-state/🐹️.go` only checks `moved`, not `shared`: no mismatch.
- The other Rust files that mention `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` only scrub or forward it; none hardcodes the prefixes.
- Gap fixed: fixture `🧪️tests/🧫️fixtures/shared.json` had no `.cache/b/c` rows. Added 3 (below, at, sibling `cx`), which both the TS and Rust vector tests consume.
- Results: TS machine-state test file 14 pass, 0 fail. Rust vector test not run (no cargo builds allowed).

Logs: `$T/🗑️generated/{budget,cpu,machine}-dec06.log`.
