# 🗂️ Feedback Wave 2026-12-10 — Triage To Lanes

| Lane | Model | Feedback item(s) | Live symptom it removes |
|---|---|---|---|
| BR | Sonnet | Atomic API changes / compile-drift gate | 8 broken root-workspace crates in fleet health |
| RM | Sonnet | Fleet runs last green generation; install never blocked by unrelated crates | 7 workers looping in `repo-mcp` stage |
| RB | Sonnet | Replica change-feed health | ~1.4 M events backlog on every replica (vcs 60%) |
| RC | Sonnet | Shared remote build cache; fleet offload default; closed refusal reasons | `cache.remote.refused` 15k/15 min, offload fleet=0 |
| VP | Sonnet | (closure of 12/09 lanes) | TC/CJ/FE/DF/WM/DB work written but unverified |
| FS | Sonnet | Fail-fast surfacing; test-by-name fails on 0 matches | hours of log grepping |
| RD | Sonnet | Supervised launches; readiness records; agent-safe service lifecycle | dev servers dying silently |
| TC2 | Sonnet | TCC consent probes, stall detection, stable signed identity, caches outside ~/Documents | consent stalls of hours |
| DG | Sonnet | Replica mass-deletion guard, wiped-root detector, 24 h trash, delete audit log | worktree wipes |
| LK | Sonnet | Lock self-heal before queueing; lock refresh in dependency edit; derived members | stale locks; doctor `dependencies.inputs-newer` |
| AU | Haiku | Verified audits only | ranked per-worker blocker census (`census-1210.md`) |
| HL | Haiku | Doctor check for leaking daemons; never-index volumes | host load 40–47 on 10 cores |

Deferred (structural, not blocking today): workspace merge, warm compile daemon, crate splits at fat-LTO boundary, sharded browser matrix, test hooks in browser harness, Windows worker crash defaults (no Windows workers here).
