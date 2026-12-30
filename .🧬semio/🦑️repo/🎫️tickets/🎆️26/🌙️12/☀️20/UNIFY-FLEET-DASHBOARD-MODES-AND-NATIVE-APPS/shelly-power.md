# Shelly power telemetry

The fleet power sidecar discovers and reads inventory-defined Shelly channels on the private LAN, then publishes observer snapshots in `v1/fleet/power` under the mounted fleet store. The dashboard reads that directory and the repository's declared plug bindings. It uses the newest outlet sample and follows the worker-status reader's precedence for declared and advisory bindings.

The mounted store on this Mac contains 23 configured outlets and three observer snapshots. Two snapshots had fresh readings for all 23 outlets during inspection. The console reads the store root from `SEMIO_FLEET_STORE_ROOT` when set and otherwise from the workspace's `.cache/f/machine.json`. Runtime device credentials and the Shelly RPC control interface are outside the dashboard data path.

The outlet ID is the hardware device ID and zero-based channel, separated by a period. The outlet host is the inventory LAN address. The origin is the associated fleet worker, when known. A missing reading is represented as null and a reading older than 60 seconds is marked stale.

The Rust fixture test and the existing worker-status JavaScript reader driven by Node both matched the shared power fixture. The Rust test also exercised inventory-only data, stale readings, and selection of a good reading over a newer malformed reading. The native Rust store probe returned 23 outlets, 22 fresh readings, four manually declared bindings and 14 inferred bindings. Counts are point-in-time observations.
