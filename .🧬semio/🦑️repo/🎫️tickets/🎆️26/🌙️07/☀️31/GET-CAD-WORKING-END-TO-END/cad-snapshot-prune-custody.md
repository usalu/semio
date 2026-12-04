# CAD source snapshot writeback custody

The cache ledger's source-snapshot plan groups one checkout together and marked all 31,210,418,176 bytes held. The checkout has a separate producer-owned lane pruner. A read-only lane inventory found the two active native lanes and a frozen writeback backup for one of them. The real lane directories were younger than the 24-hour default and stayed within the eight-lane limit when counting actual lanes. No live snapshot or backup was removed.

The lane pruner formerly treated any directory without a recognized exclusion suffix as a lane. An active own-write backup such as held.frozen has no lane sidecars or lease under that name, because the actual owner holds held.lock. The real pruner removed the backup in an isolated reproduction even while the parent lease was held. It also counted these backups toward the surplus threshold, which could evict an otherwise eligible young lane.

The writer and pruner now share the reserved writeback-backup suffix. The pruner excludes those directories from candidate collection and lane counts. The existing terminal writeback owner still removes its backup after adoption and restoration. The patch does not change checkout-wide collection or add orphan backup deletion.

The complete lane-in-use suite passed six tests and 43 assertions. The new neutral cases passed Ajv and a SQLite-backed age-order check, and the isolated writeback law successfully adopted a changed lock file and restored the exact original bytes after a concurrent prune. The existing concurrent-source and held-lane tests passed. These checks run in ticket scratch storage. Running native owners continue to use their previously frozen implementations.
