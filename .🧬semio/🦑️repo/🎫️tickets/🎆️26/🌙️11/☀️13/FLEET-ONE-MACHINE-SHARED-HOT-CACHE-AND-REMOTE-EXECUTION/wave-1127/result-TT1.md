ready to land: /Users/ueli/semio-wave-sp/1203/TT1/stage (id TT1, after N4b)

# TT1: per-test timeout of Bun test files, scaled by host load

Finding: the suite and plain routes already pass bun --timeout = stretched file budget (land logs show 58728 ms, 60000 ms, 300000 ms timeouts, never 5000 ms). The unscaled 5 s default hit only (a) the provided-file route (cargo-preparation-storage, runtimeTestArgumentsV1 without timeout) and (b) hand-run plain bun test proofs. Vitest already gets --testTimeout from its stretched budget.

Change (stacked on N4b's runner file; 3-way bases recorded against live):
- Policy JSON test-file: perTest.baseMs 60000, schema-first (closed Policy schema).
- testFilePerTestTimeoutV1: stretchedBudgetV1(base) (same factor and ceilings as the file budget), raised to the funded run budget, so it never shortens; processTestSuiteTestTimeoutV1 (suites) caps at the Bun selection ceiling; runProcessTestSuiteV1 takes perTestMilliseconds; re-export added in the packages entry.
- Provider route now passes --timeout (testFileProvidedArgumentsV1).
- Header line run.per-test (en/de): effective seconds, declared base, host stretch.
- Explicit test timeouts untouched; Bun lets them win (proved: explicit 20 s test passes under --timeout 1000).

Proof (one overlay, nice 10, N4b + TT1, deleted after): new test ⏲️per-test-timeout 6/6 green: hand vectors + 576-cell grid vs independent Python oracle (reads bounds from the schemas), schema admit/refuse, en/de text, provided args, real bun test sleeping 5.3 s (fails at 5000 ms by default, passes with scaled timeout), real runner CLI under SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS=80000 prints the header and exits 0.
Not run: typecheck, other suites.
