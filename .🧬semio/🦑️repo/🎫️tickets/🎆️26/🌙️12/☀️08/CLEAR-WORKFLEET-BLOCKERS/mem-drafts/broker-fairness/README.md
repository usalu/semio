# Keep your place (compiler broker) and retry budget from the last progress: drafts, nothing applied

Cause (confirmed in the broker): `admissionOrderV1` in the admission module orders waiters by remaining path, predicted peak, then `arrival` (a counter of the broker process: `arrivals++`). `repo cargo` reruns after a deliberate EX_TEMPFAIL (a unit waited 120 s while its Cargo holds unit locks); the rerun starts a new broker process, so the refused unit asks again with a fresh arrival and goes to the back; the 45 min budget (`queueMilliseconds`, `tempfail_again`) counts from the first run, so on a busy machine it ends first (exit 101, shown as 3).

Parts, all test-first with the shared `vectors.json` and the independent `oracle.py`:
1. `keep-place.ts` + `keep-place.test.ts` (pure functions, 11 tests pass now, bun test in this folder).
2. `first-asks.ts` + `first-asks.test.ts` (the memory of first asks in the lane hint directory, 1 test passes now).
3. `apply.py` (TS, admission module: aged-first order, `firstAskedMs` on the entry, store use, release on admission; `--dry` checked and transpiled; copies the vectors, oracle, live tests) and `live-test.ts`.
4. `apply-rust.py` (Rust, `repo cargo` session hooks: counts started units per round, `retry_budget_start`, the budget counts from the last progress; Rust test over the same vectors). `--dry` only produced the patched file; NOT compiled.

Nothing needs a new wrapper protocol field: the wrapper is unchanged, the broker (TS) and `repo cargo` (Rust) change, so the admission protocol digest stays. `repo cargo` is compiled, so the Rust part needs flight 87; the TS broker part is loaded by the processes that start it and needs the install too.

Apply after LANDED, as one green step: `python3 apply.py && python3 apply-rust.py`, then bun test of the admission tests (keep-place, first-asks, deadlines, parent, growth), then `repo cargo ... test -p <hooks crate>` for the retry-budget test and its siblings.
