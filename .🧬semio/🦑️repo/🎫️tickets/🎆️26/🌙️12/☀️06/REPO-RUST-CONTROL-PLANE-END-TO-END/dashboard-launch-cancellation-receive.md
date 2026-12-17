# Dashboard Headless Launch Cancellation During Receive

Headless `control::run` queues the watch and compound launch through the daemon connection, then waits for member receipts. It checked cancellation before each receive but could still return success on a ready or exit receipt arriving after the cancellation flag changed. A progress callback could also cancel while the batch still had another successful receipt. Both paths skipped the existing group stop.

The launch loop now checks cancellation on return from receive and after each owned progress callback. Every cancellation observed after the launch was queued uses one `StopGroup` submission attempt for that launch's group ID and returns `Cancelled`. The two pre-launch checks still avoid admitting a cancelled start. An ordinary timeout and an uncancelled completion follow their existing behavior.

The neutral `launch-cancellation-receive.json` and its closed schema are in the shared dashboard launcher fixtures. The ticket-owned `dashboard-launch-cancellation-receive-probe.py` compiles the live Rust `run` function and its readiness logic against a scripted connection and compares result, exact outbound order, receive count, and owned progress. Its independent SQLite mode models the same receipts.

- Four of ten cases exposed the cancellation race before the fix, including ready and exit batches, a simultaneous receive error, and cancellation in the first progress callback. Repo run `20261217T065519017Z-77981-qyufrp`.
- All ten passed after the repair in a 384 MiB grant with pinned macOS Rust and SDK 26.5. Repo run `20261217T065644291Z-79140-xehlya`.
- SQLite matched all ten in `20261217T065629256Z-78921-7lmoxu`. Ajv validated the closed vectors in `20261217T065637608Z-79053-v9ce5i`.

The test observes the submission attempt through a scripted connection. It does not claim delivery, acknowledgment, or a stopped process when the underlying connection has failed. No full dashboard, daemon transport, task process or remote worker was launched.
