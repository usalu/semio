# Fleet API Research

- Dashboard `🔨️modules/🎛️dashboard/📊️fleet` exports `Reader`, `origins_directory`, `read_snapshot_with_control`, metric metadata and typed `Request`/`Snapshot`. The controlled reader supports cancellation and progressive previews; snapshot models distinguish freshness and store availability.
- `repo fleet status --json` and MCP `fleet_status` provide read-only fleet status including leases, queues, servers, storage and findings. The scheduler HTTP service provides `GET /healthz` and `GET`/`POST /v1/fleet/load`; workers report every five seconds. See repo README and build guide.
- Dashboard README describes Fleet worker details and `tool:workspace/test-file` fleet execution, with task stop in the task overview. Journey tests cover live details, store loss and filtered fleet navigation.
- Power monitoring and guarded recovery are implemented separately in `🔨️modules/🔋️power`; snapshots and rotating history live under the fleet store `v1/fleet/power`. Its recovery controller enforces inventory and safety checks.
- Dev servers are continuous tasks, with service slots described in repo README; use the existing task launcher and lifecycle.
