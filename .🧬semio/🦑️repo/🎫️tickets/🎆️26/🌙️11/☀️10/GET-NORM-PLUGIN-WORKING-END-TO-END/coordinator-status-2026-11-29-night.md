# Coordinator status, 2026-11-29 23:10 CET

## Progress

| Area | State |
|---|---|
| Five-component signed publication | Run admitted at 18:36. It compiled 1,960 units and staged 3/5 components: Base, Materials and Structural. At 22:28 it was refused because two units exceeded the 1,536 MB compile-memory ceiling: `en1997-mutations` at 1,635 MB and `semio-hub-norm-energy` at 2,069 MB. Both are now carved in source, the EN 1997 mutations through grouped dispatch with 42 groups and 207 leaves, and the energy hub registration through the plugin builder. Verification compiles are running, and the same agent relaunches publication once the compiles pass. |
| 15-route Play sweep | Blocked on publication. The DIN V 18599 alternate transfer is rechecked after publication. |
| Nested family workspaces (15 + bridge) | Bridge green. The `--no-run` builds compiled for EN 1996 and, after fixes, for EN 1994. Test drift has been statically fixed in every family: refusal tuple structs, `ColdMutation`/`ColdDiffAlgebra` imports, enums that replaced strings, missing `semio-os-store-test-support` dev-deps, new decode signatures and float inference. EN 1994 also has real production fixes: 17 dropped catalogue input rows, an exact encased-column polygon integral, and local buckling now governing the N-check. Runs are paused under `publication-priority.hold` and resume automatically. |
| Dead tests | 112 files that no crate compiled: 8 mounted, 44 superseded files deleted (their unique law was moved into the mounted test), and 60 Gherkin `.feature` adapters correctly left to the scenario host. See [dead-norm-tests-wired-2026-11-29.md](dead-norm-tests-wired-2026-11-29.md). |

## Expected finish

The finish depends on the 16 GiB host g1-m08:
- **Publication:** a relaunch should take about 1–2 h, since about 1,900 units are cached and only the carved crates and finals rebuild.
- **15-route sweep:** about 1 h.
- **Nested suites:** run in parallel now that the lane bug is fixed. Each needs about 1–3 h of compile at host speed.
- **Realistic end to end:** 6–10 h, assuming no new framework breaks by peer sessions. About 8 breaks were recorded in the last 2 days.

## Problems found and fixed (root causes, not norm-specific)

1. **Capacity starvation by graph-plan:** the reservation booked 7.5 GB from percentiles polluted by samples cut at the ceiling, and its charge never shrank to residency. Fixed, and session budgets are now split per agent. See [capacity-graph-plan-starvation-2026-11-29.md](capacity-graph-plan-starvation-2026-11-29.md).
2. **Cargo lane-key bug:** every `--workspace` build of one agent session shared crate key `"*"`. Builds of different workspaces waited for each other ("already builds the same crates"), which serialized all 15 nested suites into one queue for about 8 h. Fixed, so the lane affinity key now includes the workspace. See [cargo-lane-workspace-key-2026-11-29.md](cargo-lane-workspace-key-2026-11-29.md).
3. **Warden false danger:** the warden reported danger when free allocated swap was below half a swap file, even with 5.7 GB available and room on disk for swap to grow. On macOS this persists for hours and held the final units indefinitely. It is now conditioned on growth room and available memory, like the other swap triggers. See [warden-swap-free-danger-2026-11-29.md](warden-swap-free-danger-2026-11-29.md).
4. **Bridge gate:** the gate ran `--doc` on a binary-only workspace. Fixed.
5. **Hub workspace dependency:** `semio-ui-contract-values` was missing from `🌎️hub/Cargo.toml` after a peer edit. Fixed.
6. **Coordination inside my own session:** queued nested requests were older than publication. They exhausted the session share and were promoted to interactive by age, so they starved the critical path. Handled with a hold-file protocol (see below).

## Anticipated

- **Publication relaunch:**
  - The `norm-eurocode` and `norm-energy` finals were never linked, so their peaks are unmeasured against the 4,096 MB final budget. They might need a carving-list entry.
  - There may be more peer framework churn.
- **Nested suites:** they will surface runtime failures beyond compile drift. EN 1994 is known to have editor and asset failures, a bridge-girder UnverifiedBasis case and two 70-CPU-minute debug tests that need a separate release run. EN 1999 drag p95 is about 250–280 ms against a 240 ms debug gate.
- **Orphans:** killing `repo capacity run` with SIGKILL leaves `repo cargo` children running without a grant. The warden detects them, but they should exit with their parent.

## Resource use: honest answer

Not saturated, and that is the main problem. The host g1-m08 has 16 GiB, and admitted memory, not CPU, is the binding constraint (load about 3 to 5). The repo service's graph-plan regenerates on every source change and takes 3–7 GB by itself. Fleet offload was 0 for the publication's serial tail, there is no SSH route to the 8 healthy fleet machines (g1-m05 has 37 GB free), and the shared-fleet mechanism is still in development by another team. Agents ran fine in parallel: 4–5 Sonnet agents and Haiku audits. Their builds could not run in parallel. Throughput was roughly one cargo job at a time for most of the day, and much of it was lost to the two infrastructure bugs above, which are now fixed.

## Clean long-term improvements for development speed

1. **Placement by memory, not by checkout:**
   - Admission should place work on the fleet machine whose free memory fits, not on the machine where the agent runs.
   - A capacity grant should be fleet-wide (`repo capacity run` → nearest fitting worker), with the replica already giving every machine the same worktree.
   - This alone would have turned about 10 h of queueing into minutes.
2. **One shared graph generator per fleet:**
   - Run the graph-plan service on one large machine and replicate the sealed graph, instead of every 16 GiB host regenerating it on each edit.
   - Debounce regeneration across bursts of edits.
3. **Critical-path priority as a first-class concept:**
   - The ticket coordinator should be able to mark a request "critical", ordered ahead of aged batch requests, with starvation protection by deadline rather than age promotion.
   - That removes the hold-file workaround.
4. **Reservations from measured peaks per unit:**
   - `cargo test --workspace` requests used fixed 2.6 GB grants while their observed residency was 0.5–1.4 GB.
   - The broker should book a learned per-command peak and grow per unit through the existing growth port, so more jobs fit beside each other.
5. **Ceiling checks before the expensive link:**
   - Run the compile-memory ceiling as a preflight on cached unit peaks and on new crates (a static size proxy), so a 4 h publication cannot fail at the very end on a known over-budget unit.
   - Add a lint in CI that fails when a crate's measured peak crosses its budget, with the carving recipe in the message.
6. **Test drift prevention:**
   - Nested family workspaces drift because they compile only when someone runs them. Add an `affected` rule so a framework API change compiles every dependent nested workspace's tests (`--no-run`, cached), and a cheap static "unmounted test file" audit, as in the script in this ticket.
7. **Grouped mutation dispatch by default:**
   - Generate every family's mutation aggregate grouped from the schema (as EN 1991, EN 1998, EN 1999 and now EN 1997 are), so no family regrows past the unit ceiling.
8. **Processes exit with their parent:**
   - Every `repo` child (cargo driver, rustc wrapper) should watch its grant holder's pid and exit when it dies, so killing a run never leaves grantless orphans.
9. **Keep the coordinator out of long logs:**
   - Agent and monitor tooling should report structured progress (a units/total, ETA, lane-waiting flag) through `repo fleet status`.
   - The "still working …" text is not enough, because lane waits were indistinguishable from compiling for hours.
