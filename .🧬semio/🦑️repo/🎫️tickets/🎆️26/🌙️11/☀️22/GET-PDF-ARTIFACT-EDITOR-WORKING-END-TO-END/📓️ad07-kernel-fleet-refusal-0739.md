# ad07 Kernel Fleet Refusal

The first descriptor attempt’s exact failing `semio_framework_kernel` unit key was `c5660c33b2530f4dd6435d0c27f40eab9b25bcf2ba83803fee6b95fda5a5f5f3`, PID 35161, lane `qb65096`. Both optional fleet offers ended before dispatch: the offload journal records `infrastructure`, `the cache health endpoint returned HTTP 503`, 14,178 ms and 14,197 ms. They are fresh health responses rather than `memo` outcomes; neither an eligible worker nor SDK nor unit execution was reached. The local growth wait subsequently ended status 75 / typed admission tempfail. The exact source of the HTTP response beyond the resolved health endpoint is not established by this journal.

The existing offload owner `…/🚀️offload/🟦️.ts:195–207` deliberately checks cache health and returns a typed infrastructure refusal before action dispatch when it is unhealthy. The observed refusal is consistent with that guard, not proof of an implementation defect. No safe basis to relax the check, alter transport, or start a competing build was found. The existing retained descriptor retry is already active under its same held product lane; it may progress if capacity or service health becomes available.

Read-only evidence: `20261221T073839528Z-48856-xuvw9n`, `20261221T073904200Z-50530-d4a1gw`, and active `playground-retained-ad07-0557.log`. No process, policy, source or cache mutation was made.

## Second Attempt and Read-Only Service Status

The second descriptor attempt used the same kernel unit key and lane, wrapper PID 91048. Its two fresh offload probes again failed with HTTP 503 after 14,147 ms and 14,098 ms; the lane records status 75 at 1797839459729. No action was dispatched.

The documented `repo remote-cache status` connector reported all three protocol probes reachable but HTTP 503 and its server status query likewise HTTP 503; server detail was unavailable. The endpoint and instance resolved from fleet facts generation 13, marked stale. This corroborates the current endpoint-level fault but does not identify whether the origin or an intermediate proxy generated the response. The fleet `sources` section separately reported its fleet source connection refused; that is not proof of the cache response origin. The local CAS status remained readable. No secrets were printed or inspected, and no service, policy, source or process was changed. Evidence: `20261221T075100291Z-2592-yzibjk` and read-only Repo MCP `remote_cache_status` / `fleet_status` snapshots.
