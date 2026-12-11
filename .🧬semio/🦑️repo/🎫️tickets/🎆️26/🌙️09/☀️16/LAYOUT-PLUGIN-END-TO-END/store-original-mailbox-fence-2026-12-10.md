# Store Original Mailbox Retirement Fence

An original request keeps its routing identity through explicit cancel, client Drop and a failed nonterminal delivery. New opens and reads remain blocked until the matching terminal or disconnect. A terminal clears the route even if its bounded receiver was abandoned or full; Drop checks the live route before queuing a cancel. Repeated explicit cancellation is idempotent. Cancel queues while holding the relevant ownership locks, then wakes callbacks only after releasing the route lock, avoiding a reentrant wake deadlock.

The full current mailbox source compiled with a minimal bounded-mpsc double and passed six neutral scenarios in 20261210T223146105Z-91286-47tr0l, including a reentrant wake; SQLite independently reproduced the six state sequences in 20261210T223204998Z-91844-u0294y. Pinned rustfmt parsed mailbox and its workspace test in 20261210T223220822Z-92454-k95ioo; the format check reported compact-style differences.

The actual workspace Tokio tests and native/WGPU end-to-end session were not run. The standalone mpsc double is not Tokio and does not establish real socket scheduling. Generated source and binary were removed; fixtures and scripts remain.
