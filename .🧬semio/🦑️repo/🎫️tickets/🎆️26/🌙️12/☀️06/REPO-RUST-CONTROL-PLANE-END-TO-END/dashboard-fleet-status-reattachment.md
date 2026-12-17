# Dashboard Fleet Status Reattachment

Closing a Fleet pane sends `FleetUnwatch` and clears its local status. When another client remained subscribed, the daemon kept the closed pane's connection ID in its delivered set. Reopening on the same connection created a new `Watch` but inherited that old marker and missed the cached status until a changed read arrived.

The daemon now records the last delivered status revision on the current `Watch`. A fresh watch receives the cached projection immediately, including when unsubscribe and reattach both arrive before the next daemon pump. An existing watcher receives each changed projection once. Dropping its watch also releases the associated delivery marker. The shared reader still stops when its last audience leaves, and previews from a cancelled read remain excluded.

The ticket's `dashboard-status-watch-delivery-probe.py` compiles the live Watch constructor, the exact supervisor subscription arms, and the complete Rust status pump with in-memory client and reader ports. The closed `status-watch-delivery.json` traces under the dashboard fleet fixtures exercise ten turns. SQLite independently folds subscription and projection revisions.

- The pre-fix Rust run `20261217T071048810Z-90441-cp9uqi` missed both same-connection reattachment cases. The post-fix exact run `20261217T071133303Z-90966-ht7y1m` passed all ten under a 384 MiB grant on pinned macOS Rust and SDK 26.5.
- SQLite reproduced all ten expected delivery sequences in `20261217T071035866Z-90254-vpfv7v`. Ajv validated the fixture and schema in `20261217T071147567Z-91224-fmhoze`.

The exact pump test holds a scripted in-flight reader, so it checks delivery and cancellation ownership without any live fleet, mounted socket, dashboard interface, or full build. A fresh request that replaces an existing watch receives one cached projection through the same revision rule.
