# Coordinator status, 2026-11-30 12:40 CET

## Progress

| Area | State |
|---|---|
| Five-component signed publication | The relaunch after the carves (EN 1997 mutations at 982 MiB and the energy hub at 795 MiB, both under the 1,536 MB budget; the energy apps at 1.6–1.7 GB, within the 2,057 MB `norm-hub-apps` family budget) compiled 1,723 units. **4/5 components are staged, and the last stage is running.** This is the first run that got past the compile-memory ceiling. |
| 15-route Play sweep, receipt checks, DIN V 18599 transfer | They start when publication reaches 5/5. |
| Nested family workspaces | Bridge green. All 15 families compiled far enough to show failures, and most compile errors (test drift) are fixed. One Sonnet agent owns each failing family and fixes it at the root cause in production code: EN 1990, 1992, 1993, 1995, 1996, 1997 (carve agent), 1998, ISO 16757, DIN 18599. I fixed VDI 3805, ISO 16757, DIN 18599, EN 1991 and EN 1993 compile drift directly. VDI 3805, DIN 4108, EN 1999, DIN 16798 and EN 1994 are rerunning under the helper `nested-rerun.sh`. **No family is fully green yet except the bridge.** Most fixes from the last 6 h are still uncompiled, because builds could not run (see the problems below). |
| Notable production fixes found by the suites | EN 1992: elastic second moment `I_II` under N, uncracked crack width below the cracking moment, steel stress floored at 0, remedy law conformance, and the under-designed compliant fixture. EN 1998: 16 fixtures missing bridge fields, three wrong oracles (q reduction, Youd r_d, pier moment interpolation), the accidental eccentricity now enters δ, and a silo resistance below its own weight. EN 1997: oracle gaps, the pile DA1-C2 R4 mapping, and the demo vocabulary. EN 1993: missing `test-support` features on 5 mutation groups. |

## Expected finish

- **Publication:** within about 1 h, because only the last stage is running.
- **15-route sweep and receipts:** about 1–2 h after that.
- **Nested suites:** each family needs 1–3 verification runs of 30–90 min on this 16 GiB host. With the 8-slot scheduler and about 3 concurrent 2.6 GB grants, that is about **8–12 h** for all 15, assuming no further framework regressions from peers. Today there were six.
- **Then:** the main norm workspace and TS package rerun, cleanup, and the ticket close.

## Problems found and fixed today (framework, not norm-specific)

1. **Twin-lane wait without a bound.** Runs of one agent in the same workspace queued forever on one Cargo lane while holding memory grants; three suites sat at 0 % CPU for 2–4.5 h. The wait is now bounded at 300 s, with periodic progress text. See [cargo-lane-dead-holder-hang-2026-11-30.md](cargo-lane-dead-holder-hang-2026-11-30.md).
2. **Offload memo written into the repo root.** The rust gate and landing wrote `offload-reachable.json`/`-declined.json` into the tracked checkout root every few minutes. Every concurrent build snapshot was voided (rc 75, "files changed on the live tree"). The callers are fixed, the memo API refuses checkout roots, the snapshot excludes these files and the stray files are deleted. See [offload-memo-in-repo-root-2026-11-30.md](offload-memo-in-repo-root-2026-11-30.md).
3. **Reset-intent crash.** "Bounded physical current reset intent required" killed most builds from 09:30: the cache receipt was read through the frozen snapshot's symlink mirror. The peer's fix was completed and regression tests added. See [repo-reset-intent-regression-2026-11-30.md](repo-reset-intent-regression-2026-11-30.md).
4. **Global scheduler at 2 slots per agent.** A peer introduced `maxPerAgent: 2`. All my sub-agents shared one session id, so about 10 agents' builds went through 2 slots while 13 GB of the scheduler budget sat idle. Each family now runs under its own identity, `<session>-norm-<family>`, and the scheduler runs 8 concurrent builds.
5. **Publication killed by peer churn.** "Prepared member roster changed" was not retried by the launcher, and the launcher lacked interactive priority. Both are fixed in `publish-norm-all.sh`.
6. **Starvation of the critical path by our own batch jobs.** They were promoted to interactive by age. I cancelled and re-sequenced them after publication's admission (`after-publication-admitted.sh`).
7. **Transient peer edits.** Missing TS exports (`chargedHostMegabytesV1`, `snapshotAliveV1`) broke `repo` mid-run several times. The helper now retries those and rc 75.

