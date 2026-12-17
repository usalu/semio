# Host Disk Reclaim Custody — 2026-12-13

The disk controller reported at 01:46 UTC 9,899,810,816 host bytes free against a 14,495,514,624-byte hard threshold. A GC was running; the previous hard GC ended futile with exit 0 and zero host bytes gained. The controller had counted 22 failed starts. This changes continuously and is not a reservation.

The warden's disk-watermark.reclaim.log at 01:45:15 reported Rust image compiler-active, graph image serving-store, and Products image lease-timeout. Its prior clone pass counted at most 4.44 GiB of duplicate content but measured only 43.57 MiB gained on the volume. CAS freed zero and retained 431 entries of live holders. The controller's Rust image observation reports zero reclaimable bytes while the compiler is active.

The shallow cache ledger reported apparent allocated-minus-used image slack of 7,316,279,296 bytes Rust, 943,013,888 graph, 822,231,040 Products, and 170,455,040 dependencies. This is not a proven safe host reclaim amount: the first three images have the respective live custody barriers above, and deleting files inside a sparse image does not establish that its blocks return to the host. A native cargo-unit-hashes preview previously identified superseded component data, but its real collector has additional retention/prune and potentially lane-image retirement effects and provides no exact host-block guarantee. No owner-exclusive leaf with at least 3.0 GiB guaranteed host-block relief and zero impact on live or peer work was proven.

No deletion, compaction, detach, reset, process stop, or real GC was performed in this investigation. The warden's running collection was not started or changed by this investigation.
