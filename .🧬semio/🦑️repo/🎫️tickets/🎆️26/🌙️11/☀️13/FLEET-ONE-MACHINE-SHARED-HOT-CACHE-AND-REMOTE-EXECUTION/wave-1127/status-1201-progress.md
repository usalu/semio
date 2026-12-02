# 📊 Wave 1201 Progress (12/02 02:20)

Goal: workfleet ready end to end, fast for development, every worker-reported blocker gone.
**Verdict: not done.** 22 fixes landed since 12/01 01:15, and the fleet-wide blockers that stopped all progress are gone. Ready was 5 of 16 at the last census (12/01 15:00). The remaining main blocker is memory: the readiness workspace stage needs an ~8 GB plan on 16 GB workers, and two of its three cures have landed now (H418, H420; H422 next).

## Solved and live

| Blocker | Fix | Stage |
|---|---|---|
| All landings stalled 5.5 h (32-image cap, leaked test-sandbox images) | sweeper covers the short sandbox root, gate re-sweeps | H405 |
| **No worker could adopt new daemon code since 11/30 17:35** | self-check fixed, auto-convergence status | H415 |
| "Graph record format required; run reset" on 4 workers | rebuilt automatically | H408 |
| Dependency re-run loop (m02 169 attempts, m12) | partial links rebuild, bounded loop | H409 |
| m04 (Linux) native retirement bound | payload roots streamed | H429 |
| Cold rebuild herd on every key change | one builder per digest | H410 |
| Unfundable plans counted as failures | plan funding decisions | H416 |
| Coordinator never produced/published big plans | g1-server plan producer, lean publish pass | H418, H420 |
| Plan read memory: late-collected garbage | memory release at settle/seal | H428 |
| Content store 507 full | pin budget headroom | H414 |
| Cache server restarting every 15 min | restart scope | H400c |
| Graph-server read 8 h / 9.8 GB thrashing | bounded by host headroom, background priority | H433 |
| Live-red typecheck refused all landings | baseline-aware gate + typefix | H397, H412 |
| Warden CPU up to 54 % of a core | ~4x cheaper | H424 |
| 18 MB land logs | state-change wait lines | H407 |
| Replica conflicts lost | conflict ledger | H390 |
| False reds (helper files as tests), staged policy vs live schema | classifier, staged-schema validation | H417a, H419-schema |
| Dependent framework test crates drifting | family passes | H387d |

**Root cause of all capacity-timeout refusals 12/01 14:22–20:45:** the fleet cache server child leaks to ~11 GB footprint in ~30 min (hidden in swap; RSS showed 1.7 GB). A temporary watchdog contains it (restart-based, forbidden as a solution, deleted when the root fix lands); root fix H441 replaces the withdrawn H434. A phantom 3.5 GB capacity grant (5.5 days old) was also removed.

## In the landing train (priority)
H441 (cache server leak root fix) → H422 → H430 (tools stage) → H437 (stage-death attribution) → H406 (gates on fleet workers) → H384, H373, H398, H394, H341, H388, H382s2, H381, H421a/b, H417b/c, H419-policy, H413, r285 chain. Landing is still slow (20–50 min per try on the coordinator).

## Still open
1. Memory on workers (workspace stage) — H422 pending; re-census after it lands.
2. Cache server leak — H441 root fix; graph read heap retention — H442.
3. Coordinator OS daemons: fseventsd 53 GB, Spotlight 23 GB footprint — growth removed at the source (H440: leaked watchers, scratch trees on an unlogged/unindexed volume). User rule 12/02: no restarts.
4. Plan read memory per owner (8.3 GB / 621 owners) — dominant retainer not yet measured.
5. Landing throughput until H406 lands.

## Needs a person (does not block other work)
- g1-m05: power/network, Defender exclusion `C:\semio`, free disk on C:.
- g1-m09: never provisioned (`wave-1125/prompt-g1-m09.md` or retire).
- g1-m12: offline.

Handover for a new session: `HANDOVER-1201.md`. Log: `coordination.md` section "01:20 (12/01) WAVE 1201".
