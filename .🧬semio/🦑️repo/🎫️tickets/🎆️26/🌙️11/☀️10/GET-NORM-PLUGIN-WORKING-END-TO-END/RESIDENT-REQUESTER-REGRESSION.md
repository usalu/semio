# Resident service requester regression

The recorded Bun run reached `withHostCapacityV1` line 502 and failed with `refusal: abandoned` in the `service: true` fixture. The test deliberately sets `SEMIO_HOST_CAPACITY_REQUESTER` to a dead PID/start pair and expects a resident service to request capacity for itself; the adjacent ordinary-command case expects abandonment.

The live `reserveRootCommandCapacityV1` copies the input environment without removing or replacing that requester for a service and passes it to `withHostCapacityV1`. The gate checks `requesterGone()` and refuses before admission. Directory writer checks precede that refusal, so this recorded failure is not evidence of a missing Original or test-runner authority. It is a current service requester propagation regression.

Repair at the authenticated resident-service ownership transition: issue the service's own live requester identity or remove the retired-launcher requester only for that trusted service scope, while keeping normal requester abandonment and inherited-grant authentication. Verify background service launch, a live and dead launcher, ordinary command, cancellation, forged service selection, and release of its actual reservation. Existing neutral fixture and SQLite oracle cover the basic true/false distinction. No code change or test run was made in this audit.

## Repair

`reserveRootCommandCapacityV1` now uses the existing `ownedRequesterEnvironmentV1` only for `service: true`; ordinary commands retain their caller's requester. The root-command test file passed under a 192 MB grant: 21 tests and 111 assertions, including the neutral SQLite requester cases, cancellation and service booking release. The wrapper continues to handle rejection of its pending promise and await the reservation's completion on exit.
