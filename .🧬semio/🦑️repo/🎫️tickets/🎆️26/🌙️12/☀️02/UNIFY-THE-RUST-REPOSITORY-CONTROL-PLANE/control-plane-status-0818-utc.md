# Control plane status · 5 December 2026, 08:18 UTC

The installed macOS release is 48d2412e18e6. Median help, version and MCP startup measured 17.3, 18.7 and 17.4 ms. Candidate 5d38db57cbdb passed 11 planner groups and 18 interface groups on macOS and executed real tasks in a booted Linux ARM64 guest and two Ubuntu container workloads. Windows x64 linked and passed binary and import checks. A Windows execution receipt is outstanding.

## Problems and fixes

An English and German keyboard journey proved cancellation of a queued dashboard task. Starting a real task on macOS then reproduced a chain of collectors for a missing Bun cache. The fix skips absent caches and prevents nested recovery. Two suites passed 71 tests and 950 assertions. A real retry finished recovery and reached dependency admission. This stopped promotion of the affected candidate. A cold private dependency store requires 27,826 MiB and the host had 5,002 MiB at admission. A separate keyboard journey against a provisioned checkout is still under qualification. Its initial fixture also supplied an invalid command flag. Corrected workload arguments and isolated dashboard configuration are under test.

The Rust OS gateway passed public differential cases for executable replacement, invalid binaries, backend failure and cancellation under blocked output. English and German SDK clients discovered 28 tools. The previous and replacement source paths still need integrated build, timing and release qualification. The fleet readiness worker now reuses the process that reads published heads. The measured same-binary worker median fell from 12.229 to 11.748 ms. Live shared storage variability prevents a whole-fleet latency claim.

## Resources and schedule

All four agent slots were occupied at 08:17 UTC, including two Sol implementation workers and one Terra auditor. The host reported ten logical CPUs, 16 GiB RAM, 65% system-wide memory free by the macOS pressure query, one-minute load average 6.83 and 4.69 GiB filesystem free. Load average is not a CPU utilization percentage. The managed build queue reserves memory independently. The nearest milestones are a terminal receipt from the two dashboard journeys, a scoped successor typecheck and a sealed source build. Previous Linux compilation took about 14 minutes after admission. The Windows runtime, local disk headroom and variable admission times prevent a credible completion date for the full Rust migration.

## Improvements for future agents

1. Share one immutable manifest with file hashes, executable modes and the lockfile across every build and qualification step. Attach each result to the exact binary and source identity so another worker can reuse it directly.
2. Keep the command schema, language-neutral examples and independent reference checks together. Run the same command through the keyboard, CLI and agent interface, including cancellation, error and reconnect cases.
3. Expose timings for request, admission, source capture, execution and cleanup separately. Use the actual host or queue bottleneck to decide which job to dispatch next.
4. Record worker platform, executable capabilities, available workspace storage and dependency-store ownership before dispatch. Publish separate build and runtime evidence per platform.
5. Give automated terminal journeys an explicit launch receipt, a bounded wait at each transition and a screen capture on failure. That lets agents distinguish a catalog problem from a rejected task or an unhealthy worker quickly.

[Release evidence](release-5d38-progress.md) · [Disk-recovery reproduction](dashboard-recursive-disk-recovery.md) · [Dependency-store ownership](private-dependency-reuse-boundary.md) · [Windows runtime audit](windows-and-next-rust-route-2026-12-05.md)
