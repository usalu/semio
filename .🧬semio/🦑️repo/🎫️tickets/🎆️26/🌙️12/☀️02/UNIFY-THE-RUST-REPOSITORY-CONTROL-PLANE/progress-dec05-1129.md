# Control plane progress, 5 December 2026 at 11:29 CET

## Delivered and measured

The optimized macOS candidate was built from frozen source 9d433f7208eb with 573 verified inputs. Binary 4b3418e40919 passed all 11 planner groups and 18 public interface checks, including real MCP SDK and ticket lifecycle calls. Its median help, version and MCP dry-run times were 9.73, 9.62 and 14.11 ms respectively. The installed launcher measured 17.21, 17.24 and 21.79 ms in the same run. The candidate has not been activated. The new native snapshot actor passed 7 tests and 53 assertions against the optimized candidate and macOS filesystem behavior. On a 10,138-entry repository subtree the previous implementation took 1.90 seconds and the Rust implementation took 1.09 seconds, median of four runs each.

The tracked dashboard keyboard journeys reached 18 workers in German in 2.77 seconds and 36 tools in English in 2.66 seconds against that candidate. A later dashboard build preserves the catalogue and its field state when background discovery republishes identical data. All 59 inventory tests passed. Two independent SQLite oracle tests passed via the public repo test-file entry point. That run reported a snapshot lock conflict and used the live tree. Its fleet attempt received HTTP 503 and its local fallback completed. A busy-cache retry fix passed 9 tests with 103 assertions and strict checking across three TypeScript entry points with zero diagnostics. The fix is newer than the frozen candidate.

## Resources and remaining work

All four agent slots were active at sampling. One coordinator, two execution and audit streams plus an independent platform qualification stream share ten logical CPUs and 16 GiB RAM. One-minute load was 13.48 and filesystem space available to this process was 2.73 GB. CPU load measures runnable and waiting work, not percent utilization. Compiler reservations, disk headroom and the real remote service currently limit concurrency. A previous build was killed under resource pressure. A verified sparse-image compaction recovered 1.25 GB and retirement of an unused sealed generation recovered a further 1.50 GB.

An earlier candidate ran successfully on ARM64 Linux. An earlier Windows PE cross-build succeeded and the next Windows cross-build is in progress. The signed remote capabilities check succeeds. Discovery currently returns zero ready win32-x64 peers. Two separately targeted worker commands encountered the cache service's HTTP 503. Actual execution on Windows and successful end-to-end remote dispatch remain open. Local fallback lets the Rust port proceed. Some command paths still invoke Bun or TypeScript. The new Rust projects/targets catalogue route passed its records and reader tests and is being linked for comparison against the public command. Earlier public calls took 7.90 seconds for projects and 6.55 seconds for targets. No after-time is available yet.

## Forecast

The next measurable milestone is a public output and timing comparison for both native catalogue commands. Allow roughly 30–60 minutes from this report for linking and paired checks if current reservations hold. This is an engineering estimate. Completion of the full port requires an inventory of remaining script routes, execution-backed platform checks, a successful remote job and qualification of a common release before activation. A calendar date for that depends on evidence still being collected.

## Highest-return changes for future agents

1. Give each command one schema, one Rust handler and shared input/output cases. Exercise the same cases through CLI, MCP and the dashboard. Record every runtime script handoff in the route inventory so the remaining port has a count and an owner.
2. Key build artifacts and test results by exact source, toolchain, target and features. Publish immutable receipts atomically so a second agent can reuse a verified result while the live checkout changes. Add automatic collection after the last reader releases its lease.
3. Select the affected contracts on edits. Keep a small public-command check on every change and run the complete cross-platform matrix once per candidate. Report queue, snapshot, compilation and execution durations separately.
4. Schedule remote work against a recent successful execution probe for the requested OS. Publish the retry deadline and local fallback reason on the task event stream so humans and agents see why a task moved.
5. Budget time from the user's action to usable output. Track startup, first populated dashboard screen and large catalogue commands independently. Run paired benchmarks against the same source and retain the output-equivalence proof with each timing.
