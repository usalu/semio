# Graph Client Sealed Handover

The invocation previously supplied a fixed sealed implementation to its graph client. The client also treated its identify callback synchronously and retried the initial implementation after an observed handover. Consequently a current successor could answer while the previous requester repeatedly returned to the old service.

The invocation now discovers a promoted successor through the existing sealed identity reader, which checks the published pointer, snapshot, loader and receipt. It accepts a different digest only when that host answers and reports the same implementation, checkout root and state directory. This is used for both live-to-sealed and sealed-to-sealed discovery; absence, damage or a foreign checkout retains the existing identity. The client awaits asynchronous identification and uses the verified answer on a progressed handover. If that successor disappears, the old invocation refuses to start it with the original implementation. Existing authorization and cancellation remain in place.

The handover suite passed six tests and 38 assertions. It exercises the real client over two isolated local sockets, where the old service sends handover and the verified asynchronous successor receives the next request. The schema-backed neutral successor matrix is cross-checked with independent SQLite and covers damage, a foreign root or state and an absent service. The existing reload suite passed 12 tests and 53 assertions, including the sealed snapshot, loader and receipt integrity law. No live service was stopped or started for this change. An already-running requester retains its loaded implementation; it cannot be credited with this fix without a subsequent owned re-execution and its own terminal receipt.


## Live startup fallback and pre-worker handover

Startup identification now preserves the previous live behavior: when there is no verified responding sealed successor, it recomputes the original `hostImplementationV1(root, environment)` rather than returning a fixed implementation. A verified sealed successor remains preferred. The successor status has an explicit structural type. Schema-backed startup cases independently checked with SQLite failed before the selection helper and then passed. The focused handover suite now passes seven tests and 44 assertions.

The local socket regression sends a typed handover as the very first plan response, without any progress frame. The actual client maps that refusal to its handover retry path and reaches the asynchronously identified successor. A bare socket loss remains governed by the existing loss policy; no additional work observation is claimed.
