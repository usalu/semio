# CAC: cache refusals and offload (12/11 Midday)

## Findings
1. **Unauthorized (401), 260k/24h**: counters are 0 in the last 60 min, so this is history, not live. The server's live gate (`remote-cache status` -> server.fleet) shows `denied: {retired: 34338}` since its 11:48 start and nothing else: the gate refuses signed requests of origins that have a `retired.json` with `retired:true`. Nine origins are retired (g1-m02, m08, m10, m11, m12, m14, m15, m16, m18; m07 was re-admitted). Those records were written by the replica (SW lane, "stale-base-write ... paused until it runs the stale-base guard"). The cache gate reused that replica pause as a full credential revocation, so exactly the machines that are paused (and need prebuilt units to repair themselves) lost cache reads and kept hammering the server (every request a 401, no benefit).
2. **Unreachable, 85k/24h, 22 per 15 min**: server reachable and authorised from g1-server (probe 8-13 ms, endpoint from fleet-facts generation 13, fresh). Live refusals come from workers (g1-m03: 22/15 min). m03 shares its host name with offline g1-m19 (`repo fleet hostname apply` pending), its repo-mcp stage fails "tool dispatch exit 1", and its fleet agent is old code. Not fixed here: needs an operator action on m03 (hostname apply, code install). No evidence of stale endpoint discovery (single endpoint 192.168.178.70:6094, both daemons restarted 11:48).
3. **Unmapped-path offload**: only 5 in 24h in the rates window (the 3,566 is the cumulative offload ledger). Not the top cause; the declines are `local-slot`/`cheap` (policy, correct) and `infrastructure` 1,372 + `not-portable` 881. Offload 0 right now = 0 of 18 workers ready, not path mapping.

## Done
- `remote-cache/🛰️fleet/🪪️identity/🟦️.ts` `createFleetRegistryV1.readOrigin`: a retired origin keeps only its `cache-read` key (status stays `retired`); every other role (writes, submit, admin) is still refused with reason `retired`. Docstring updated.
- Test `🧪️tests/🟦️.ts`: retire test now asserts write refused `retired`, read ok, re-admit restores. Also fixed a deterministic false failure in the forged-signature test (flipping the last base64url char only changed unused padding bits; now flips the first char).

## Verified-by
Retire/readmit test passed in the first run (9 of 10 passed; the one failure was the forged-signature test above, pre-existing and unrelated). Re-run after the test fix: identity test file 10 pass, 0 fail (15.8 s).

## Not done
- Install needed: the cache server daemon must restart to apply (INSTALL REQUEST CAC).
- m03 hostname dedupe and code upgrade (operator/WRK lane).
- Workers without signing (`SEMIO_REMOTE_CACHE_SIGNED`) were not audited on remote machines.