## Anticipated

- **Publication:** the `norm-eurocode` and `norm-energy` finals are still unmeasured against the 4,096 MB final budget. If the last stage trips, it needs a carving-list entry.
- **Play sweep:** failures will surface only once the five components are live.
- **Second-order failures:** about 10 families have large uncompiled fix sets, so expect a second round of runtime failures per family.
- **EN 1998:** the goldens are regenerated in q3, then confirmed by a run without `SEMIO_UPDATE_GOLDEN`.
- **EN 1992:** a temporary diagnostic test must be removed. Two latency gates (EN 1992 drag preview, EN 1999 drag p95) may only pass on an idle host.
- **Peers:** more framework regressions while peers edit `repo` itself.

## Resource use: honest answer

**Memory is saturated; CPU and fleet are not.** The 16 GiB host runs about 3 concurrent 2.6 GB build grants plus publication; about 4 GB stays available because the Claude app (3.2 GB) and the fleet daemon (1.7 GB) take the rest. The scheduler queue is now full and fair: 8 running, the rest queued. Agents: 9 Sonnet family/framework agents plus Haiku audits, running in parallel. Actual build throughput was badly limited today by issues 1–4 above. For about 6 h most runs never compiled anything. Fleet offload remains 0: there is no SSH route, and the shared fleet mechanism is still in development elsewhere, so the 8 idle fleet machines (g1-m05 with 37 GB free) do no work for us.

## Clean long-term improvements for development speed

1. **Run `repo` from a sealed, versioned copy of its own implementation.** It should not load the live shared TypeScript that peers edit mid-run. Six of today's failures (missing exports, the reset regression) came from peers editing `repo` while every agent executed it. A content-addressed "tool snapshot" per command, upgraded only when its tests pass, removes this class entirely.
2. **Generated or state files never live in the source tree.** Enforce it in the tool, not by convention: any write by `repo` under the checkout root outside `.cache` fails. The snapshot closure should be derived from declared sources only, not "every top-level file".
3. **Agent identity per sub-agent, not per chat session.** Claude Code sub-agents should get a distinct identity, for example a `CLAUDE_CODE_SUBAGENT_ID`-style variable or a `repo` flag, so fair scheduling works without the `-norm-<family>` workaround.
4. **Fleet-wide placement by memory.** A capacity grant should land on whichever fleet machine has the memory, since the replica gives every machine the same tree. That alone would turn today's queueing into parallel execution on 8 idle machines.
5. **Bounded waits everywhere, with structured progress.** Every wait (lane, gate, scheduler, lease) needs a bound, a re-evaluation and a machine-readable state. Agents could then tell "queued" from "hung" without reading logs. Today that took manual `ps`/CPU sampling.
6. **Reservations from learned peaks.** Test runs reserve 2.6 GB while using 0.5–1.4 GB. Booking learned per-command peaks with the existing growth port would roughly double concurrency on the same host.
7. **Affected-test compilation on framework API changes.** Nested family workspaces drifted for weeks because nobody compiled them. A cheap `--no-run` of every dependent nested workspace on framework API changes, plus the unmounted-test audit, would prevent the multi-day drift-repair waves.
8. **Ceiling preflight before expensive links.** Check cached unit peaks against budgets before a multi-hour publication starts. The prior attempts failed at the very end on known over-budget units.
9. **Grouped mutation dispatch generated from the schema by default.** Today it is hand-converted per family as each one hits the unit ceiling.
