# Status and Development-Speed Recommendations (2026-12-08 03:07 CET)

Earlier reports: [dec06 pm](claude-status-and-speedups-dec06-pm.md), [close summary dec07](claude-close-summary-dec07.md).

## Verified (Dec 7)

| Check | Result |
| --- | --- |
| WASIp2 component (22:36 build) | 20/20 actor invocations; descriptor Pack and JSON match |
| Browser core (19:50 build) | Bindings, production catalog and Vite bundle (board, puzzle-2d/3d/5d), four Board sessions in Node, both 2D painted boards schema-valid |
| Close stall | 18 → 1 `step:no-items` turns; the remaining one is the normal per-turn limit |
| Native tests for the close fixes | stock 8/8, original-core-budget 8/8, original-native-progress 17/17 |
| fem2d crate split | 23/23 |

## In progress (ticket reopened 22:49)

| Work | State | Expected |
| --- | --- | --- |
| Action-bus admission quote test | Agent fixing the root cause (logical-clock fixture versus turn quote); its test build waited about 40 min for memory | about 04:00 |
| Registry descriptor test | The fresh native CLI builds and removes the "build caller required" refusal (no install). The test reruns with retries; earlier runs were cut short by peer edits (duplicate declaration, missing export), a ledger race and disk-controller preemption | about 04:00 if peers are quiet |
| Post-build audit | Done in the ticket scripts: the audit covers only compiled files, and the lanes compile from a content-addressed snapshot (12/12 data-driven cases). It still needs one real build to prove it | see the next row |
| Snapshot WASIp2 build, then 20 scenarios | Admitted at about 03:02 (5 GB). The first snapshot build is cold because Cargo keys the cache on absolute paths | build about 05:45, verified about 06:30 |
| Snapshot browser build and bindings | After WASIp2, cold the first time | about 09:30 |
| Capacity ledger lock race | Agent investigating "Original physical lock file required", which killed two waiting runs at 02:41 | about 05:00 |
| Ticket close | After the rows above | about 10:00 |

Risks:
- peers breaking shared files mid-run (about 2 to 4 times per hour, each costing one retry);
- the memory warden cancelling a compile when swap fills (swap is 100% used now, mostly desktop apps);
- the cold snapshot build being slower than the warm 2 h.

## Fixed since the dec06 report

- **Guest close stall:** three layers. Tool-job credit narrowing, idle decoder-scope narrowing, and stock relief at the zero-item step gate. Diagnostics added: retained axes and hold rows at silent gates.
- **fem2d:** the source-boundary violation is fixed by splitting the result commands into their own crate.
- **Stale `Cargo.lock`s:** hub, fem 2D and fem 3D, after peers' manifest edits (twice). The fix is an offline `cargo metadata` refresh.
- **Over-wide post-build audit:** it covered every `*.rs` in 15 trees; it now covers the Cargo closure only. Builds now come from a content-addressed snapshot.
- **Build-caller refusal:** the old launcher forwarded `repo cargo` to the TS kernel. The native CLI from the current tree removes it, with no install needed for the test.
- **Diagnosis only:** the action-bus quote test failure, caused by a peer's logical-clock fixture change.

## Resource use

- **Memory is the bottleneck.** 16 GB RAM with swap full. One Puzzle compile needs a 5 GB grant, and the capacity gate's floor is 3.2 GB, so at most one heavy compile and one or two 1.5 to 3 GB test builds run at once.
- **CPU is not the bottleneck.** Load is 15 to 25 on 12 cores, mostly peers' and the fleet's processes.
- **Agents:**
  - 2 Sonnet agents active now: the action-bus test and the ledger race.
  - Tonight: 6 Sonnet agents (close stall, fem2d, audit, registry, action-bus, ledger) and 3 Haiku agents (file inventory, mention resolution, hold audit).
  - More agents would only queue on the same capacity gate. Read-only work is already done.
- **Not used:** the remote-execution fleet. Its sidecar is busy installing `repo-mcp` here, and the shared work fleet is still being developed, so Puzzle compiles stay native, as the goal allows.

## Clean long-term speedups

1. **Snapshot builds at a stable path everywhere.** `repo` itself, not ticket scripts, should compile every lane from a content-addressed snapshot at a fixed path, so the cache stays warm and live edits never invalidate a finished build. Cargo hashes absolute paths, so the location must be stable per lane.
2. **Atomic manifest plus lock landing.** A manifest edit and its `Cargo.lock` regeneration must land as one transaction, so `--locked` builds never see a half state. This caused 10 or more failed attempts.
3. **No half-edited shared sources in the live tree.** Peers' multi-step edits (duplicate declarations, missing exports, schema-before-code) broke unrelated runs 4 times tonight. Edits should be staged and land atomically, or the graph and bundler should read the last consistent snapshot.
4. **A shared content-addressed compile cache across the fleet, keyed by crate content.** The 2,000-unit Puzzle link mostly repeats between runs. Today each run costs 2 to 2.5 h on a 16 GB machine.
5. **Memory-aware scheduling across sessions.** The capacity gate is good, but desktop apps keep swap full. Heavy lanes should go to a bigger fleet machine automatically once the fleet works.
6. **A fast scenario loop as a `repo` target.** Rerun one named guest scenario against an existing component in minutes, without the full verify chain.
7. **Native cost-model and admission tests.** Bound tests on items per input unit, quote exactness and the hold breakdown catch stock and quote bugs in seconds, instead of after a 2.5 h build. The close-stall layers showed up only end to end.
8. **Robust shared-state primitives.** Ledger locks must tolerate legitimate replacement (the race tonight), and retry and exit-code contracts (75, 76, "restart with the current implementation") should be uniform, so every wrapper handles them without special-casing.
9. **Retire mixed-format binaries.** A freshly built CLI and the installed launcher wrote different ledger row formats (5 versus 6). Install and upgrade should be one atomic, fleet-wide step.
