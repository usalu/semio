ready to land: /Users/ueli/semio-wave-sp/1203/N4b/stage (stacks on N4; queued after U1c,U3,N4)

# N4b: prepared test binary, warm-lane continuation, retirement attribution, first failure

1. Prepared binary: the live test-file runner already runs ONE Cargo process (`cargoTestArgumentsV1` refuses `--no-run`; `cargoTestDeadlineV1` moves the timeout at build-finished; cargo-phases.test.ts 6 pass, verified). Remaining gap was N4's managed Nextest path (build step, then assert step): `session.requirePrepared()` now stops typed (`prepared-binary-vanished`, en/de) when a linked binary is gone before the assertion, instead of a silent rebuild. Tested in the verdict suite (6 pass).
2. Continuation: `reserveLaneContinuationV1` (policy `continuationHoldMilliseconds` 30 min, `continuationForecastBytes` 4 GiB) holds the lane of a FAILED command when `hostFree - min(forecast, laneBytes) >= emergencyFreeBytes`; wired in `withAgentLaneV1` (launcher) and the compiler lane view; reported en/de (`continuationHeld`/`continuationRefused`). Corpus + Python oracle test: 🔁️continuation. Existing hold rules (trim, admission, clamped retirement) already honour the hold.
3. Attribution: ledger `retired` event gets `reason` (lane-gone, leaked, clamped, host-pressure, commitment-quota, dismantled, image-lost, unattributed) and `requester` (schema-first, facade re-exports); pool admission names commitment-quota vs host-pressure (also in the `poolAdmitted` message); acquire paths name `pool-acquire`/`product-acquire`. Test 🏷️retirement-cause with Python oracle and raw-ledger reads.
4. First failure: test-file Cargo route now streams stdout into N4's verdict reader; `<artifacts>/test-file-<hash>.first-failure.txt` is written when the section closes and `.verdict.json` at settle, before any cleanup output; `[first-failure] <path>` notice en/de. Test first-failure.test.ts against real cargo with a Python section oracle.

Proof: mini proof on a real land overlay (deleted): continuation+cause 10 pass, admission/restart-hold/image 40 pass, shard 31 pass, verdict 6 pass, first-failure 1 pass, cargo-phases 6 pass. tsc: only environmental errors (bun types, 2 pre-existing lines).
Not proven: `repo stage test` (live route-table red), launcher wiring end to end (only helper + compile).
Fixed N4's flaky `.first-failure.txt` lookup in its own test.
