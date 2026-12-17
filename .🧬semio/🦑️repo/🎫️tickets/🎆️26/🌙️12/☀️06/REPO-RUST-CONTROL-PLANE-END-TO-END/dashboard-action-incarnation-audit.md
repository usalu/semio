# Dashboard single-session action incarnation audit

The headless `stop`, `kill`, and `restart` flow resolves a concrete `SessionInfo` from the daemon's listing, then passes just its session ID to `daemon_control::act`. The control function subscribes again, takes the first matching status as its baseline, and sends an ID-only command. The supervisor resolves that ID against the current session map when dispatching the mutation. Restart deliberately halts and starts a new process under the same ID.

There are two distinct races. If another client restarts the task after the listing and before the subscription, the new subscription silently selects the replacement. If it restarts the task after the subscription snapshot and before command dispatch, even the subscription's observed PID and start time are stale. A Kill issued for run A can therefore signal run B. Plain Stop and Restart have the same dispatch problem. Stop implicitly accepts Pending records, and restart may act on a retained ended record. A pending group member's projection has a null PID and zero start time, so that pair alone cannot distinguish sequential queued admissions. Using PID alone also causes the current restart wait to miss a successful restart that happens to reuse the PID.

## Existing authority

- `🧭️cli/🦀️.rs:425–445` keeps the listed row until the final call, where only its ID is passed. The separate `--group` branch uses a group ID and needs its own future group-generation analysis.
- `🌀️daemon/🕹️control/🦀️.rs:243–274` drops the selected incarnation, sends the ID-only request and accepts ordinary matching-row status updates as progress. It also treats errors without correlating them to a specific action.
- `🌀️daemon/🧠️supervisor/🦀️.rs:388–409` implements `StopRun`, which requires the same session ID, nonzero PID and exact start time for a Running or Stopping row. `StopLaunch` checks the current admitted launch receipt and requesting owner's epoch. Plain Stop, Kill and Restart do neither. `restart` at lines 617–625 reuses the same session map key.
- `🖥️terminal/📡️sessions/🦀️.rs` sends `StopRun` for a known running task and `StopLaunch` for an observed start whose launch receipt is still authoritative. Pending Stop fallback, Kill escalation and Restart send plain IDs once they leave the local queue handling.
- `🧬️schema/🌀️daemon/🔣️.json` defines the current revision-5 wire. It has separate `stop_run` and `stop_launch` objects. `Session` has no admission identity independent of its group, PID and timestamps.

## Guarded single-session action protocol

Author a single closed `task_action` request and a correlated `task_action_result` response in the daemon schema. The request names `request_id`, `session_id`, `expected_incarnation`, and the one of `stop`, `kill` or `restart`. A success result names the request, checked incarnation and resulting `Session`; a refusal names the request and a stable error code such as `stale_task` or `not_running`. Reject missing identities, unknown fields and malformed tokens at the wire boundary. Keep generic errors and ordinary `session_changed` messages available for their existing uses.

```json
{"type":"task_action","request_id":"r17","session_id":"test-app","expected_incarnation":"session-81-832d-4","action":"kill"}
```

Project an opaque daemon-issued `incarnation` for each admitted session record. Reuse the repository's existing fresh identifier generation. Mint a token when admitting a new record or accepting a restart and retain that token while the same queued admission becomes Running, Stopping and settled. Mint another token for a new launch or replacement, including reuse of an old session ID. On daemon recovery publish a fresh token for a retained row before it can accept a new action. Establish the journal representation deliberately with the schema revision so a non-live record cannot be mistaken for an executable action handle.

The CLI passes the selected row to the control call and can subscribe for output and eventual status without rebinding the action. The supervisor compares the ID and expected token to its authoritative row immediately before running the existing action, in the same dispatch turn. A disappeared or replaced record returns `stale_task` and makes no mutation. A matching already-ended record returns the existing `not_running` outcome for Stop or Kill. A valid same-incarnation Restart returns the newly admitted token, even if the operating system repeats the PID. The first accepted result is identified by request ID rather than an unrelated error or session update. After acceptance, Stop or Kill waits only for the targeted incarnation's terminal event. If a replacement wins before terminal status is observed, report that the original incarnation can no longer be followed.

Move confirmed terminal actions to the same guarded message in that wire cut. Preserve local withdrawal of an unsent start and the launch-receipt path for a start the daemon has not yet projected. Group-wide actions remain a separate change. Advance the wire revision together with the closed schema and reject unguarded single-session mutations on the new wire instead of silently retrying an ID-only command on mismatch.

## Portable evidence

[Neutral cases](dashboard-action-incarnation.json) and the [SQLite oracle](dashboard-action-incarnation-oracle.py) model selection, subscription, dispatch and acknowledgement independently. They cover replacement before and after the subscription, repeated PID/time, pending admission replacement and pending-to-running transition, same-run Kill escalation, ended restart, missing rows, malformed identity, unrelated errors, ordinary status and matching outcomes. The model establishes exact expected mutations and replies before an implementation changes the current wire.

Implementation should first reproduce the timing windows through the headless control transport and the supervisor: select A, let another in-memory connection replace A with B, then deliver the first client's held action to the production command dispatch. Assert that the existing unguarded route targets B, and that the guarded route returns `stale_task` and observes no signal or second spawn. Use no interactive dashboard or process-launch requirement for this law. Run IPC schema vectors and codec round trips for each action and result, including protocol rejection of the old unguarded form.

Run `20261216T225905822Z-428-uyl7nw` passed all eleven action cases and four reply cases. The model identified five cases where the ID-only request mutates a replacement admission. The audit did not change production code or launch a dashboard process.
