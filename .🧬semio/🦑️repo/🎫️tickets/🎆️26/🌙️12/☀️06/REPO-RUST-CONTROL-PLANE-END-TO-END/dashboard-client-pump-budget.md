# Dashboard Client Pump Turn Budget

The native dashboard supervisor visits clients in order each turn. The per-view pump's documented 4 MiB limit was only tested after queued controls and the agent-jobs frame. A writable peer could consume more than 4 MiB of control traffic before the next peer was served. An output frame could also overrun the remaining allowance because the pump offered its whole unwritten part.

`Client::pump` now clips each write to the remaining per-turn budget. A frame split by the budget keeps its cursor and resumes first on the next turn. Exhausting the budget tells the supervisor to service another turn without waiting. A short write from a backpressured peer keeps the existing writable-wakeup behavior. The established order of control, agent jobs, and replay stays intact.

The ticket's `dashboard-client-pump-budget-probe.py` compiles the live pump and its 4 MiB constant with scripted transport acceptance. It checks per-write offers, accepted bytes, exact ordered fragments and the continuation decision across eight closed neutral traces in the dashboard IPC fixtures. SQLite independently calculates the byte intervals.

- The pre-fix Rust run `20261217T072921152Z-5662-v49m4f` violated the accepted or offered byte bound in six traces. One control burst sent 6,209 KiB in its first turn.
- The post-fix exact Rust run `20261217T073000402Z-6183-ux8fqf` passed all eight using a 384 MiB grant. The burst now yields at 4,096 KiB with the rest of the same stream held for its next turn.
- SQLite matched all eight traces in `20261217T072929265Z-5759-nsmoot`. Ajv validated the fixture and schema in `20261217T073008793Z-6344-go9v1h`.

The test measures the actual pump's byte scheduling with a scripted transport. Physical socket and named-pipe scheduling latency and full-dashboard performance remain unmeasured.
