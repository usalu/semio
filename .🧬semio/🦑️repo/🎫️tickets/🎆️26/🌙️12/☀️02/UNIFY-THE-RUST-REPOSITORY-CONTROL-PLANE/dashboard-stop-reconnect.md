# Dashboard Task Stop and Fleet Refresh

## Task stop during a short disconnect

The overview and output pane keep a bounded ephemeral Stop request for the selected running process. The dashboard identifies that process by session ID, PID and start time. If the connection drops before the daemon confirms the stop, the dashboard waits for the full attach replay and retries only when the same process is still running. A replay for one output pane cannot release the request. A replacement process, an ended task or an omitted session clears the pending request. A task already stopping requires no additional action. Pending launches that have never been sent can still be withdrawn immediately.

The workspace daemon checks the process identity in the same supervisor turn that signals it. If the task changes after the replay and before delivery, the typed `stale_task` response expires the intent. Unrelated errors, including terminal input backpressure, cannot consume it. The English and German notices report that a request is waiting for reconnection, has been sent or has expired.

The real standalone dashboard and workspace daemon ran under a private Unix transport relay and were observed with the `portable-pty` and `vt100` libraries. The terminal showed the bilingual pending request and the process was still alive during the cut. Reconnecting the transport let the same process exit in 534–560 ms from the keyboard command, including the pending notice, reconnection and terminal repaint. The existing online workflow took 134–141 ms. The real supervisor also received a request with the right session and PID but the wrong start time, returned a typed rejection and kept the process alive until the matching request arrived.

## Fleet refresh across views

Multiple views can monitor the same store using the same view request. Previously, a completed store read answered only its requester, so another due view launched a second read for the same observation. The neutral before/after probe went from reaching one view to reaching both from a single completion. The native feed now reuses the same immutable snapshot for due views of an identical source, range, origin and column count. Requests for distinct views or stores still receive their own observations. A late reply still reaches its original requester, including when that requester has already seen a read deadline.

The full standalone terminal sweep included the bilingual keyboard journey from the task overview to the live fleet and selected worker detail, then through a missing store and recovery. The daemon suite separately covers the configured shared source, unwatch and recovery. The source deadline still bounds how long the dashboard waits for an observation, while the existing store-reader concurrency limit bounds blocked readers. A kernel-stalled physical read holds its reader slot until the OS returns it.

## Verification

The shared JSON vectors cover stale and missing instances, replay after an unacknowledged send, input errors during Stop and exact fleet subscription matching. Ajv validated the wire messages and the independent TypeScript projections in 13 tests with 307 assertions. The final macOS pass covered 69 daemon tests, 113 terminal laws with one existing ignore and 40 standalone journey harness cases, including the private relay subprocess check. Compilation of the production dashboard passed for `x86_64-pc-windows-gnu`. The new disconnect journey was exercised on macOS only.
