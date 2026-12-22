# Local Fleet Readiness

The local origin is `g1-m21`. `repo fleet why-not-ready g1-m21` reported that current setup readiness was unverified because its readiness-loop record was about 183 minutes old. The worker detail classified the readiness record as silent at the native stage; its last recorded refusal was `replica-catching-up` with 207 events. That count belongs to the old record and is not a current backlog measurement.

A fresh `repo fleet mesh call g1-m21 status --json` showed daemon PID 16453 alive with a current heartbeat, but the activity was `sync-paused`, with `sync.enabled=false`, `intent=deliberate`, and rebaseline pending (`rebaseline=true`, `resynced=false`). The separate host telemetry view also marked the host offline using an older host sample. A live daemon therefore does not establish a fresh ready checkout or eligibility for fleet execution. This audit did not change fleet state or start work.

`repo fleet mesh reach --json` reported 19 reachable peers. Transport reachability does not itself admit an offload, and local worker readiness does not by itself establish whether a local caller can submit to a different ready worker. The origin-scoped fleet section timed out; the CLI has no origin-scoped offload section.
