# 🧭️ Wave 12/10 Summary (draft, coordinator)

Sources: `coordination.md` (## Wave 12/10) and every `result-*.md` in this folder.

## Measured speedups

| What | Before | After | Source |
|---|---|---|---|
| Graph service connect, cold | 601 s stall, exit 1 | ~160 s | result-gw.md |
| Graph service connect, warm | never warm | 0 s | result-gw.md |
| `repo test-file` | 78–85 s | 29–39 s | result-sc.md |
| Lane clone / prune | 316 s / 101.6 s | 13.5 s / constant | result-sc.md |
| Capacity queue waits | 10–40 min | ≤ 220 s, with ETA | result-cq.md |
| Cargo check (A/B, 81 units) | 68 s, 1 job | 19 s, 10 jobs | result-cs.md |
| Pool sizing memory read | 254–2711 MB | 15354 MB (walk farm 0–3 → 8, owner pool 0 → 9) | result-fm.md |

Not measured yet: cold/warm `select` end to end (GW), replica backlog drain, fleet disk recovery.

## Lane status

| Lane | Fixed | Live |
|---|---|---|
| BS | staleness publication, staged complete upgrade, bridge snapshot, first-share ≤ 120 s, share logging | g1-server; old workers on next restart |
| SV | supervisor directive channel in boot.mjs v14, load-scaled self-test | g1-server |
| SW | stale-base guard, publish floor 2, quarantine verb, corrected stale-content rule | installed (flights 5–11) |
| LR | restored lost genuine work, ramp-slot test, publisher tests, raster test compiles | installed (10/11) |
| IN2 | flights 5, 7, 9, 10, 11; install leaves graph service running; green receipt outcomes | live |
| GW | service identity/reuse, partial memos, walk farm sizing, heavy-child symlink fix | promoted 11:06 |
| FM | one available-memory reader; Bun non-ASCII specifier repair; owner-pool one-process state | promoted |
| FC | graph headroom refusal, unauthorized stop, early-wave test semantics | installed |
| CS | `load.perCoreCeiling` 2 → 4 | live policy |
| CQ, SC, RT, RA, PG, MC, DR, VP, FB, LA | see result files | see result files |

## Open items

See each result file's "Not done" section; tracked by lanes TF (residual tests), CS (elastic job grants, idle-grant reclamation, profile-change guard), GW (cold/warm select, seed persistence, analysis-store misses).

## Human steps required

Old-code workers cannot be restarted remotely (no trigger their old daemon honours, result-bs.md / result-sv.md). Each needs one daemon restart (kill the pid in `<root>/.cache/f/daemon.lock`; launchd/supervisor respawns, then the bridge snapshot and staged upgrade take over):

- g1-m18 (result-sv.md)
- g1-m02, g1-m10, g1-m15, g1-m16 (partial upgrade failed self-check)
- g1-m05, g1-m08, g1-m12 (never upgraded; m05 is Windows per census-1210.md)
- g1-m06, g1-m17, g1-m11, g1-m14, g1-m07, g1-m03 (old stage)

Offline: g1-m01, g1-m04, g1-m13, g1-m19; g1-m09 never enrolled (census-1210.md, result-fb.md).
