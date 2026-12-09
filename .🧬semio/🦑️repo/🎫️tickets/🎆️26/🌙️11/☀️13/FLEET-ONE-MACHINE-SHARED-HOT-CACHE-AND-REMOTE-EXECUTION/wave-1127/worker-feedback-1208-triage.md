# 🧭 Worker Feedback 12/08 — Triage (03:30)

Source: the worker feedback round of 12/08 (≈15 worker reports, "clean long-term solutions" sections). Ranked by how many reports name it and by direct relevance to the goal (remote caching, remote execution, fleet blockers).

## Lane FB1 — Fleet offload actually absorbing work (remote execution) — named by ~11 reports
- Every worker ineligible: "the sealed implementation of this machine is not the one of its replica" (also seen in the AP1a2 land log 12/07 23:09: `typecheck: no fleet worker verified it (no-idle-machine …)`).
- Action upload timeout: content-addressed, chunked, resumable upload so actions reach the 50+ machines.
- Route demand > ~2 GB (cargo, graph plans, guest builds) off 16 GB hosts by default; remote failure classes actionable.

## Lane FB2 — Shared compiled-artifact cache (remote caching) — ~8 reports
- Fleet store missed the procedural component manifest; publish component + wasm artifacts per source hash on every successful build so agents only download.
- Prebuilt native repo generations keyed by source digest (49 machines each compile 25 min today).
- Never evict a referenced install generation (dispatch-native.json / current.json as GC roots).

## Lane FB3 — Launcher / native binary never bricks on contract drift — ~6 reports
- Namespace::Drifted route written but not built (📓️native-repo-handoff.md); self-describing refusal naming the seed installer.
- policy_holds compares the whole 137 KB capacity schema byte for byte → any wording edit invalidates every installed repo; compare a declared contract (Protocol constants + contractVersion) only.
- repo cargo check must work under drift (bootstrap path).

## Lane FB4 — Scheduler admission & liveness — ~9 reports
- Fleet ready sidecar run-many held the single compile slot ~2 h at ~10 % CPU without rustc (skipped the queue by its ready-stage claim): admit to the compile slot only at the compile phase.
- Liveness reclamation: orphaned (ppid 1) / dead pid / start-time mismatch grants and tickets; grant ends with its process tree; stale .upgrade/.attached markers.
- Pre-queue validation: `repo cargo -- check -p A -p B` across two Cargo workspaces waited 2 h then failed; multi `-p` test silently tested only the first package → resolve against workspaces before queueing, split or reject.
- Readiness supervisor competes with interactive agent builds on 16 GB hosts → automatic pause/priority.

## Lane FB5 — Graph service & promotion robustness — ~6 reports
- Graph service crash-loop: waiting runs must fail fast with the service's error, not spin for hours.
- Canary before promoting a sealed snapshot: start the graph service once against it; refuse promotion if it cannot start (would have caught three host-wide outages).
- "Import refused, replica settled" → exit 75 (live-tree churn) so retry wrappers absorb it.

## Lane FB6 — Declared generated inputs — ~3 reports
- generate-schema-index and stdio-preparation:prepare as dependsOn edges of every target reading their output (a 9 h build failed on a missing generated index).

## Already covered / in flight
- Apply read-back false failures + stale rebase merges: root cause sealed-loader reads, fixed (AP1a2 applied 00:43, AP5a/b/c queued).
- Worker stages built from torn live tree: SF2a (seal-wait) queued.
- Disk floor for cache images: CC1a landed 02:16.
- Learned typecheck sizing: TS1a/TY1i queued.
- Warden kill auditing: RB5a (external signal = unverified) being restaged.

## Out of scope for this goal (recorded, not dispatched)
Schema-first facet codegen, browser scenario generation, wasm sharding, fat-LTO for prototype builds, per-agent 🗑️generated subfolders, hardware baseline (32 GB build host / move fseventsd-heavy replication), replica three-way merge (CLAUDE.md mandates last-writer-wins replication; out of scope here).
