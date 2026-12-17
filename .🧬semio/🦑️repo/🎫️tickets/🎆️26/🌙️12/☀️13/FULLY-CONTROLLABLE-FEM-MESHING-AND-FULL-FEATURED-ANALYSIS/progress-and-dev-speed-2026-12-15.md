# 📈️ Progress, Problems, Outlook and Development Speed (2026-12-15, 14:43)

Previous report: [progress-and-dev-speed-2026-12-14.md](progress-and-dev-speed-2026-12-14.md). The long-term proposals there still stand. This report adds what has been learned since.

## Progress since 2026-12-14

| Area | State | Report |
|---|---|---|
| Full 3D and engine suites | Green. 3D has 1 724 Rust tests, with 2 ignored by design. Bun has 33 and the engine has 351. A conformity-refusal test was added. | [ws28](ws28-3d-full-suite.md) |
| House surface exceeding the 4097-item carrier cap | Fixed. Scene lanes are now paged as resources and the cap is unchanged. Browser-verified: the House loads and the Model and Results windows draw. | [ws31](ws31-surface-chunking.md) |
| Copy stock exhausted (Modal and Buckling never started in the browser) | Fixed. Renewal now happens mid-job, a job may continue across a succession, and refused starts are deferred with a visible "Waiting for memory renewal / Wartet auf Speichererneuerung" message. Per-spender `[STOCK]` attribution was added, and there is a native real-guest test. | [ws32](ws32-original-stock.md) |
| Adaptive loop stall ("Pending 50000/50000") | Fixed. Adaptivity is now singularity-aware: error is measured away from point loads and supports, and each pass is capped. The 2D Demo converges as 26 → 144 → 589 → 5 793 elements to a 10 % target. Follow-ups are in flight: the user-settable singularity reach and pass growth, the stage progress readout, the 3D element budget and per-pass history. | [ws33](ws33-adaptive-stall.md) |
| House Modal failed with 6.5 GiB of copy | Fixed. A new AMD-ordered sparse LDLᵀ block shift-invert eigen solver brings House Modal to 49.5 k turns and 63 MiB. It matches scipy `eigsh` to 1e-6, and the Demo Modal runs 70× faster. | [ws34](ws34-modal-performance.md) |
| Quadratic mounted pipeline | Fixed. The `BuildLoads` node scan was N·E; it is now a hashed lookup at 16 turns per element. A scaling law requires turns(4N)/turns(N) < 5. | [ws35](ws35-linear-assembly.md) |
| Stale UI resident-budget fixtures (2 framework reds) | Fixed. The node record grows by 520 B for the new `presentation` text, and the fixtures were re-derived by hand. | [ws36](ws36-ui-resident-fixtures.md) |
| Buckling publication copied 23 GB | Fixed. The copy is now 276 MB. A bounded-per-turn copy law was added. | [ws37](ws37-buckling-publish-copy.md) |
| Browser results | 3D Modal and Buckling, the House, 2D and 3D adaptive history and hover all pass on the latest builds. | `ws30` (pending) |

## In flight (9 workstreams, all with private lanes and log folders)

| Workstream | Goal |
|---|---|
| ws33 follow-ups | Verify the reach and growth settings and the readout. Enforce the 3D element budget (a pass reached 68 544 against a budget of 50 000). Investigate the 3D error rising between passes. Show the history after every pass. Re-derive the provisional 1 500-element session limit from the ws35 measurements. |
| ws38 | A direct static solver honouring the existing `SolverKind` setting, which the 3D solver currently ignores. On the House it is about 17× fewer turns than PCG. It exposes the setting in the UI. Its in-flight edit currently breaks the 2D editor-session compile, and it has been told to fix that first. |
| ws39 | Make House Buckling's geometric assembly linear (it ran more than 30 CPU-minutes), and let Modal and Buckling reuse an existing static result instead of solving again. |
| ws40 | Settings edits are refused while an analysis runs, and the panel shows only a bare warning marker. Fix: the edit always takes effect, supersedes the running job, and any refusal gets a clear en/de message. |
| ws30 | An early full 2D and 3D browser-matrix run to surface every remaining FAIL now, then the final rebuild and a 0-FAIL matrix run. |

## Expected finish
- ws33 follow-ups, ws38, ws39 and ws40: about 2–4 h. Each needs one or two release suite runs of roughly 40–60 min under the current load.
- Final wasm rebuild plus full matrix: about 1.5 h after the last of those lands.
- Close-out (hygiene, `ticket_close`): about 30 min.
- **Estimate: tonight, 2026-12-15, about 19:00–21:00**, provided the early matrix run surfaces no new product-level reds. Every earlier browser round has surfaced one or two.

## Problems faced and fixed (since 2026-12-14)
| Problem | Fix |
|---|---|
| C: filled up three more times (0 B, 4.9 G, 11 G) | Pruned lane duplicates, deleted finished lanes, and kept each agent's lane private so it can prune itself. A low-disk alert runs below 8 G. |
| An agent ran `taskkill /IM cargo.exe`, which killed every agent's build | The affected agents were told to retry. The rule is saved in memory: kill only your own PIDs. |
| An agent ran `rm -rf` on the shared `🗑️generated` folder mid-run | The affected agents re-ran. The rule is saved in memory: private log subfolders only. |
| Two agents waited hours on the shared `m3` cargo lock | Every agent now gets a private lane (m2–m13). |
| Agents proposed symptom fixes: shedding running jobs, "wait until settled" rows, raising caps | Rejected. Each was routed to a root-cause fix: mid-job succession, paged scene resources, edit-while-running, and edit rows that prove the fix. |
| Measurements overturned the hypotheses several times | The "1.9 GiB leak" was the Modal cost. "PreparePcg slow" was really PrepareModal copy charging. "Quadratic stiffness" was really `BuildLoads`. Attribution and profiling are now built-in tools (`[STOCK]` spenders, stage profile laws). |
| Copy-accounting over-charging found three times (pencil admit, SecondaryAssembly, stock spend) | Each was fixed at the charge site, with a bounded-per-turn law. |

