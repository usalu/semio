# Coalesce Dashboard Folder Watch Notifications

The workspace control-plane windows only need to know whether Work, Claims, or Agents changed. Their Rust watchers previously queued every notification in an unbounded channel. The terminal drained that channel into a vector and set the same domain dirty on every repeated notification before returning to input.

The watchers now publish the existing three domain bits into one atomic pending value. The renderer takes one snapshot of those bits and marks each source at most once in that turn. A new burst wakes the terminal. Changes arriving after the snapshot remain pending for the next turn. Dropping the watch owner also releases the notification target.

The ticket's `dashboard-plane-watch-coalescing-probe.py` compiles the live watch registration, poll reducer, and domain definitions with counted watch and terminal ports. The closed `watch-change-coalescing.json` traces in the dashboard plane fixtures cover repeated and interleaved notifications, an event arriving while another domain is marked, and quiet turns. SQLite independently derives the expected domain marks and wake counts.

- Before the change the exact probe processed 100,000 marks and 100,000 wake calls for one queued Work burst, then refreshed once. Repo run `20261217T074539448Z-20366-jfo8n7`.
- After the change that same burst produces one mark, one wake and one refresh. All five workloads passed with a 384 MiB grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T074614122Z-20881-e1eq03`.
- SQLite matched all five workloads in `20261217T074531271Z-20229-3n9uf0`. Ajv validated the fixture and schema in `20261217T074624968Z-21094-6vhyxn`.

These are exact work counts at the watch-to-terminal boundary. Native filesystem event rates, OS wake costs, and full UI latency remain unmeasured.
