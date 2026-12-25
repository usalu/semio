# Cache server answered 401 during the outage of 24 December

## Facts
- From about 07:44 local the hub's own status requests got HTTP 401; `healthz` was not checked then. Coordinator found the root cause of the worker loss: the hub's nfsd frozen since 07:42:01 after a restart of nesessionmanager.
- Coordinator renewed the cache server at 07:51:43 (SIGTERM, new pid 59128 at 07:52:15). Authorized again by 07:55 (probes 404 = lookup miss).
- Refusal counts of the old process are lost: they are only readable through the signed status route, which it refused. Log excerpt: `cache-hits-outage-2026-12-24-server.log`.
- No request flood: 844 to 1,110 requests/s at 07:43 to 07:45 is below the 1,700 to 2,000/s of the half hour before (load profiles in the same log).
- A held client-side refusal (`.cache/f/remote-cache-client/refusal.json`, key `read`) blocked every signed read of the hub (blocker g1-server-1373, fleet-offload).

## Probable cause (from the code, not proven by counts)
`🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts`, `read()`: `readdir(<store>/v1/origins).catch(()=>[])` replaces the key view with an empty one when the store cannot be listed; a row whose registration read fails becomes `pending`. Every origin, the hub included, is then unknown and gets 401. The registry is re-read every 5 s.

## Why nothing rang
`/healthz` answers `ok` without looking at authorisation or the registry, and no finding was observed for refusals by a server that keeps answering.

## Proposed fix (not staged yet)
1. A failed listing or read keeps the previous view; only a successful listing that lacks an origin removes it.
2. An empty registry is reported by the status and `healthz` as degraded, and raises a finding.
3. Client holds keyed by audience and server URL (fleet-offload's idea).
