# Managed Disk Reclaim Review

The read-only repo cache ledger and lease snapshot on 2026-12-10 did not identify an explicitly disposable, unpinned local managed area with verified reclaim of at least 10 GB. Retired roots were empty and recorded undeclared entries together were under 10 MB. Most large cache-area sizes were unknown without a deep walk, so they cannot establish a safe reclaim amount.

The Rust managed image reported approximately 26.75 GB host allocated and 4.47 GB filesystem used, but its ledger `reclaimableBytes` was zero. That accounting difference is not evidence that deleting an active mounted image or its caches is safe. Cache GC was actively progressing through image leases; do not start a duplicate collector. At the same snapshot the capacity warden was on hold amid low available memory and swap pressure, a separate admission concern from disk.

No deletion, new collector, deep scan, or floor change was performed. Recheck governed cache and capacity status after the existing collector completes; its actual result, rather than image accounting alone, determines the next safe action.
