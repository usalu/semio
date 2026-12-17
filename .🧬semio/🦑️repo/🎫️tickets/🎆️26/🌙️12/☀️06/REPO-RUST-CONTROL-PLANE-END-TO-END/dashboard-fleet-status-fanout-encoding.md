# Share Dashboard Fleet Status Encoding Across Subscribers

The fleet reader produces one current status projection for the daemon. The status pump previously deep-cloned and JSON-encoded that same projection inside its subscriber loop. This repeated serialization on the daemon thread even though every eligible watcher received identical bytes.

The pump now lazily encodes the selected projection on its first due delivery in a turn and reuses the control frame for later due watchers. Each watcher keeps its existing revision and separate queue. Quiet turns avoid encoding. A failed encoding is attempted once for that turn, so watchers receive no partial frame.

The ticket's `dashboard-status-watch-delivery-probe.py` now compiles the live status pump and live IPC control encoder with counted projection clones and Serde calls. The eight closed `status-fanout-encoding.json` traces in the fleet fixtures exercise a large audience, unchanged and reattached watchers, coalesced reader previews, encoding failure, and empty audiences. The same harness still runs all ten subscription-delivery turns.

- Before the change the 64-view trace cloned and encoded 64 times. Five of eight fan-out traces diverged on work count. Repo run `20261217T080027873Z-33263-hqwwed`.
- After the change the same trace clones and encodes once and queues identical frames for all 64 views. The fan-out and reattachment tests both passed in a 384 MiB grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T080108780Z-33822-ohyce6`.
- SQLite matched all eight fan-out projections in `20261217T080037971Z-33421-2dfqej`. Ajv validated the fixture and schema in `20261217T080103291Z-33752-3jtpw6`.

These results count serialization and typed clones on the actual publish path. Per-client byte queues still own their frames. Mounted socket latency and live fleet memory remain unmeasured.
