# Shared Original Read Handoff and Signed Build State

Canvas image preview and signed Package export each serialize their own requests and share one Hub read loan on the document socket. Previously either could fail with Unavailable solely because the other already held the loan. The Store now holds one request from the other consumer until the exact active owner settles. It checks the original committed frontier, socket, and current client before starting the waiting request. Cancellation of a waiting request sends no Hub cancellation for the active owner. A disconnected socket or changed frontier retires its waiter. Existing same-consumer overlap and malformed active-read refusal semantics are preserved.

Four related cases failed before the change in `20261210T235940149Z-67865-759z9p`. The current Store suite passed all 18 cases in `20261211T000228947Z-82400-n09euk`; the shared neutral fixture matched the independent SQLite transition check in `20261211T000317056Z-85977-oqqp97`. The [actual signed reader and Store integration](signed-canvas-original-handoff-2026-12-11.md) confirmed pending, handoff after the Canvas terminal, exact bytes and signed terminal on a controlled Hub wire.

The [signed rebind fix](signed-original-rebind-race-2026-12-11.md) prevents a stale read or upload poll from cancelling the replacement owner. Fourteen focused cases passed across actual Store and caller handlers. [The Drawing tool-switch review](react-page-drawing-tool-switch-audit-2026-12-11.md) remains an unproven lead with no product change.

The previous signed Hub session is terminal. [The snapshot-route audit](signed-layout-snapshot-route-2026-12-11.md) found no reusable current artifact or safe replacement launch under the disk floor. At the final sample host free space was about 2.43 GB and the hard floor about 14.50 GB. The collector remained active. No live signed or compiled React/WGPU Layout acceptance receipt is available.

A combined current-source recheck passed 18 Store cases, six signed read cases and nine signed upload cases in `20261211T000358949Z-86456-olrhlx`, `20261211T000358949Z-86455-s8rrqg`, and `20261211T000358949Z-86457-8z64ie`.
