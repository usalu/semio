# BIM End-to-End: Evening Status (2026-12-07, ~18:00 PST)

Follows `status-2026-12-07.md` (morning).

## 1. Progress

### Where the end-to-end path stands
| Step | State |
|---|---|
| Browser activation run 17: graph read | **In progress, healthy.** 108 owner checks done, 108 checkpoints durable, no failure. First run whose checkpoints are written *and* restored across runs. |
| Graph plan (assembly, save) | Not reached yet. Streaming assembly is pre-built and staged (13 tests green), ready to land if assembly turns out to be the next blocker. |
| Guest component build, browser boot, BIM smoke | Not reached yet. |
| BIM feature test gaps | All 6 gaps from `bim-test-coverage-audit.md` authored (`bim-test-gaps-fixes.md`). Python oracles agree. The Rust side waits for compile capacity. |
| Tool latency suite (51 tools, p50/p95/max budgets) | Un-ignored for debug builds and validates its results schema. It has not run yet (needs cargo). |

### Run history today
| Run | Outcome | Root cause, fixed? |
|---|---|---|
| 14 | Gate refused 4 GB → exit 1 | Typed refusal values plus shrink-on-refusal ✔ |
| 15 | 364 restarts, never finished the read | Pool resumed warden-paused workers (pause fight) ✔. Checkpoint free-space guard refused every write ✔. No shrink when killed inside its grant ✔ |
| 16 | Read healthy (0 restarts, 37 checkpoints), then stuck | Pool's own admission gate waited without bound on a guard-level hold ✔ |
| 17 | Running | Mid-run, another plan's GC deleted run 17's checkpoints ✔ (fix landed; promotion 9c pending) |

### Promotions sealed today
40d8731e0249 → f41fb524a609 → 6ae7f071655a → 661c79dcc315 → 27df9c00e513. Attempt 9c is queued for test capacity.

## 2. Forecast
All heavy work is serialized on one 16 GB host. Estimates assume no new blocker class.

| Milestone | Estimate |
|---|---|
| Run 17 graph read done | ~0.5–1.5 h |
| Plan assembly and save (streaming set lands if needed) | +0.5–2 h |
| Guest wasm build, browser boot, BIM smoke | +1–3 h |
| BIM Rust test batch (new gap tests, latency suite with real numbers, fixes to oracle mismatches) | +3–6 h after the smoke |
| Native launch and House runbook, remaining test-speed batches, full test cycle, ticket close | ~1 day total |

The main risk is unknown blockers further down the chain. Each run has so far exposed one new infrastructure defect. They are getting smaller: run 17 is the first to progress steadily.

## 3. Problems Fixed Today (all with tests; most promoted)

**Memory warden and capacity**
1. The pause fight between warden and pool: refcounted pause holds with one owner per reason. The pool never resumes a warden hold.
2. Pause backoff was keyed by pid, so respawns defeated it. It is now keyed by role, with exponential strike backoff.
3. The managed-share rule now gates pauses as well as kills.
4. The compressed-ownership ratio mixed units (compressed+swap against compressed only). It now uses the same quantity on both sides.
5. Every alarm and kill record carries `host.ownership`, so each kill is auditable.
6. A growth request that could never fit used to wait forever. It now gets a typed refusal with values.
7. A draining service dropped its warden protection at the start of the drain. It now keeps it until exit.
8. Gate sizing: typecheck asked for 4 GB, the cargo figure. There is now one shared need function for gates, runs and cargo, with learned peaks per gate.
9. Idle interactive services (MCP stdio) are charged their observed memory, not a 768 MB reservation.

**Graph planning**
10. Bounded heap: path-id rows, spill store, witness columns, heap-budget batches.
11. Shrink after repeated kills inside the grant.
12. Checkpoints: a relative free-space guard, GC with retention, typed declines, counters in progress lines.
13. Checkpoint GC deleted another plan's live scope. It now uses live holders (pid plus start) and recreates the directory on ENOENT.
14. The slice-pool admission gate no longer waits on guard holds for an already-admitted grant.

**Promotion and landing**
15. Incoherent candidate captures: one read generation covers files, listings and absences.
16. Pointer race: a green candidate whose closure is disjoint from the peer's change is rebased, not discarded.
17. Typed not-run and candidate-ended reasons; promotion state appears in `repo capacity status` (TS + Rust).
18. Land read stale sealed bytes for tool files, which risked overwriting peers' edits. It now reads live by file descriptor.
19. Land checks had fixed 120 s and 54 min deadlines. They now queue until admitted or cancelled.
20. A cancelled run no longer judges the whole 183k-file tree on exit.

