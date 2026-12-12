# Result CP3: Rust holder idle release and end-to-end selection quotes (2026-12-12)

## Done
1. Rust holder-side release of orphaned empty grants (twin of CP2's TS `reclaimHostGrantV1` at heartbeat).
   - `semio-framework-capacity-ledger` receipt: new `IdleRelease` (observed/release basis points, `busy_basis_points` = `idle.ownBusyBasisPoints` default 1000, `reclaimable`, `released`, `cpu` ports) attached through `MonitorPolicy::with_idle_release`.
   - At each beat `tend_idle` keeps the idle clocks in the `<id>.stats` sidecar (the Grant row schema is closed; every reader merges the sidecar), with hysteresis (start below observedBasisPoints, continue below releaseBasisPoints), childless clock from the process table plus attachments, and own-CPU check from the previous heartbeat (first beat only marks). When `reclaimable` (the decision crate's `reclaim`, shipped policy) holds and the process is not busy, the row is retired, sidecars removed, the `grantReleased` notice written, and the runtime stops (`Pulse.released`, no custody error).
   - `GatePolicy::monitor()` wires it from `memory.idle` using `semio_framework_capacity_decision::reclaim`; `notice::released_message` / `write_released` (en/de, SEMIO_LANGUAGE then LANG).
   - New `semio_framework_process_identity::cpu_microseconds()` (getrusage / GetProcessTimes).
   - Shared fixture: the receipt test runs every alive, non-lent row of `🧪️tests/♻️reclaim/🔣️.json` and requires release exactly when `expected == idle` and the process is idle; a working process never releases.
   - Caveat: a Rust holder with a running child is never childless, so in practice only holders without children and attachments (resident graph bookings) can be released.
2. End-to-end selection quote tests, both twins, sharing `selection-peak.json` (`quote` key: package, verb, closure hint 8123, 8 samples at 1000 MB).
   - TS `selection-quote.test.ts`: seeds temp `estimates.json` + peak hint, drives `createToolAdmissionV1`, reads the grant row `unitPeakMegabytes`: equals max(unit, measured+margin) and below 8123; without history equals the closure hint.
   - Rust `🚪️selection/🧪️tests/quoted-ask.rs`: same via `GatePolicy::cargo_request`, wire `unitPeakMegabytes`.

## Verified-by
- repo cargo test `semio-framework-capacity-ledger --lib`: 43 pass (incl. new idle-release test over the fixture).
- repo cargo test `semio-framework-capacity-run-admission --lib quoted_ask` 2 pass; `release_notice` 1 pass.
- repo test-file `selection-quote.test.ts`: 2 pass.

## Not done
- Full run-admission lib suite and the TS reclaim/idle-grant files were not re-run after the Rust changes (TS untouched).
- INSTALL REQUEST (CP3): native admission/ledger (receipt.rs, selection monitor, process-identity cpu), nothing else.
