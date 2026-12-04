# CAD Linux admission during scheduler handover

## Observed gates

- The authenticated advertised cache is serving the new CAS field. Two direct probes on the same cache process, started at 14:02:36 UTC, found 10,641,746,165 free bytes and a reserve of 10,641,746,165 bytes. Accepted writes rose from 205 to 11,713 across those probes. The signed checkout remains gated because the physical sample shows zero headroom above reserve.
- The independent signed scheduler census also shows that g1-m04 is absent from the registration, with replica cursors behind g1-m13 and g1-m16. Cache space and executor readiness both have to recover.
- The g1-server cache host signed terminal results for dry runs 038390073806 and 561b951979bd. Both failed their content-store class with a busy collector and did not measure eligible bytes. It also signed a refusal for fd7bedc39e2a, since that role does not offer unit-cache, overlay or leaked-image cleanup. The request and result signatures were verified using the first-party fleet registry after settling the store gate. No duplicate collection request was issued.
- CAD Dev launcher 52362 still owns the ordinary Repo Dev command. Resident 3384 and worker 38326 were live. The latest inventory frame showed 598 completed owner checks, 541 restored checkpoints and 170,667 distinct source observations. Port 6020 refused HTTP again. Authenticated Hub owner 17154 is still queued behind the graph. The Windows preflight successor 42045 and the Paid native owner 35123 are live without new test verdicts.

## Linux recovery ownership

The previous watcher observed the requested scheduler rollout, then continued requiring that exact closure on every poll. It stopped sampling cache status after the scheduler switched to a newer closure. An intermediate successor still coupled cache sampling to whether the sidecar's running digest matched the live tree. A second regression test reproduced the missed cache probe when the disk digest changed while the scheduler was still serving.

The corrected watcher treats an explicitly requested scheduler closure as a one-time rollout milestone. It polls authenticated cache status independently. Submission still requires a fresh physical sample above reserve, a new accepted write, the ready Linux platform and the live signed compatible worker with headroom, normal pressure and the requester's complete replica cut on consecutive observations. All ten watcher tests passed, including SQLite validation.

The two prior watcher processes were retired only after confirming the exact process identities and the absence of a preflight submission. The replacement is live with PID 98503. It observed the exact physical reserve and submitted zero jobs.
