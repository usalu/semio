# Share Dashboard Broadcast Payloads Across Client Queues

The native dashboard daemon encoded a fleet or session broadcast once, then copied its payload into each selected view's queue. The stored bytes multiplied with the audience even when some views had yet to accept a byte.

The status feed, session publisher, and general daemon broadcast now enqueue references to one immutable encoded payload. Each view retains its own queue, turn budget, and partial-write cursor. Private control replies and replay frames keep their owned path. A fully written frame releases that view's reference, while a blocked peer keeps the bytes it still needs.

The ticket's `dashboard-shared-broadcast-payloads-probe.py` compiles the live daemon broadcast, live frame encoder, queue admission, and write pump. The closed `shared-broadcast-payloads.json` traces under the dashboard IPC fixtures cover up to 64 connections, private replies, blocked writes, one disconnect, and a frame spanning the per-view write budget. The native test counts distinct resident payload pointers and compares the complete byte stream received by each surviving client.

- The pre-fix run measured 16 allocations and 16,777,472 payload bytes for a one-mebibyte broadcast to 16 views. The 64-connection case had 64 backing allocations. Repo run `20261217T080645495Z-38941-jwvgxn`.
- After the change those cases hold one allocation each. The 16-view case holds 1,048,592 payload bytes. All six exact Rust cases passed in a 384 MiB grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T080902500Z-40697-h0o35z`.
- SQLite matched all six logical delivery traces in `20261217T080656618Z-39122-evlms3`; Ajv validated the fixture and schema in `20261217T080914165Z-40858-jj8r8a`. The client turn-budget probe passed in `20261217T080852887Z-40541-ladd3g`, and the fleet encoding and reattachment probes passed in `20261217T080926203Z-40969-8uno5c`, including shared payload identity across the fan-out.

The measurements count backing payload bytes, with individual queue handles and actual transport buffering outside that count. Native filesystem, socket, and pipe latency and process RSS remain unmeasured.