## Anticipated
- The final matrix will likely show some rows whose waits must be re-derived after ws33 (the 3D adaptive time) and ws38 (static time).
- ws38 and ws39 both touch the 3D solve stages. A merge conflict is possible, and both were told to re-read and merge.
- The 2D eigen path still uses the old paged LDLT and subspace jobs. Moving it to the ws34 solver, and deleting the old jobs, is a clean follow-up.
- The ws34 eigen workspaces are plain `Vec`s rather than receipted paged owners. Bringing them under the receipt model is a framework-hygiene follow-up.

## Resources
- **Agents.** 1 Opus coordinator, 6 Sonnet workstreams (ws33, ws38, ws39, ws40, ws30, plus the ws33 helpers). Read-only audits went to Haiku earlier in the ticket.
- **Machine.** At 14:43: CPU 100 % (16 logical), RAM 40 of 64 GB, 29 rustc/cargo processes across private lanes, C: 12 G free.
- **What limits more parallelism.** Disk is the binding constraint, not CPU or RAM. Each 3D release lane takes 8–36 G, so more agents would not help until build artefacts are shared (proposal 1 below).
- **Fleet.** Not used. The shared work-fleet mechanism is still being developed in parallel, and native tools were the fallback, as the goal allows.

## Clean long-term solutions for development speed (new learnings, extending the 2026-12-14 list)
1. **One content-addressed build cache shared by all lanes.** Today every private lane rebuilds the same 600+ crates; a 3D release lane is 8–36 G and takes 40 min cold. A shared, read-mostly artefact store keyed by crate, features and profile, with per-agent output only for changed crates, would cut both disk and time by about 5–10×. This is the single biggest speed lever.
2. **Repo-owned lane allocator with a quota.** `repo lane acquire <agent>` would return a private lane, enforce a disk quota per lane, prune duplicates on release, and refuse when C: is low. That removes the hand-managed m2–m13, the disk crises and the lock waits.
3. **Process and folder guardrails in the repo tool.** Kills would go only through `repo` by lane or agent; `taskkill /IM` and `rm -rf` of shared folders would be refused. Each agent would get a private `🗑️generated/<agent>` automatically.
4. **Built-in resource attribution as a first-class test tool.** The `[STOCK]` spender ledger and the stage profile (turns, ms and copy per stage) found every real bottleneck here. Making them a standard `repo profile <app> <scenario>` output, natively and in the browser, would replace hours of hypothesis-chasing.
5. **Scaling laws by default.** Every stepped job should get a generated law that turns(4N)/turns(N) < 5 and that copy per turn stays within the grant. Three quadratic or over-charge bugs would have been caught on day one.
6. **Fast smoke tier plus nightly heavy tier.** House-scale release suites take 40–60 min per crate group. A 5-min smoke tier (Demo-scale, debug) per change, with House-scale runs on a fleet or nightly, would keep agents in fast loops.
7. **Compile-keeping protocol for the shared tree.** An in-flight refactor broke other agents' compiles several times. Agents should land only compiling increments, and `repo check-affected` should run before declaring an edit done; the replica could hold a file write that breaks `cargo check` of dependants.
8. **Fixture derivation from the schema.** Budget numbers such as aggregate bytes and node-record sizes were hand-copied into seven fixtures and drifted. Deriving them from one schema source, still language-agnostic, would remove that whole class of red.
9. **Browser matrix as a repo target with measured budgets.** Row waits should come from a `budgets` file filled by measurement, with a stale-caption-safe `solved()` helper and per-row isolation, all run by one `repo run fem:matrix`.

## Resource check 2026-12-15 21:14

- **Measured:** CPU 26 %, RAM 36/64 GB, 9 rustc processes, C: 20 G free.
- **Agents:** 3 code agents are running (ws38 direct static, ws41 2D eigen, ws42 example-switch memory). ws33, ws39 and ws40 have finished. The wasm matrix agent is waiting for the final rebuild.
- **The limit is the disk, not CPU or RAM.** Each private cargo lane takes 10 to 20 G. Since the afternoon, C: has fallen below 8 G five times. Each time I deleted finished lanes (m6, m2, m3, wdtmp). That caps how many lanes can run at once: about 4 lanes at `-j 4`, roughly 16 rustc jobs on 16 logical cores.
- **When CPU went idle**, I used the free capacity to start ws43 (lane m16). It verifies the 2D suites that the stopped ws33 chain never reached, plus ws40's range tests, which have never been compiled.
- **Waste I caused:** pruning a lane mid-build forced about 600 crates to rebuild in two lanes, roughly 2 hours of CPU. The rule is now: prune only idle lanes.
- **Clean fix (proposal 1 above):** a shared, content-addressed artefact cache, so lanes share dependency builds instead of duplicating them. With it, the disk would allow 8 or more parallel workstreams instead of 4.
