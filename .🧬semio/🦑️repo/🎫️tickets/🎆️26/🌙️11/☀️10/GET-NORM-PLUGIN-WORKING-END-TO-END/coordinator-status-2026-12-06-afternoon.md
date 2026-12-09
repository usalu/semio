# Norm end-to-end — coordinator status, December 6, 2026, 16:00 CET

This updates [the night status](coordinator-status-2026-12-06-night.md) and [the evening status](coordinator-status-2026-12-05-evening.md).

## Progress

### Verified (unchanged since the night status)
- **Prototype cohort, all 15 standards.** The browser route suite passes in English and German.
- **EN 1992 joint Apply/Undo with selection by check id.** Utilisation goes 1468% → 97% → 1468%.
- **Python oracle side of the `.feature` sweep.** 3088/3099 scenarios passed in-process; the remaining 11 have since been fixed by hand derivation.
- **EN 1991 catalogue parity:** 694/694.
- **EN 1990 editor.**
- **App-surface and results-config:** 48 + 7.

### Verified since the night status
- **Repo tooling.**
  - `semio-framework-repo-cli` compiles.
  - `agent-sessions` passes 9/9, which verifies the Rust half of the `SEMIO_AGENT` precedence fix.
  - The host-capacity TS suite passes 809/809 across 122 files.
- **TS mirrors.**
  - Paid-graph and fixed-scope charging are restored in both languages.
  - The format-5 grant fingerprint is recorded.
  - The `graph-paid` fixture is shared by TS and Rust.
- **Stage memory admission.** `wasm-opt` and the other post-link stages are now admitted against the job's memory grant, and a warden-killed stage requeues instead of failing the pass. 7 + 11 tests pass. [report](wasm-opt-stage-memory-2026-12-06.md)
- **Warden.** It no longer cancels queued `repo` drivers: the scheduler ticket and the door both hold a warden claim. The fix is promoted. [report](warden-queued-drivers-2026-12-06.md)
- **Sealed loader.**
  - It streams the snapshot instead of holding 47 MB per door. A door's footprint dropped from about 333 MB to about 187 MB.
  - The door also stopped importing the snapshot machinery for light commands.
  - Promoted.
- **Sealed pins.** A live waiter's pin survives promotion and GC. A dead owner's pin is never handed out, and loader retention follows the pin roots. [report](sealed-pin-retention-2026-12-06.md)
- **Pre-existing failures fixed.**
  - 3 tsc errors.
  - Portable job-control assertions.
  - All test oracles resolve the locked Python, so the system 3.9 fallback is gone.
  - Deterministic lock-stall and handover tests.
  - TS honours the corpus lineage.

  [tsc](tsc-preexisting-errors-2026-12-06.md), [host-capacity](host-capacity-test-failures-2026-12-06.md)
- **`repo` launcher.** It was rebuilt for the neutral-consumer dependency bindings, after `repo` failed everywhere with "exact managed workspace Source binding required". The stale seed binary was replaced too. [report](repo-launcher-neutral-consumer-2026-12-06.md)
- **Numeric fixes.** The oracle side passes 289 + 164 + 126. [numeric](numeric-discrepancies-2026-12-06.md)

### In flight
| Item | State | Expected |
|---|---|---|
| Release cohort plus 15-route en/de suite plus independence | Attempt 3 failed at admission on the runtime-entry capture regression (`Closed captured runtime entry command required`). Attempt 2 compiled all 1824 units and staged 5/5 components, then `wasm-opt` was warden-killed; that is fixed now. | 2–3 h after the capture fix lands (units are cached) |
| Runtime-entry capture regression | Assigned to the promoting agent as top priority, together with `repo test-file` refusing every path ("File is outside the checkout") | 1–2 h |
| Live preview 6033 | **Hung**: it listens but doesn't answer, and its esbuild child has spun for 14 h. An agent is restoring it and fixing the spin, plus adding a liveness check. | < 1 h |
| 14 editor workspaces | Two workers plus a retry lane, with 1536 MB outer grants. EN 1992 is at 52/54 before the marker fixes. VDI 3805 is at 29/35: 3 failures fixed in source, and the stored derived `CatalogIndex` is being removed for the undo failure. | 8–16 h (host-bound) |
| Clock-fix framework tests | Repeatedly blocked by tooling faults (partition pin, warden, grant size) | with the next clean run |
| Window native suite | 11/16. Third diagnostic run is compiling. Pooled primary-box design approved. | long pole, 12 h+ |
| `.feature` Rust subject side, numeric Rust tests, scene cases (11 left) | Queued behind the release build | after the release build |
| Full native `repo` install (`mcp` and `ticket` verbs) | Blocked by the capture regression and memory | after both |

**Realistic finish.** The end-to-end user path (build → serve → 15 routes × 2 locales) depends on the capture fix plus one release run, so this evening. The native editor and window depth is ~1 day on this host.

## Problems faced and fixed today (infrastructure first, then Norm)
1. **`repo` broken everywhere.** A dependency sync wrote neutral-consumer bindings that the installed Go launcher predated. I rebuilt the launcher with the official overlay recipe and reinstalled the seed.
2. **Release build starved and then killed.**
   - It waited 2.6 h for an unneeded 4096 MB grant, while measured peaks are 1.56 GB. I cut it to 3072 MB.
   - Then 5 `wasm-opt` stages ran at once and the warden killed one at 4.1 GB. I added stage memory admission and requeue, and the next run uses a 4608 MB grant.