**Runtime**
21. Orphaned drains of superseded snapshots are cut when no client awaits; stale descriptors are swept.
22. The kill journal lived in TMPDIR and was wiped. It is now in the durable host-capacity directory.
23. Host services re-listen when their socket directory is deleted.
24. 30 hard-coded `.cache`/`.nx` paths now go through the resolver.

**Open:**
- fseventsd holds 7–8.6 GB, the largest process on the host. Only a root restart reclaims it (see §6).
- Who wiped `T/semio-repo` at 15:24 is unknown. A canary watcher is armed.
- Rust folder-watch exclusions and the launcher state-directory declaration wait for the next promotion.

## 4. Anticipated
- Plan assembly memory after the read. Mitigation is staged: streaming assembly plus lazy owners plus lazy shaping, with byte-identical output.
- Guest wasm build memory, and cargo competing with other sessions' `run-many` jobs on the same host.
- Mismatches between the new BIM gap tests and the oracles (roof area convention, snap priority on grid lines).
- Latency-suite budget misses once real numbers exist. Those become tool performance work.

## 5. Resource Use: Honest Assessment
- **Memory is the binding constraint.** Of 16 GB, fseventsd uses 7–8.6 GB, the Claude app and CLI about 3–6 GB, and the replica 0.6–3.8 GB. Another session's `run-many` (norm-din4108) holds a ~3.5 GB plan of its own. That leaves room for one heavy job at a time. Each attempt to parallelize heavy work caused cascading warden kills, so heavy steps are serialized on purpose.
- **Agents.** I run 3–4 Sonnet agents in parallel (infra, graph, fseventsd/landing, BIM tests) plus Haiku for read-only audits. All of them do light work (code, Python oracles, direct bun tests) while the heavy run holds the host. They are not idle.
- **CPU** is under-used (load 6–12 of ~10 cores); memory, not CPU, gates us.
- **The fleet** is barely usable for this work: remote offload doesn't yet cover activation or graph plan, and fleet observation timeouts broke one promotion.

## 6. Clean Long-Term Speed-Ups, by Expected Impact

1. **Move generated state out of the checkout.** `.cache` churn is what fseventsd and every editor or agent watcher pays for. The incremental design is written (`fseventsd-memory.md` §8): new state goes to `SEMIO_MACHINE_STATE_DIRECTORY` at once, old `.cache` ages out, nothing is copied. Expected gain: several GB of RAM on every dev host. Until then, a one-time `sudo killall fseventsd` by a human frees 5–8 GB at once.
2. **Remote-first heavy execution.** Graph plans, cargo and guest builds should default to the fleet, with content-addressed artifacts shared everywhere. Local 16 GB hosts should only run interactive work.
3. **Persistent, incremental graph service per sealed snapshot**, with durable content-keyed checkpoints (now working) and streaming assembly. The target is a warm single-plugin plan in seconds and under 1 GB.
4. **One capacity model.** One shared need function (done today), learned peaks per class and gate, and every kill auditable with ownership numbers (done). Next, a Rust twin of the warden decisions from the same vectors.
5. **Never-wait-on-deadlines rule.** Every queue waits until admitted or cancelled, with progress, and no fixed timeouts. This was fixed for land checks today. Make it a lint over the codebase (forbid literal timeouts around capacity waits).
6. **Promotion as a fast, coherent path.** Single-generation capture (done), disjoint-change rebase (done), transient failures never cached (in progress), and test-before-seal of the affected suites only.
7. **Replica three-way merge and a write journal** instead of whole-file last-writer-wins. It would have prevented today's lost `load-timeout` rule, whose author is unknown.
8. **Fine-grained test routing.** Each test builds only its owning crate. Split huge test crates. Gherkin suites at the exhaustive level should get a fast default level so CI exercises them.
9. **Agent ergonomics.**
   - A `repo` skill for long runs: background, a stall alarm instead of `timeout` wrappers, and promotion state in `repo capacity status` (done in TS; Rust pending a test run).
   - Standing rules for orphan cleanup.
   - The rule "stage whole files, then re-hash right before landing".
10. **Hardware baseline.** A 16 GB machine is below what one graph plan plus one compile needs next to Claude and fseventsd. A 32 GB build host, or moving fleet and replica duties off the dev host, is the cheapest multiplier.
