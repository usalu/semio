# Fleet enrichment Workspace observation benchmark

2026-12-05. Recommendation: do not change production custody on this evidence. Anchoring is measurably slower on this local synthetic workload; the fleet share is noisy and does not establish a reliable benefit. The benchmark is serial and does not measure end-to-end worker readiness latency.

The ticket-local `bench-fleet-enrichment-workspace.rs` links the existing `semio_framework_filesystem_workspace` debug dependency; the small harness itself uses `-C opt-level=2`. It alternates order and requires the same complete bytes and modification timestamps from both strategies for each recorded pair. Full-path uses `Workspace::observe_modified_bytes` for each record. Anchored opens `v1/origins/<origin>` once per origin with `anchored_directory`, observes leaf names, then verifies the named origin identity using `entry_facts` against the held root identity. Each read is bounded to 1 MiB. No fleet files were written. A synthetic tree was created only under this ticket’s generated directory.

| Workload | Matched pairs | Full path p50 / p95 | Anchored total p50 / p95 |
| --- | ---: | ---: | ---: |
| Private local tree, 8 origins × 3 files, 99,584 bytes | 30 | 0.652 / 1.164 ms | 0.993 / 1.780 ms |
| Current fleet share, 5 origins × 3 files, approximately 159 KB | 12 | 591.878 / 920.894 ms | 532.233 / 1,162.490 ms |

Percentiles use nearest-rank p95 and median p50. The matched share samples are successive paired observations and should not be treated as independent user journeys. The earlier exploratory share run had three matched pairs and two unmatched pairs; its harness grouped I/O errors and byte/timestamp mismatches, so no cause is asserted for those two. The 12-pair measured series matched throughout.

In the fleet sample, anchored phase medians were 201.651 ms opening origin directories, 201.053 ms reading leaves, and 123.691 ms checking named/held identity; respective p95 values were 752.347, 287.218, and 246.919 ms. These independent phase percentiles do not sum to the total percentile. Local phase medians were 0.276, 0.618, and 0.102 ms. This points to physical share operations across all phases, rather than a demonstrated saving from fewer path components.

The actual enrichment owner is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🪪️enrichment/🦀️.rs`: its bounded reads include optional files and addresses in a separate pass, with worker-level concurrency. This simplified matched-byte benchmark neither reproduces that scheduling nor establishes full authority equivalence under concurrent directory replacement. The Workspace POSIX read path already uses an anchored kernel path (`openat` with no-follow semantics on this macOS host); anchoring adds directory opens and final identity checks. Before considering a production change, benchmark the complete concurrent readiness route and prove the same custody and cancellation semantics on each supported platform.

Raw bounded samples: `🗑️generated/enrichment-synthetic.log` and `🗑️generated/enrichment-fleet.log`; binary and private tree are ticket-local generated artifacts. No Cargo build was started.
