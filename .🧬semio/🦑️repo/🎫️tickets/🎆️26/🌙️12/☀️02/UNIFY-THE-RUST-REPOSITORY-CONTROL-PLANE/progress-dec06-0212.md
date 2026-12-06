# Control plane progress at 02:12 CET on December 6

The public Rust CLI can run a real compiler under a fixed 768 MiB parent grant, reserve additional capacity, and retain the charge throughout cancellation until the compiler and its descendant exit. Successful builds and interrupted builds have both been exercised. The public attachment route measured two external worker trees together at 214 MiB, then 122 MiB after one exited. A sibling process presenting the grant ID was refused. See [scoped parent verification](native-scoped-parent-growth-verification.md) and [native process attachments](native-process-attachments.md).

The physical ledger now releases its write lock before measuring worker memory and validates the attachment roster again before publishing. A test changes that roster while measurement is underway. The stale reading is discarded. Six native macOS capacity-estimate tests passed. An offline ARM64 Linux guest passed all three process-tree tests, including live siblings, and exited cleanly. Independent SQLite checks agree on 11 union cases and five process-creation ordering cases. The integrated public binary 1ab77526be34 rejected three cross-grant overlaps and refused a later grant inside an existing attachment. It accepted two independent trees, measured 226 MiB together and 134 MiB after one exited, and retired the rows.

The CLI's tool registry now has one Rust framework owner for build and runtime consumers. Moving the pin logic and fixtures together brought an intermediate Windows source audit down from 18,527 active lines to 18,370 against a limit of 18,500. On the frozen CLI binary c68e3e9b1bf5, 36 inventory comparisons matched, 14 Cargo pin cases passed and six cold Python/Go cases completed without creating a Bun runtime. The latest combined source audit is underway.

## What is still on the critical path

| Milestone | Evidence still needed | Estimate |
| --- | --- | --- |
| Worker accounting | Final target checks after public cross-grant rejection passed | Next verification cycle, approximately 15–45 minutes if capacity stays available |
| Native graph execution | Run a graph through the public route, verify results and interrupt a real job under the owning grant | A separate integration cycle. Timing depends on what this first end-to-end run finds |
| Optimized release | Secure the required backing storage and run one identified source revision through release and platform qualification | A previous macOS optimized build took 14m38s after admission. Disk recovery and platform execution add unbounded waiting time |
| Whole control plane | Close the remaining runtime migration, qualify human dashboard task launch and fleet monitoring, and measure startup and interaction tails on all supported targets | No defensible completion date yet |

The earlier dashboard sample had an 11–12 ms median from PTY launch to first visible frame and a 530 ms maximum before any input. Calling this a keystroke latency would mischaracterize the measurement. A warm repeat of 24 launches per locale saw maxima of 38.5 ms in English and 62.4 ms in German. In the slowest German trial, PTY setup alone took 40.1 ms before spawning the dashboard. The cause of the original outlier is still open. Windows cross-compilation and native Windows execution are separate milestones. Native Windows runtime evidence is outstanding.

## Resources and delays

All four available agent slots were active at the snapshot. The coordinator and three Sol Medium agents were working on accounting, graph execution and release capacity. Terra Medium agents completed earlier read-only audits. The machine reports ten logical CPUs and 16 GiB RAM. At 02:12 CET its one-minute load was 26.29 and the backing filesystem showed 1.0 GiB available. Load measures queued and running work and does not measure CPU utilization. Capacity admission retains memory for the OS. Running more compiler copies under this pressure would compete for the same memory and disk.

Cache collection overlooked products under other build profiles, and a disk-starved compiler could retain the read lease needed by reclamation. Both paths were repaired. The cancellation test confirms release of the lease and zero compiler launches. Recovery removed 200 idle incremental sessions and reclaimed about 1.77 GB. Separately, 51 verified duplicate debug artifacts accounted for about 924 MB of allocation. The sparse image and its physical backing report different amounts available. The four-GiB release admission floor still matters. See [compiler image reclamation](compiler-image-reclaim-and-admission-order.md).

## How future developers and agents can finish faster

1. Make one framework crate own each policy and its fixtures. Use the same owner in CLI, dashboard and agent routes. The registry extraction gives an example that can be measured against public output and source-size budgets.
2. Make the build scheduler share a content-addressed result for an identical source revision, target, profile and toolchain. Record the resulting binary digest in each public test receipt. This lets several agents test a single build and prevents worktree changes from silently invalidating a result.
3. Reserve physical backing capacity alongside RAM before starting an expensive build. Close image readers before waiting for space. Expose the limiting resource, reclaimable allocation and current owner through the public status route so another agent can take useful work immediately.
4. Route changed domains to focused neutral fixtures and independent oracles, then run a public integration test for the affected user journey. Keep full optimized and native-platform runs available for release. Publish queue, compile, startup and first-action times separately so regressions can be assigned to their owner.
5. Make platform runners advertise capabilities and return comparable receipts. An agent should be able to discover whether a Windows runtime runner is available before spending time on a cross-build that can only establish linkability.
