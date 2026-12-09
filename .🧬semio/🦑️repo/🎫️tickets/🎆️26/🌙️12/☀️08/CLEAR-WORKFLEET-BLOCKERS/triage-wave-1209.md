# 🧭 Feedback Wave 2026-12-09 — Triage For Fleet Productivity

Ranked by fleet impact (workers stuck in `repo-mcp` stage is the dominant loss).

| # | Item | Lane |
|---|---|---|
| 1 | Fleet runs the **last green generation**; install never blocked by unrelated crates; new generation only when it compiles | LGN (new) |
| 2 | **Versioned journal events**, no replica deadlock on newer shape; code updates on a channel old readers parse (m03 stuck cursor) | RJ (extended) |
| 3 | **Replica delete breaker** + wiped-worktree detector + 24 h content-addressed trash | DB (new) |
| 4 | Cache images **≤ 32 GiB shards** so in-image eviction returns host blocks; retired images detached | DF (after detach) + IN (Rust planner patch) |
| 5 | Mounted images created with `.fseventsd/no_log` + `.metadata_never_index`; doctor check for fseventsd/mds leaks | FE (new) |
| 6 | **Durable command journal**: every run finalizes its record, gc included (no eternal "running") | CJ (new) |
| 7 | **TCC**: consent probe on every door + stall detection; caches out of `~/Documents`; stable signed identity | TC (new) |
| 8 | Cargo members / locks **derived from declarations**; lock regenerated before queueing on membership drift | WM (new) |
| 9 | Fail-fast surfacing: run summary names first failing task + first error line | FS (new) |
| 10 | Fleet failure census (read-only) to rank remaining blockers | AU (Haiku) |

Deferred (large, not fleet-blocking today): shared remote artifact cache across fleet, warm compile daemon, workspace merge, sharded browser matrix, crate-boundary redesign, test-hook harness.
