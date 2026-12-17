# Puzzle wasm build: silent failure and under-reserved memory (2026-12-11)

## Findings

- The wasm task (`bun .../puzzle/.../script.ts wasm`) is the driver of a 1316-unit cargo graph. In the kill journal the warden cancelled that driver itself (pid 3271834, 2192 MB, "within its grant of 2421 MB", trigger swap-ceiling, swap owned by the tree 3709 of 8914 MB). A SIGKILLed driver cannot print anything, so the Nx task has no output of its own; the Nx layer only knew the sender for attempt 1.
- The task grant was 1075 MB (`reservation activated at 1075 MB`), the driver alone held 2.2 GB and the tree 3.7 to 6.4 GB. The estimate never grew because `hostOutgrownPeakV1` only learned a danger cancel whose root RSS exceeded its grant. The root (2192) was below the grown grant (2421) while the tree dragged 3709 MB of swap along, so nothing was learned and the class stayed at 1075 MB.
- The wasm cargo job ceiling was `min(cores, 4)` regardless of host memory.
- Cargo is run through wasm-pack with JSON messages; compiler errors are on stdout JSON and were only forwarded raw, the thrown `OwnedCommandFailure` carried only the stderr tail ("Compiling ...").

## Fixes

1. `wasm-build/🩺️failure/🟦️.ts` (new): bounded tail of the last compiler errors from Cargo's JSON stream and last stderr lines, plus `wasmFailureLinesV1` (en/de: signal, exit status, sender, errors). `runWasmBuildCommandV1` prints it whenever the compiler child fails, including the warden cancel records below the process as sender. Test: `wasm-build/🧪️tests/🩺️failure` (SQLite `json_extract` oracle, bounded-tail test, real child exiting 101 and killing itself with SIGKILL).
2. `hostOutgrownPeakV1` now learns resident plus owned swap (`ownedMegabytes`, new optional field of the warden cancel record, written from the alarm ownership, schema updated). Test vectors added to `host-capacity/🧪️tests/🎓️taught-command/🔣️.json`.
3. `wasmCargoJobCeilingV1(cores,totalMegabytes)`: at most cores, 4 and one job per 6 GiB (2 on this 16 GiB host). Vectors in `wasm-build/🧪️tests/🎰️parallelism/🔣️.json` (SQLite oracle).

## Runs

See the log files in the ticket `🗑️generated` folder (`pjs-wasm-*.log`, `pjs-run-4.log`, `pjs-audit.log`).
