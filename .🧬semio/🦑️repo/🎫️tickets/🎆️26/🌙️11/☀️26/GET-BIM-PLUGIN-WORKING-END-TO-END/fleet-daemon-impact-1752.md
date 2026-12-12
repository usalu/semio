# Fleet daemon impact at 17:52 UTC

The coordinator listed g1-m15 among partial upgrades that failed self-check. This is the local worker. Its current lock and the operating-system process independently identify PID `21485`, started at 17:00:02 UTC (09:00:02 Pacific), replacing previously observed PID `71748`. The current lock has heartbeat enabled and was refreshed within seconds of the check. No local or remote restart was requested by this session.

The current owned origin report shows a fresh heartbeat, worker liveness `working`, recorded condition `backoff`, five attempts, and stage five of five (`workspace`). There is no completed generation receipt in the report. The later process and the active stage establish the daemon has restarted and is making observations. The bridge snapshot and staged self-check still need a successful completion receipt.

The latest separate authenticated repository cache status shows its configured remote cache unreachable, with all three probes reporting unreachable. The registered remote BIM offer had already refused before dispatch. The local retry remains the active execution path.

Local process and lock receipts `20261210T175157575Z-56976-4wg9jr` and `20261210T175212253Z-57120-g9mbrx`. [Previous daemon observation](fleet-daemon-impact-1610.md).
