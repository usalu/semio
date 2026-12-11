# Package Original Socket

The live document socket now accepts original opens, page pulls and cancel messages on its existing authenticated connection. An open carries the link identity and exact committed frontier. The Hub rejects stale frontiers before pair replay. It derives the content address from the exact selected codec, and verifies the bounded DB payload source against that address. The socket admits a single original request and accepts only one contiguous page pull at a time, with a 16 KiB wire and DB bound. Its worker runs independently of the socket receive loop. Cancellation and disconnect drop the worker and its exact DB owner; a weak reference prevents the worker from prolonging the socket lease.

Progress, missing, open and page responses carry the worker's document authority. Before handing such a response to the WebSocket sink, the socket rechecks the exact session, descriptor, checkpoint and committed frontier. The sink handoff has a 250 ms budget under that gate. The network flush happens after release. Idle and cancelled owners return their bounded backing. Filesystem readers use shared per-address locks; deletion waits on the existing exclusive guard until all readers release.

Store sync now has native and browser routing through the connected actor's committed server frontier and a bounded private response channel keyed by the exact request id. The dedicated cancellation mailbox slot stays available when the ordinary command FIFO is full. See ORIGINAL-WIRE.md and SHARED-PAYLOAD-READERS.md for the associated work.

The verified catalog now has a single query entry point for native and guest codec selection. The hosted path verifies the package binding and invokes the owned interpreter with original identity receipts, fuel observation and cancellation. The current guest refuses actual queries until its candidate decoding is paid. The first paid Layout ImageLink record receiver is in place with a native source-consistency and retirement regression. The full Layout selector/candidate receiver, mounted Package retained provider and authentic file capture remain pending.

## Verification

- TypeScript wire codec and independent Ajv validation passed the neutral positive and malformed wire cases.
- SQLite independently matched the eight Hub page-cursor cases in run 20261210T161555796Z-44494-kxd2a7.
- The independent SQLite and native macOS lock oracles matched concurrent payload readers and the exclusive delete boundary. SQLite run 20261210T161016835Z-73577-qyrm2t.
- The new Hub, filesystem and Store Rust code has not been compiled or run. The syntax batch 20261210T162015483Z-4657-vocgsm is waiting for host capacity. The native Hub bounded GET, native DB source tests, WGPU Width and React Package missing-original runs also remain queued. Local disk was 7,152,025,600 bytes free at 16:19 UTC against the repository admission floor of 14,495,514,624 bytes.
