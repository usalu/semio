# Rust control plane progress

Updated December 5 at 12:43 CET.

## Delivered and measured

The optimized macOS candidate was built from 623 sealed inputs. Eleven planner groups and eighteen public interface groups passed. Startup, MCP initialization, placement and unchanged Stage passed. The candidate passed the public whole pinned graph fixture with 47 assertions and the snapshot suites with 195 assertions. Its optimized selected-project comparison failed at original selected build graph admission. Earlier selected-project development receipts passed 46 assertions. These are distinct results.

Matched measurements on this Mac, with the fixture and binary identified in the linked reports:

| Operation | Earlier | Changed | Scope |
|---|---:|---:|---|
| Cold snapshot of 1,015 files | 1,246 ms | 930 ms | Same copied content and digest |
| Registered checkout of 1,025 files | 255 ms | 203 ms | Alternating captures with independently verified digest |
| Public cache status | 118 ms | 29 ms | Development binaries, native APFS query |
| Pinned English whole graph | 9,155 ms | 152 ms | Development binaries, byte-for-byte output |
| Pinned German whole graph | 5,277 ms | 42 ms | Same graph fixture |

A separate dashboard PTY fixture measured a first interactive frame in 48–49 ms. The 2.67–2.99 s measurements are complete keyboard journeys. Neither measurement establishes fleet task start latency on the newest candidate.

## Problems, fixes and remaining work

Batched snapshot copying removed repeated process and filesystem costs. Exclusive staging prevents overwriting a foreign staging leaf after a name race. Shared parent creation reduced directory setup calls from 102 to six on the 96-file checkout fixture. Native APFS accounting removed a diskutil subprocess and matched an independent diskutil measurement before, during and after a 4 MiB write. An issued resource process stripped the test harness environment. The portable harness now directly identifies its intended worker.

A real public Stage run produced the expected updated lock in its isolated overlay and preserved the live lock. An independent pinned offline Cargo run confirmed the overlay bytes. This run did not expose a child health-gate marker. The optimized candidate’s changed-lock test separately timed out after 360 s while a metadata-only update waited for the 4 GiB compiler floor. The next engineering milestone is to distinguish bounded offline lock resolution from compilation, preserve the real writer and registry leases, and verify both sides under low space.

Two finished ticket-owned Stage overlays held 4.09 GB. Their retirement reclaimed the space. The proof fixture now exercises cleanup on success and failure and refuses to retire busy or live input. The Windows build was submitted again after its first disk admission refusal. A prior intermediate Linux release passed in an ARM64 Ubuntu guest. An earlier Windows release linked, but native Windows execution and qualification of the newest source on both platforms remain open. The ordinary cold, unpinned project query also timed out at 130 s before graph output. Source and dependency admission remain on that critical path. Public commands still delegate work to Bun and Cargo.

## Resources and schedule

All four concurrent agent slots are assigned. The coordinator handles release integration and offline Cargo admission, an implementation agent handles graph output, an audit agent verifies public Stage and its oracle, and a build agent handles cross builds and disk recovery. At this sample the 10-core host had a one-minute load average of 9.06 and 6.31 GB of free storage. Load average is not CPU utilization. The Windows retry subsequently passed its 3,584 MiB, one-job admission and started compiling with 6.11 GB free. The Windows runtime peer has restarted after three stalled source captures. Saturating RAM deliberately would add contention to the builds.

The immediate deliverables are the changed-lock qualification, diagnosis of the selected-project failure and the Windows build result. Allow roughly 30–90 minutes for a local fix and focused verification, conditional on build admission. Cross-platform signoff depends on a working Windows runner and qualifying the same source generation on Linux. There is no defensible date yet for the complete Rust migration. The supported-route inventory, remaining fallback implementations and genuinely cold latency still need a full accounting.

## Changes that would speed future development

1. Give each public route a schema-owned record of its Rust owner, input snapshot, fallback, cancellation behavior and platform coverage. Generate the outstanding migration list from those records. A successful intermediate binary should never count as qualification of its successor.
2. Run the same language-neutral public command fixture against the candidate and an independent oracle. Record source digest, artifact digest, platform, stdout, side effects, cancellation and duration together. Reuse an existing receipt only when all relevant inputs match.
3. Budget resource admission by operation. Lockfile bookkeeping, dependency fetching, compilation and linking have distinct storage and memory needs. Measure queue, preparation, execution and first output separately so developers can fix the phase that actually dominates.
4. Give temporary snapshots and overlays one lifetime owner, automatic retirement on every exit path, and a recovery path guarded by the same writer lock. Make occupied bytes and the owning run visible to the dashboard.
5. Keep fast edit-time checks scoped to affected modules. Run the full release matrix against one immutable candidate. Benchmark cold, warm and invalidated requests separately, and record dashboard first frame, first useful data and complete interaction independently.

## Evidence

[Snapshot copying](native-batch-snapshot-copy.md) · [Registered checkout](registered-checkout-exclusive-stage.md) · [APFS measurements](agent-operation-startup-2026-12-05.md) · [Pinned whole graph](native-pinned-whole-graph.md) · [Current graph reads](native-current-stale-assembly.md) · [Stage retirement](stage-proof-overlay-retirement.md) · [Stage edit health](public-build-edit-health.md)
