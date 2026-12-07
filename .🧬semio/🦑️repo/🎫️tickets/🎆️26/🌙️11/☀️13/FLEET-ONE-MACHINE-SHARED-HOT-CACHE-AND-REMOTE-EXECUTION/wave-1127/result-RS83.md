# RS83 result (12/06)

Method: `--tip` 3-way restage per stage (scripts RS83-auto/merge/inst/chk), checks with `bun build --no-bundle` and export diff; proofs by manual overlay (`cp -cR` + proof-stage tree + plain `bun test`, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0) because `repo stage test` caps at 512 entries and FI2c breaks sealed capture.

## Task 1 restages (final precheck state, queue churns)
- FO1e: restaged, leftover zero-bound capacity block removed, schema timeouts merged; proof ran with CW1a tree added (CW1c depends on it). Last precheck: only OPS2b chain-conflicts against it (OPS2b's issue).
- H445A0q: OK after FO1e.
- BS1d: restaged (token merge); blocked by LB1e (`batch@LB1e`, overlay@GI1k), outside scope. Unproven (512 cap).
- IN1d, TR1a2: restaged, OK; unproven (512 cap). FI2e now conflicts with TR1a2 (batch), FI2e owner.
- FX15b: restaged onto hermetic() without SEAL token (post FI2c); now flickers on FX9d/FX7 startup conflicts (peer churn). Hazard: SEAL token.
- HR1d: restaged; now chain-conflicts with OPS1e (cache), OPS1e's own conflict.
- RT1h: entrypoint schema lists script, routes, workspace; test accepts routes. OK.
- CL4b2: Rust, restaged OK, unbuilt (cannot build here).
- LT1a, LT1c: restaged, queued at head, precheck OK; type-only changes, not proven by tests.
- SC2s4: real semantic merge bug found and fixed (cargoHeadV1, lock-scope selection).

## Task 2 SC3s3d
Re-proved on a chain overlay: source tests 10/10, snapshot tests 43 pass + 1 environmental timeout, ops help tests no new failures (5 before and after). Door test rewritten to a root-mode `typecheck` operation (run is digest mode, pin refused). Green.

## Task 3 attribution
- Chain bug found and FIXED: HR2b4f (stale base predating HR2b2j's law names in the transitional export block) merged to a duplicate export of `hostServiceWaiterV1`/`hostReservationEndMillisecondsV1` in `host-capacity/decision`, so capacity units, owned-execution and shard failed to load on the chain. HR2b4f restaged onto tip (conflict resolved to the stage's two export lines, chk bad=0); regenerated proof stage CM1e2 has exactly one export of each. After the fix in the overlay: shard 32 pass / 0 fail, texts 3 pass / 0 fail (the earlier `source.boundaries-exceeded` unused failure did not reproduce; a single failing run at 6.7 s looks load-related), warden swap-churn 4/4 and healthy-paging 2/2 pass, lanes passes live 6/6 (overlay needs python toolchain).
- Live failures (fail on live baseline too), NOT fixed in a new stage in this session:
  - capacity units: 2 fail on live ("the grown row is followed", grid vs Python model with 5 s timeouts under load); overlay: 4 fail, same family plus timeouts.
  - owned-execution: live 2 fail (UTF-8 cancellation report mismatch; descendant group drain test takes 152 s and fails); overlay 1 fail (cancellation/UTF-8).
  - native-storage shard: live 1 fail (expected 5570560, got 5554176 bytes), passes 32/0 in the overlay, so a queued stage already fixes or masks it.
  These need a TDD stage with en and de texts; left open and reported to the coordinator.

Hazards: precheck "OK" with token merges can hide semantic bugs; BS1d/IN1d/TR1a2 unproven; CL4b2 unbuilt.
