# Host allocation compaction preflight

Read-only `repo cache status` reported reclaimable host allocation: Rust 13.86 GiB (25.58 GiB allocated, 11.72 GiB used), dependencies 3.61 GiB, graph 1.17 GiB and diagnostics 367.71 MiB. These estimates concern host blocks, not merely virtual capacity, but do not establish an immediately available operation or guarantee its yield.

At that sample `repo leases status` showed the Rust image held shared by active release Cargo owner PID 69727 (qcf65a1) and a live consumer PID 79124; dependencies, graph and products had shared image holds by PID 69681. Their idle compaction cannot be assumed while those holds remain. Holds are dynamic; query again before any operation.

The ledger suggests `repo cache gc --idle`, and the CLI describes returning blocks from idle images with owned leases. Its ordinary GC also removes eligible aged or over-budget entries, so it is not established as a compaction-only or per-image command. No supported action was established that proves 12–16 GiB reclaim while preserving current active owners and retained state. No compaction or collection was launched.
