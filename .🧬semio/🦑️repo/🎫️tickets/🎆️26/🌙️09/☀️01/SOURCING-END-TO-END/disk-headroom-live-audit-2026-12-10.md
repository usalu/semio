# Live Disk Headroom Audit

At this sample repo fleet status reported 7.6 GiB host free against its 13.5 GiB floor. No cache was deleted or image detached.

The cache ledger estimated 28.40 GiB of host blocks in the Rust image and 1.30 GiB in the graph image potentially reclaimable *when idle*. Neither is currently an eligible safe reclaim: repo leases status shows live Hub 3539 and React 81978 holding the Rust native-fixed-image and compiler-writer leases, with Cargo custody for q4e1c7a and p27d21f; graph builder 65083 holds the graph image lease. Reported lease data is an observation, not an independent kernel lock proof. The operator reclaim path in reclaim-lease-audit.md requires exclusive image custody.

The owner-qualified retired-only preview repo cache gc --dry-run --area=retired --reclaim=10GiB found zero entries and zero bytes. The narrower repo cache cas gc --unreferenced --dry-run found zero removable objects, keeping 3,463 as referenced, pinned, leased, linked or within its 180-second grace. Its estimate is current only to the preview and does not prove every separate on-demand artifact is registered. An earlier unscoped preview was reported to have about 90 MiB; that is not a large solution.

The quota ledger's 15.26 GiB to evict is a budget target, not a measured safe candidate. Fleet leaked-image preview could not be addressed with the displayed host name: the collector parser accepts lowercase worker IDs rather than host names, and the fleet status worker reader failed. No owner-qualified large retired or duplicate artifact with retention proof was found in this bounded audit.
