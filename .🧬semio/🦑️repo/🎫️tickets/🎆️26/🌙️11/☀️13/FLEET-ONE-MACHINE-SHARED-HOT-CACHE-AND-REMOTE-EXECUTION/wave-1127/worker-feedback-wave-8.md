# 📬 Worker Feedback Wave 8 (11/30 13:2x)

Twelve worker reports. Each proposal mapped to existing work (LIVE / STAGED) or a new lane.

## Already live or staged

| Proposal | Status |
|---|---|
| Frozen source snapshots for builds/gates; restart only on own inputs; own lock writes | LIVE H332 (cargo, test, test-file, typecheck); run/run-many open (follow-up) |
| Merge identical runs, priorities, fair queue, top priority | LIVE H333 |
| Fleet first / offload by default / learned capacity / no blind wait | STAGED H355 (stage-2 LIVE), H373 Rust gate sharding |
| Measured memory reservations (2.6 GB asked, 0.5–1.4 used) | LIVE H355 stage-2 (gates), STAGED H339 (warden) |
| Merge ~165 bim test crates; shared test host | STAGED H334 + H369 |
| Crate size/memory budget at edit time | LIVE H340 |
| Typed waits, no silent stalls, name the stuck step | STAGED H342/H347 |
| Graph plan published per tree revision; fleet-served graph | LIVE H337 (exchange, slice); wire LIVE |
| Per-variant minimal launch | STAGED H344 |
| Compiler wrapper over 2000 files (cache off) | LIVE H362/s2 |
| Build output/logs outside the replicated tree | LIVE H336 (central run records) |
| Orphaned build tools | STAGED H335 |
| Raw debug prints | STAGED H341 ([DEBUG]); TEMPDIAG/TRACE → H388 |
| Overlay folders on full copies | H379 (clones on checkout volume) |

## New lanes (wave 8)

| Lane | Theme | Proposals |
|---|---|---|
| H381 | Sealed repo-tool release | run the build tool from a sealed, tested copy of itself; versioned launcher/tool releases; no tool state in the source tree |
| H382 | Pre-replication compile check | check affected TS/crates before a peer edit replicates; name the editor; half-landed edits killed pipelines |
| H383 | Bounded, resumable graph planner | memory + time limit, resume from saved progress, fast lane for small plans, keep finished results of unchanged inputs across generations, import check before a long read |
| H384 | Test time budgets count running time only | capacity waits must not consume a test's timeout; per-test reported budgets |
| H385 | Kill/decline/hold ledger + per-agent identity | record every kill/decline/hold with its rule; scheduling identity per sub-agent; one scratch dir per agent |
| H386 | `repo cargo test -p <crate>` for every crate | per-crate check without the graph plan (xlsx-base "unknown") |
| H387 | Periodic compile of framework test crates and native-only crates | API change compiles dependent family test workspaces; nightly check |
| H388 | Lint TEMPDIAG/TRACE/raw debug prints; debug output behind an off-by-default flag | extends H341 |
| H389 | Leased dev server per agent | restarting the shared server wiped others' runs |
| H390 | Replica conflict reporting | report a conflict to the writing agent instead of moving its file to lost |
| H391 | Fleet automation yields to release builds; cache-image size ≤ 32 GiB; tools outside disposable images; overlay cleanup when checkout goes | fleet hygiene |

## Later waves (large refactors)

Editor behind one non-generic boundary + shared framework component; split Draw/CAD/requester wasm; native browser-mirroring harness under the 64-step budget; journey rows on fresh pages; stable UI test contracts; generated test client and grouped mutation dispatch; audit of loosened assertions; acceptance.sh as repo target; graph-free build as repo target; Windows content-addressed cache; macOS consent at provisioning (USER ACTION on each worker).
