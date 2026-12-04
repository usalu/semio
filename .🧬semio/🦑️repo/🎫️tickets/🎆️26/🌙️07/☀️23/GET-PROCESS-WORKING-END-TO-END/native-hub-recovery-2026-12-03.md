# Native Hub Recovery

The previous two-client controller reached its 21,600-second Hub readiness timeout. Its host task logged 19,234.5 seconds and SIGTERM; the controller budget also included earlier waiting. The original owner PIDs 85624, 85629 and 731 were absent before the retry.

The replacement `full-d1203-two-client-recovery` uses an isolated scheduler directory, the shared physical capacity governor, a 2,560 MB Hub reservation, an 86,400-second Hub readiness bound and both edit and reconnect journeys. Its retained controller session is 93063. The development owner snapshots current source, selects `stdio,gis,space,process`, builds the native Hub, materializes a trusted catalog, validates the GIS candidate, starts the authenticated Hub and executes both browser journeys. The existing managed compilation-unit cache remains available; actual reuse requires the replacement compiler receipts.

At startup the Hub owner was waiting for its physical capacity grant. No catalog, GIS, browser or terminal success is yet established.

## Coordinator-owned retry

The first replacement recorded `{"phase":"hub","status":1}` after a few minutes of capacity waiting. Its owned PIDs 50413 and 50416 and session 93063 were no longer present, and its log never showed a grant or native compiler. No terminal traceback was available to establish the immediate cause.

The coordinator verified that both prior owners had ended and launched `full-d1203-two-client-root-v3` in session 15537. Its controller PID 82803 was independently observed with both journeys, 86,400-second Hub readiness budget, 2,560 MB Hub request and 10,800 seconds per browser journey. This retry uses its own scheduler directory and the shared physical governor. The first log shows capacity waiting. Compiler unit reuse and runtime evidence remain pending.

## Live development entry point

V3 received the 2,560 MB grant and exited at startup because the live birth module temporarily lacked the named `rootDevTimeTravelFreshCapabilitiesV1` export. The current module loads and exports that function when imported directly with Bun. The v4 controller is running in session 11560 with both journeys and the same resource budgets, using a fresh scheduler directory and the shared physical governor. Its Hub owner is waiting for capacity.

The v4 Hub controller was admitted at 2,560 MB, passed startup import and reported four-descriptor trusted catalogue preflight. The controller and checked Warden-owned process tree remained live. The catalogue publication, GIS result and authenticated edit and reconnect remain pending.

At 22:39 CET the v4 Hub logged a sealed source snapshot `c9dcaec74780`, with 172,722 files and 1,712 MiB after two observations. It then reported admission for the `semio-build-scheduler` bootstrap crate. The native Hub build and readiness still follow. The Process3D graph separately advanced to 248 of 750 owner reads and 222 verified records.
