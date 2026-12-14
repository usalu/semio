# Automatic Online Reclaim Custody

Automatic image reclaim previously ran online kicks before taking the exclusive fallback lease and checking the requested recovery device and pressure. An effective kick could return before that verification.

The online phase now takes the whole-partition shared lease for automatic requests, rejects pending retirement, validates the partition directory and its device, and measures available and total bytes against the exact recovery request before any kick. The lease remains held until the online phase ends. Manual reclaim retains its original path; shard-specific leases and the exclusive fallback checks remain in place. The check is at the partition directory; it does not independently bind each shard backing to the requested device.

Language-neutral JSON cases exercise pressure clearing during lease acquisition, device changes, an impossible target and continuing pressure. A SQLite expression independently calculates the expected decision. Focused Bun tests passed: 6 tests, 181 assertions, including the manual and exclusive fallback paths. A full test-file run was stopped when it entered a longer real-image test; it is not claimed as a pass. No heavy build or live daemon/volume modification was intentionally run.

## Owner Identity Recheck

The reclaim and regrow owners now re-read the automatic child marker and recovery wire after the issued-control and checkout checks. Both absent denotes manual execution; otherwise the marker must be exactly 1 and the wire must parse as the closed recovery request. Missing, malformed, invalid, or unpaired data is refused before opening the owner phase. Neutral cases compare the decision with SQLite JSON predicates for both handlers.

The nonwaiting nested shared lease is supported by the lease order contract and its reentrant-shared fixture; the existing per-shard leases remain. Final focused run: 7 tests, 251 assertions passed. No live retry or heavy build was run.

## Automatic Launcher Admission

The only production callers of the automatic reclaim and regrow launch wrappers are the image-slack collector fallbacks; explicit manual commands route to the owner separately. A wrapper now returns the existing skipped outcome immediately when its recovery request is absent, before preparing a launcher or spawning a process. Injected collector ports remain unchanged and a present request still enters the existing launcher.

Four neutral fixture cases cover both actions with and without a request; an injected launcher sentinel proves the no-request path never prepares a command and the request path still reaches it. The focused launcher tests passed (2 tests, 40 assertions).
