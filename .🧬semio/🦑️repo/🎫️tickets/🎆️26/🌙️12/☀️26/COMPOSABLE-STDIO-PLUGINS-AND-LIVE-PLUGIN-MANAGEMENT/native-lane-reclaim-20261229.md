# Native lane reclaim inspection

Run `20261229T112808126Z-45268-wx9a89` remained running and unverified. Earlier source-snapshots GC dry run `20261229T120533497Z-67753-9pius0` failed with `leases-unreadable` for `.cache/b/o`; it did not identify safe reclaimable entries. At 12:06:40 UTC lsof was installed and the direct scan showed diskutil and diskimage holding the image file. This observation does not prove why the earlier lease check failed or that the image was idle.

A fresh scoped dry run `20261229T120703232Z-72645-gea654` exited 0, reporting zero targets, zero bytes and no retired source-cut products. It did not use the unsupported combination of area and within indicated by the current help. No cleanup was applied. A prior source-snapshot ledger value of zero was 12 days old; the successful fresh plan is the relevant eligibility evidence.

Cache status reported products mounted and a large quota excess, but a live browser producer held the products lease. Quota excess does not establish eligible or physically reclaimable bytes. The sample reported the host 26.96 GiB below its 41 GiB reserve. No safe immediate reclamation sufficient for the lane was established; preserve live leases and inspect further eligible areas only with repository-owned dry runs.
