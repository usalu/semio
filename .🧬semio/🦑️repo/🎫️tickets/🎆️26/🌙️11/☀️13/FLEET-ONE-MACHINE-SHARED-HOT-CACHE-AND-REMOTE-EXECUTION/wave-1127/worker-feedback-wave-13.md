# 📬 Worker Feedback Wave 13 (12/04 23:12)

The user forwarded six worker reports on 12/04:
- P3D long-term priorities
- GIS acceptance development speed
- Draw development-speed roadmap
- XLSX/Office development-speed priorities
- Semio Play progress and build speed
- general long-term proposals (Hub/reset, note/stdio)

The user's instruction: put all effort into the most important blockers, with clean long-term solutions only.

## Did wave 11/12 reach the workers? Partly.
- **Landed 12/04:**
  - C1c, H488b, BI1, BC1b, UC1, C2b, W3d
  - LS1c: the scheduler lost-runner fix
  - TO1, L13d, TO2e
  - RG1b
  - TRc: train throughput
  - L14
- **In flight:**
  - B174648: FR1c, H481d, H388f4c, SR2e, H440g, N7d
  - B214845: SG1, FO1, LC1, LT1b, TY1d, RG2b
- **Still queued:** U6d, N4d, N4b, D1, SA1d, A1d, A2e, J1b, J2c, N2d, N6, N7e, M2c.
  - All are prechecked; the queue has about 75 lines.
- **Train fixes found today:**
  - LC1: the Rust gate used the live tree, so live churn voided hour-long runs.
  - FO1: offload probe, upload deadline and the CAS bound 413.
  - GVF1: silent gate verdicts.
  - CL1: the closures harness, which caused 4 live reds.
  - WC1: only 1 of 15 workers was compatible (running).
- The reports confirm the same root causes from the worker side. Fleet cache and REAPI were unreachable all day, and 0 ready / 0 idle workers was typical.

## Themes (wave 13), ranked by hours lost across reports

| Rank | Theme | Reports | Existing | Lane |
|---|---|---|---|---|
| 1 | **Snapshot means snapshot end to end.** One immutable source generation, from planning through task execution and every compiler pass. Live is consulted only at publish, by compare-and-swap. Typed drift outcomes: lock graph drift vs file edit, the exact path, digest and cut. Preflight waits are scoped to the selected inputs only. | P3D 1, GIS 1, GIS "publish coherent", GIS "scope preflight", GIS lock drift, Play `snapshot-changed: {}`, Proposals | N1 landed (pinning), LC1 (gate) | **SC1** |
| 2 | **One memory model.** A typed host observation (raw, reclaimable, pressure, sample age) shared by scheduler, broker, warden, linker and fleet. Every wait names its dimension, phase, prev→requested and binding reason, and has a provable exit. Phase reservations for compile, link, serve and AOT. Critical-path reservation instead of preempting the release. | Draw 1, Play (raw vs reclaim 4,195/6,572), GIS 4, XLSX 3, P3D 2, Proposals | N2d, A1d (backfill), G1e queued | **MM1** |
| 3 | **Compiler forecast keyed by canonical invocation identity:** profile, LTO, cgu, flags and target. Durable measurement ledger outside recyclable images. Cancellation lower bound persists across retries. Bounded history refresh between stages. | GIS (TXT 5.5→6.9 GiB), Play (nominal-release forecast, ledger lost with image) | A2e, H447d queued | **MM2** (stacks on A2e/H447d) |
| 4 | **Verified resumable stage outputs.** Every prerequisite and component pass has a durable result keyed by source closure, lock, toolchain, profile and upstream digests, verified on restore. The collector never retires a just-failed run's warm units before its retry. | Play (3 h prerequisites repeated, Flow lane retired), Draw 2, P3D 3, GIS warm shard | — | **RR1** |
| 5 | **Durable job handle and one timeline per run.** Reattach and cancel by job ID from any agent. Phases are queue, admission, prepare, compile, link, publish and browser. Typed terminal causes, first actionable diagnostic, owner tag in capacity status. | Draw 5, XLSX 4, P3D 5, GIS 5, Proposals | D1 queued (first diagnostic) | **JH1** |
| 6 | **Fleet test truth.** A worker is admitted only when it proves the selected capability, such as the managed Rust toolchain. A skipped result must never aggregate as passed. Batch one source proof for parallel dispatch. | GIS (1 h skipped labelled passed), Play | WC1 running | **FV1** |
| 7 | **Policy hot reload in long-lived processes.** Broker, scheduler and resident servers adopt new admission and policy code on a digest change at a safe boundary, as the warden already does. Fixes reach multi-hour builds and the cache sidecar without restarts. | Proposals, Play (edit-health handover), FO1 (sidecar) | warden only | **HR1** |
| 8 | Early cheap gates: scoped cargo preflight via `admitCargoSelectionV1`, `#[path]`-aware limits, per-crate check, every refusal in one pass | GIS 2, Proposals | SA1d queued | SA1d |
| 9 | Production exports live in `*-tests` crates (deflate-tests, txt-tests, pdf-tests-2, LAS); codec contracts are mixed with plugin registration | GIS, Play | N9b | **TC3** audit (Haiku) |
| 10 | Idle git fsmonitor daemon holding 2–4 GiB; agents stop it by hand at least 4 times | Play | — | in **MM1** (attribution) |
| 11 | Light commands (syntax, manifest, format) have an install-free health path and do not take capacity | GIS | — | backlog |
| 12 | Package carving (Energy 8 GiB units, stdio member expansion, note/stdio finals) | Play, P3D | carving entries | product owners |
