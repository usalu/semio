# Draw retained processes and cleanup eligibility

Read-only inspection at about 01:02 UTC found no proven Draw-owned dead runtime that can be safely reaped. `repo run-record show` reports these exact ticket runs as `running`, verdict `unverified`; their live ticket log tails continue to report capacity or host-recovery waiting:

- `20261229T165236508Z-93370-7llnjn`: `repo capacity run --memory=1152 -- repo ./📜️script.ts dev browser-build draw release`.
- `20261229T171758936Z-54141-8mzj14`: `repo capacity run --memory=1280 -- repo ./📜️script.ts dev browser-describe draw`.
- `20261229T172824193Z-79201-mep8qk`: capacity-wrapped Draw `canvas-picture.test.mjs`.
- `20261229T192929000Z-16260-em0z5q`: capacity-wrapped ticket Python browser probe.

The fleet runs view identifies four waiters attributed to this chat agent/session, PIDs 93380, 54145, 79204 and 16373, each with zero admitted jobs; their timing and ticket run wrappers are consistent with those runs, but the report does not by itself prove PID-to-run mapping. They are waiting work, not an observed abandoned active browser. The older `20261229T164452056Z-75006-3n9xfq` snapshot describe has terminal exit 130; this receipt alone does not establish a surviving child. Fleet's other running interactive-service PIDs belong to a different agent/session; leave them alone. A running receipt does not prove a healthy body or that all descendants are alive.

The supported `repo fleet collect <worker> --what=leaked-processes` class can collect repository work only when its owner is gone/reparented to init or reaper, no live capacity grant covers it, and it is at least 15 minutes old and 64 MB; it is a worker-side class, not an exact-PID operation. Even a fleet collection dry run sends a request to the worker, so none was issued during this read-only audit. No evidence connects a currently eligible leaked-process candidate to this ticket, and no scoped stop is recommended. Unattributed PIDs, shared OS MCP services, fleet/replica services and the warden are not evidence of ticket ownership. No process, lease, scheduler, or fleet state was changed.
