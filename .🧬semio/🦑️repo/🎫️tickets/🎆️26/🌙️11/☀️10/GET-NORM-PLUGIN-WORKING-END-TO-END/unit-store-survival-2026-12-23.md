# Unit store: does the same variant hit, and do entries survive (2026-12-23)

Read only. Sources: `.cache/b/r/m/u/{x,y,e,retention.jsonl}`, `~/.cache/semio/cas/v1`.

## Same variant hits
- Lane rows since 22 23:00 on keys already seen: 1424 local hits, 76 fleet hits, 276 misses (84 % hit), nearly all in the pilot window.
- No two norm runs with equal features exist yet: pilot and small share a key in 27 of 595 crates, pilot and large in 0 of 486, small and large in 0 of 482.

## Local store drops entries within hours
| published in | keys | gone locally now | gone and uploaded | gone, never uploaded |
| --- | --- | --- | --- | --- |
| pilot (23:40-00:40) | 937 | 624 | 507 | 117 |
| EN 1995 small | 1226 | 108 | 107 | 1 |
| EN 1995 large | 496 | 0 | 0 | 0 |

- Cause: capacity collector of the host store (`y/evictions.jsonl`, role collector: 118, 927, 447, 37, 1 entries between 23:37 and 01:24), not retention (last pass 22 23:09).
- `~/.cache/semio/cas/v1/r/cache-host.json` registers this Mac as `cache-host` (expires 7 days after renewal). Reserve floor 24 GiB. At 23:22 free room was 13.4 GiB, so the cap in force was the minimum 1 GiB while the proportional cap was 10.8 GiB and the store held 11 GiB (`guard-collections.jsonl`). Inference: the later collector passes ran under the same rule (the eviction rows do not record the cap).
- Now: 16.3 GB, 5717 unit entries, all "held".

## Fleet store drops entries too
- 103 second lookups answered "absent" for a remote key that this Mac had uploaded earlier (example: uploaded 22 20:05, absent 23:55), same slot and remote key. The uploader logged "the fleet cache is full" 19-21 h.
- Uploads deferred while the fleet breaker is down stay in the spool; an entry evicted or retired before the drain is lost in both stores.

## Retention rule (risk, no effect on the EN 1995 runs)
- Declared entries are judged against the live workspace, not `~/norm-frozen`: a differing source is `edited`, every consumer `extern`; both are removed after 10 minutes of grace. 1434 of 1434 EN 1995 entries still match the live tree.

## Proposal: nearest hint (low priority, not built)
`explainFleetMissV1` takes the first four slot keys and prefers another origin, so an entry of an old contract version can win.
1. Sort the slot rows by `storedAtMs` descending before `slice(0,4)`.
2. Rank: same `determinism` component as the own key, then fewest differing components, then newest; origin only as the last tie break.
3. When no candidate has the own `determinism`, print "no stored unit of this contract version" in place of a difference list.
Diagnostic only: the key and the lookup are unchanged.

## Role entry of a test removed (coordinator, 23 Dec)

`~/.cache/semio/cas/v1/r/cache-host.json` was a leftover of a test run (written once, 22 Dec 11:15:48, never renewed; no cache server listens on this Mac). It raised the reserve from 16 to 24 GiB. Moved to `cas-role-cache-host-removed-2026-12-23.json` in this ticket. To restore it, copy it back under its old name.
