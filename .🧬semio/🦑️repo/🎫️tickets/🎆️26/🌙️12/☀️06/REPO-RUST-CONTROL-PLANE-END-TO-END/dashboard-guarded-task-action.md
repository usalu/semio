# Guarded Dashboard Task Actions

Dashboard daemon protocol revision 6 binds a single-session stop, kill, or restart to the exact daemon-issued incarnation selected by the caller. The daemon checks the session ID and incarnation in the action-dispatch turn and sends the requesting connection a typed result with its request ID and original session ID. A stale selection yields `stale_task`. Restart publishes a new incarnation for the same session ID. The incarnation is stable across a queued member's transition through running and exit.

The headless CLI retains the selected session projection through dispatch. The control client waits for the matching action acknowledgement before treating later session transitions as completion and checks that those transitions belong to the same incarnation. The terminal uses the same action for admitted tasks, including stops queued across reconnect. Before admission, launch delivery keeps its launch-receipt authority. The explicit scoped `stop_run` and group commands keep their documented authority. Deferred terminal stops validate the fresh daemon projection before sending.

The neutral wire vectors live in the [control-plane fixture](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/🔣️.json). The fixture's Fleet status example now supplies nonempty reader details so its round trip matches the existing Fleet codec, which omits empty optional lists.

## Evidence

- Native, narrow macOS archive-linked test run `20261216T232343080Z-65009-flf4u3` compiled the live wire, labels, daemon and headless laws. It passed the real two-client replacement law, pre-dispatch cancellation test, both valid and invalid IPC codec suites, and Pending-to-Running continuity exercised with real grouped processes. The producer archive was q7, with live changed sources compiled on top by the pinned nightly and SDK 26.5. [Reproduction driver](dashboard-guarded-task-action-probe.py).
- Native archive run `20261216T232840429Z-95431-3p8ypi` compiled the live headless CLI and terminal core and checked terminal metadata against the matching live dashboard wire and daemon archives. The run did not launch a terminal. [Archive driver](dashboard-guarded-task-action-probe.py).
- Ajv Draft 7 independently validated 11 guarded request/reply vectors in run `20261216T232350815Z-66004-7imqvx`. Ajv also checked all 67 valid and 39 invalid protocol vectors in `20261216T232545653Z-81349-hi64lt`. [Schema oracle](dashboard-task-action-schema-oracle.cjs).
- SQLite exercised 11 action cases and four reply cases, including five modeled scenarios that would mutate the replacement without an incarnation check, in run `20261216T232104685Z-47183-ypepsl`. [Selection and correlation oracle](dashboard-action-incarnation-oracle.py).
- The mounted Rust terminal transition probe passed five queued-cancellation scenarios in run `20261216T232104685Z-47185-zj7dsn`. SQLite reproduced the five transitions in run `20261216T232014442Z-39628-tt8dvs`. [Terminal transition probe](dashboard-queued-cancellation-probe.py) · [SQLite oracle](dashboard-queued-cancellation-oracle.py).

The headless run used the actual local daemon transport and controlled subprocesses. Installed product linkage and native Linux and Windows execution remain unverified by this run.
