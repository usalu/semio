restaged: FO1b (fixed), LC1b (innocent, rebased on SI1 and de-flaked), TY1e (innocent, rebased); all queued, precheck OK.

Method: each stage alone in one overlay on live (live + LT1b + RG2b), direct bun `--timeout 120000`, `SEMIO_TEST_PYTHON_BINARY` = pinned 3.14, stage-restricted tsc over the stage files and the named failing files. Overlay deleted.

## FO1 -> FO1b: fixed (it really caused the typecheck reds)
- Cause: live gained a typed health probe (`probeCacheHealthV1`, `cacheHealthTextV1`, `health` on the session refusal, memo with `health`+`cache`). FO1's `offload/🟦️.ts` replaced it by a parallel `probeCacheEndpointV1` (3-way conflict; the land's tree dropped the live exports), so `remote-operation/🔌️client` and `tests/cache-health.test.ts` lost their imports.
- Fix: live file kept as is; FO1's intent added on top of it. New `probeCacheHealthRetryingV1` loops live's one-shot probe (attempts and doubling pause from the schema, total from `probeMilliseconds`), retries timeout and connection, an HTTP answer stays definitive (live's 503 test keeps one probe). `cacheHealthTextV1` takes optional attempts/ms and appends them in en and de (`cache-health.attempts`). Schema: `probeAttempts`, `probePauseMilliseconds`; `probe.unreachable.*` texts dropped. Tests rewritten on the new function (stalled server, definitive 503, cancel, urllib oracle). Other FO1 files (pin-budget, store, checkout-test client/tests/schema) unchanged except 3-way merges onto live.
- Proof alone: tsc 0 errors on stage + remote-operation client + cache-health test; cache-health 4 pass, pin-budget 13, checkout-test 39 pass 1 skip (so the 6-12 checkout-test reds of the batch were NOT FO1), offload tests 45 pass, 1 fail = "workspace root found" (red on live too), pressure-relief 2 fail (red on live too).

## LC1 -> LC1b: innocent
- rust-change tests 26 pass alone, tsc 0 errors in stage files. The batch's single red (pid still alive after the group kill) is a race of the old test line; it is now a bounded poll (4 of 4 runs green, was flaky 1 in 3).
- Rebased onto SI1 (queued, same gate file): LC1b `after` SI1, gate and test bases = SI1 tree files (3-way merge clean). SI1 now picks the overlay door when the overlay lies outside the checkout, so LC1's two new tests put their overlay under `live/` (like SI1's own tests); with SI1+LC1b 26 pass.

## TY1d -> TY1e: innocent
- operations tests 20 pass alone (the "source" flag red came from another stage of the batch), typecheck tests: only the two declaration drift/scanner reds on other modules (live reds, none names closure/selective), capacity 3 pass, tsc: only `graph/🧭️discovery/🟦️.ts(84,34)` (live). Rebased: 3 files 3-way merged. `after` U1c,U3f dropped (both landed).

Queue: FO1b and TY1e at head, LC1b after SI1; renamed `after` ids in HR1 (FO1b) and TY2c (TY1e). Not mine: precheck shows HR1 `conflict:loop`, SI1 `conflict:profile,tests`, TY2c `chain-conflict:flow@GI1e`.
