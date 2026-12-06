# Control plane progress · 5 December 2026, 12:03 CET

## Delivered and measured

The optimized macOS build from 593 pinned inputs passed 64 assertions on its public project and target catalogues. German JSON targets took 27 ms against 5,975 ms through captured source. German text projects took 60 ms against 11,058 ms. Cancellation returned 130 after 1.35 ms on the native route. The separate pinned single-project candidate passed 46 cases, including English JSON at 83 ms against 13,025 ms. The German keyboard journey returned 18 workers in 2.99 s and the English journey returned 36 tools in 2.67 s. These are whole journeys. An earlier separate PTY test measured first interactive frame at 48–49 ms.

A previous Stage lock test exceeded its 360 s fixture deadline. A diagnostic stream now forwards nested Cargo progress while the process runs, and isolated lock jobs use a separate store selection. The new English public command regenerated the expected lock and delivered six diagnostics while its child was alive, completing in 133.4 s. The trace shows up to 120 s of shared edit-health waiting. Separate trials experienced different queue and source conditions, so the wall times do not establish an isolated-store speedup.

The Rust catalogue extraction brought the Windows CLI crate to 18,385 lines against its 18,500-line limit. Linux and macOS also passed the source envelope. A smaller previous release ran in a real Linux ARM64 guest and cross-linked for Windows. The 593-input build is qualified on macOS only so far.

## Work and estimate

Three workers plus the coordinator occupy all four available agent slots. One worker is moving pre-authorized whole-graph output to the native renderer; the baseline command took 4.68 s, of which rendering took 10.5 ms. Another is checking the new batch-copy worker against an independent filesystem oracle. A third is verifying Linux and Windows artifacts and managing the disk budget. The coordinator owns integration and snapshot capture. On 1,015 physical files, copying took 708 ms out of a 1.78 s cold capture. This is a scoped measurement; the full-tree gain is unknown.

Allow roughly the next hour for initial local graph and copy results, subject to build and queue times. A final date for full Rust conversion would be speculative until the outstanding route inventory is reconciled, the dashboard journeys run on the intended platforms, and a real Windows worker accepts the qualification job. Cross-compilation alone cannot establish that the Windows binary starts or behaves correctly.

## Capacity

The host has 10 logical CPUs and 16 GiB RAM. Its one-minute load average was 5.73 at 12:03 CET. About 3 GiB disk space remained, below the 4 GiB Windows qualification floor. One Linux compiler build was approaching its final link. Qualified outputs and source pins are kept while their readers are active. Old Windows build outputs were reclaimed selectively, freeing about 1.14 GB and preserving cached dependencies. An attempted remote dispatch received a busy response. Full CPU or RAM saturation has not been demonstrated.

## Long-term improvements

1. Give each command one machine-readable contract shared by the human CLI, TUI and agent interface. Include localization, stdout, exit codes, cancellation and ownership in public fixture checks. Use that inventory to publish an explicit migration denominator.
2. Publish immutable, content-addressed input manifests. Let graph and catalogue readers reuse an admitted snapshot. Scope edit-health to the inputs the operation consumes so unrelated edits cannot stall a read-only query.
3. Record per-phase and queue timings alongside source digests and outputs. Budget first paint, first useful result and cancellation separately, and measure cold and warm runs. This distinguishes slow compilation from waiting to enter the compiler.
4. Share a build per source digest and target, preserve dependency artifacts across releases, and reclaim only outputs whose readers have released them. Schedule independent checks against real CPU, memory and disk headroom.
5. Keep an independent language-neutral corpus and qualify the same public binary on macOS, Linux and Windows. This allows agents to move one route at a time and verify it without rebuilding every interface.
