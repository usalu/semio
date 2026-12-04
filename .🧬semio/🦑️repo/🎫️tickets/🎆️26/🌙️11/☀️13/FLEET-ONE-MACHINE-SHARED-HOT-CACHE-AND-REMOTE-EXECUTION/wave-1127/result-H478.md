READY: /Users/ueli/semio-wave-sp/1201/H478/stage (after H445A0b, H445A1b, H447, H461; queued after H461)

# H478: wire H459 lanes and reservations into the host-capacity gate

- New `🛤️lanes/🚪️gate-wiring/🟦️.ts`: `laneStepV1`/`laneOfWorkV1` (link or final word of operation/label -> high-memory lane, priority interactive -> interactive lane), `decideLaneAdmissionV1` (builds the `LaneAskV1` from ledger rows, queued waiters and an injected clock, calls `decideLaneV1`), `reservedLedgerV1` (`endPhaseV1` + `reconcileReservationsV1`).
- Gate `🎫️gate/🟦️.ts` (base = H461 stage output): ledger read goes through `reservedLedgerV1`; a would-admit decision (fits/reduced) is checked by the lane when other work of ours runs: wait -> `queue-order` with the lane line, alone -> lane line on admission. A request with nothing else running is never gated by lanes (the idle machine keeps the old behaviour).
- Reservations: only synthetic (foreign) grants are reconciled against their tree (pid+start); booked grants of one process stay separate, since concurrent grants of one process share a pid (an earlier version collapsed them and broke the gate suite).
- Proof (overlay of H447+A0b+A1b+H461+H478, nice 10, one process): tsc 0 errors over gate + new files; new test 5/5 (fakes, injected clock, real gate with `immediate`); gate suite 35/35, ancestors 9/9, host-capacity suite 30/30.
- Not done: `endPhaseV1` at tools/run phase ends; no `step` field on Request (schema/decision files sit in other stages), so the step is read from operation/label; native-build admission not lane-aware.