3. **Warden killing queued drivers.** The repo scheduler queue was invisible to the warden, so it cancelled waiting drivers of about 550 MB as unadmitted. That caused the silent exit 130/137 across many agents. Fixed and promoted.
4. **Queued drivers too heavy.** Every door held the 47 MB snapshot, about 330 MB footprint per waiting job. A streaming loader brought it to about 187 MB.
5. **Sealed pin gaps.** Dead-owner pins were handed out, and loaders were retained by receipt instead of by root. Fixed.
6. **Compiler image headroom.** The release build needed 10 GiB. I ran `repo cache gc`, and the disk reclaim recovered on its own.
7. **Overload management.**
   - I stopped stale or duplicate work: a 31 h old EN 1998 verification loop, a duplicate repo-cli check, a mistimed native install, 5 dead watchers and a leftover `sleep`.
   - I throttled the editor and sweep lanes so that memory reached the critical path.
8. **Norm-specific.**
   - EN 1992 bless write-back and DSL drift.
   - Diagram marker law, fixed at the source with no blanket normalisation.
   - VDI 3805 palette, scaled bench, and derived-index removal.
   - Fixture clock: logical time in fixtures, so a slow host can't fail a law test.

**My own mistakes today:**
- an oversized grant;
- a 90-min timeout that killed an install;
- advising 1024 MB outer grants when the floor is 1262 MB;
- an exit-line miscount.

All were corrected within minutes.

## Resources
- **Agents.** 9–11 concurrent Sonnet agents, each owning one stream, plus throwaway diagnostic agents. Critical-path jobs are lifted with `repo scheduler prioritize`. Haiku isn't used right now, because the open work is root-cause fixing, not read-only auditing.
- **Memory is the binding constraint all day.** Load ran 3–30 on 10 cores with 8–10 GB swap, and spare often went negative.
  - More agents would make it slower. Each queued repo job cost 300–550 MB before it did any work, and that cost is now about 187 MB.
  - CPU is under-used whenever memory gates units.
- **Fleet.** Not usable for these jobs. This host's fleet worker even queues a 4 GB request of its own.
- **Fast path.** I found and spread a fast path: TS tests run directly with the pinned bun, in seconds and without the capacity queue.

## Anticipated
- **Shared-tree races.** More regressions from other machines' in-flight tooling edits that get promoted into everyone's door (today: neutral consumer, sealed live-mode removal, capture). Each one blocks all agents for 30–120 min.
- **Long builds.** Editor workspaces stay 1–3 h per cold build. Expect retries on tooling faults.
- **VDI 3805 index removal.** A wide schema change across codecs, twins and ~54 fixtures. Risk of a half-landed state, so it is done in one pass.
- **Human review still needed.** NDP rows flagged unverified: 38 rows plus γ_Mf = 1.35.

## Clean, long-term speed improvements (ranked)
1. **Gate promotion on dependents.** Promotion of the sealed door should run the door's own contract suite: runtime-entry capture, test-file path resolution, a cargo door smoke and a script-route smoke. A failure keeps the old pointer. Today three regressions reached every agent within minutes of a promotion.
2. **One resource model and one admission path for everything.** Units, stages, drivers, services, the fleet worker and the warden should all go through it. Most of today's lost hours came from subsystems disagreeing:
   - the scheduler queue invisible to the warden;
   - stages outside the memory budget;
   - an outer-grant floor of 1262 that no caller knew;
   - grants sized by guess instead of a learned peak.

   Learned per-target peaks should size grants automatically.
3. **Thin queued clients.** A waiting job should cost tens of MB, not hundreds. That means a "wait-only" entry with its own small closure, or a resident service that holds the queue on behalf of thin clients. On a 16 GB host this alone roughly doubles useful concurrency.
4. **One workspace for all Norm artifacts.** 15 cold editor builds become one warm build. Today each editor test is 1–3 h of mostly duplicate dependency compilation.
5. **Fast lanes first.**
   - Make "pinned bun direct" the default for pure TS tests.
   - Run oracle passes in-process.
   - Make `cargo check` per crate the first gate.
   - Keep full cargo test runs as the confirming lane.

   The fast lanes give verdicts in seconds to minutes instead of hours.
6. **Self-describing job results.** Every long job should end in one structured verdict file: exit, cause class (test, compile, tooling, warden, capacity) and the binding constraint. Agents then don't need ad-hoc watchers or log greps, and stale or duplicate monitors stop. Retries become declarative: retry only tooling, warden and capacity outcomes.
7. **Services with liveness.** Long-running servers (the preview, MCP, the graph service) need a heartbeat and a supervised restart. Today the preview hung silently for hours.
8. **Derived state never persisted** (the VDI 3805 `CatalogIndex` lesson). Enforce it with a schema law: fields marked derived are rejected by the snapshot codecs.
9. **Agent ergonomics.**
   - Automatic distinct `SEMIO_AGENT` per sub-agent.
   - Per-agent `🗑️generated` subfolders.
   - A standard "run long job" helper that applies the correct outer grant, retry policy and verdict file.
   - A documented minimum grant per operation, read from the schema.
10. **Bounded budgets everywhere.** Every wait or long step needs a timeout plus progress, with a distinct "no verdict" classification.
