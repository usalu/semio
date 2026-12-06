ready to land: FX17 (3 test files, hermetic) is queued after H445A0o,J1c,J2d,RR4d,FX12c with the hold lifted; precheck prints OK; stage-restricted tsc passed; streaming 5 runs green in a row; jobs 5 runs green in a row (including the optimize drain test).

Stage: /Users/ueli/semio-wave-sp/1205/FX17/stage (3 files under component-pass/tests: stub, streaming, jobs). Replaces FX13c.

Predecessors: RR4d (was RR4c/RR4b), FX12c (was FX12b), J1c, J2d touch the stub, H445A0o (was H445A0n) touches streaming; the stage bases on their merged tree and lists them in `after`. H481g (restage of the refused H481e) and the other lines do not touch the three files. Ids changed twice during the work (RR4c->RR4d, H445A0n->H445A0o) with identical content for these files.

Changes
- stub: STUB_DELAY_MS, STUB_AWAIT rendezvous (pass id -> marker file), job `started` marker, `withoutAmbientCapacity` (blanks SEMIO_HOST_CAPACITY* and CARGO_BUILD_JOBS through the existing `environment` port), `stubWasmOpt` (deterministic wasm-opt stand-in selected by SEMIO_WASM_OPT_BIN).
- streaming and jobs: every driver run is hermetic; budgets and in-script deadlines (stage-job-overlap, describe-drain) stretched by host load; the overlap assertions restated to what the CargoAttemptScope law allows (attempts serial, plan lines and port consultations asserted, no timing).
- Optimize drain test: root cause was not host capacity. The optimize stage threw early because `preparedBinaryen(repoRoot)` found no Binaryen at the overlay root (Invalid Binaryen directory), the model stage then waited forever on the `stored` rendezvous: a deadlock by construction. Fixed twice: the test runs the real optimize stage code over `stubWasmOpt` (no installed Binaryen, no capacity dependency), and a failed optimize now rejects `stored`, so the run fails at once and never hangs.

Measurements (private overlay of live + the 26-stage chain, nice 15 through proof-slot.sh, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, pinned python, host load 45-110)
- Before (base code): streaming file fails its first test and cascades; the drain test hangs forever (base copy hung 10+ min identically).
- After: streaming 5/5 green (3.0-3.5 min each). Jobs: 5 in a row green (the last five runs of ten; 5 runs 12-16 min under load, 2-4 min on a calmer host), the drain test green in every run it was reached. Two earlier whole-file runs died because an external sweep deleted /private/tmp/st501/... under the running test (ENOENT timeline.jsonl / provenance reads.json): host-side, unrelated to the files; same on the streaming run 4 of an earlier batch.
- Typecheck (stub, streaming, jobs, no importers, budget raised to 3000 s because the default 600 s compiler budget times out under capacity waits): passed, 2438 s, 3 errors elsewhere not counted.
