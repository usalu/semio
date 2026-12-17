# Scheduler has no worker registrations

## Observed
- Scheduler (started 14:14:54Z after a code-change restart; `workers: []`, "workers re-registered 0") is healthy; its refusal is truthful.
- Every build-agent log (g1-server, g1-m03, g1-m14, g1-m20) repeats every 15 s:
  `joining http://192.168.178.70:8981 without a worker: the cache partition of the worker home is not attached yet (invalid caching.storage.the-partition-is-not-attached-so-the {"partition":"dependencies","id":"remote-execution-worker"})`.
- Agents therefore join as load reporters only (`worker:false`); no registration is ever sent.

## Root cause
`cacheAreaHomeV1` (library/caching/storage/ledger) on darwin required the partition mount (`<partition>/m`) to be on a different device than its parent, i.e. an attached disk image. The dependencies partition is now a directory partition (anchor `fixed.dir`, `kind: directory-partition`, no image), so mount and parent share a device and the home was always refused as "detached". `agent/🟦️.ts` maps that to `partition-detached` and withholds the worker.
Not the cause: stale scheduler code/state, trust/signature, registration paths, the 12:34-15:11 ready crash loop (separate, fixed).

## Fix
- `cacheAreaHomeV1`: on darwin a partition is attached when the device differs OR the anchor file named by `nativeDirectoryProtocolV1().anchor` exists beside the mount directory.
- Regression case added to `ledger/tests/home` fixtures ("anchored directory partition without attached image" -> home on darwin). 3/3 pass.
- No sidecar was booted out; sidecars pick up the edit through the replica supervisor's code-change role restarts (agent: after quiet period).

## Verification
See final report of the session (fleet_run_typecheck on g1-m14).

## Result after fix (15:15-15:21Z)
- g1-server agent restarted on the edit and logged `worker registered: 6c785a9e-...`; scheduler now knows workers g1-m02, g1-m03, g1-m07, g1-m15, g1-m20, g1-server (was none).
- `worker-registration-missing` is gone. Typecheck on g1-m14: `worker-unknown` (not ready: native stage `image-host-free-insufficient`, a separate failure). On g1-m03 and g1-m20: `worker-checkout-unavailable` (no ready checkout candidate), a next, separate blocker (checkout/snapshot readiness), not investigated here.
- Remaining per `fleet why-not-ready`: m02 rustup, m14 native key, m15 lease db, m16 case-sensitive FS, m17 registry handoff; m09/server have no readiness record.
