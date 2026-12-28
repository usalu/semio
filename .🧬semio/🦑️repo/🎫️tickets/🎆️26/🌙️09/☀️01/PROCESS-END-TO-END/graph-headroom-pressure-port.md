# Graph progress pressure port

Restored pressure-only retirement of the oldest eligible progress scopes when the graph publication floor is still unfunded after optional-group collection. The pass is limited to 64 scopes and rechecks physical free space after each retirement. Normal retirement retains its previous newest-scope behavior.

The newer collector retains exclusive image custody, nonblocking selection writer, confirmed-dead holder requirement, live/unknown holder protections, checked device/inode/mode/timestamps and ancestry. Pressure adds recognized-file checks and rechecks live pins and builder age while holding the writer; dead-pin grace still protects separate owner packs. Missing or malformed holder records remain protected, so this cannot promise recovery when no eligible scope exists.

Focused Bun run 20261227T022218665Z-58188-e0u56d passed 8 tests and 68 assertions, including neutral JSON with independent SQLite and existing Python oracles, and identity/ancestry regressions. Run 20261227T022106874Z-56062-ujhq6n passed the custody and physical-floor wiring fixture (1 test, 25 assertions). No live cache was modified or heavy build started.
