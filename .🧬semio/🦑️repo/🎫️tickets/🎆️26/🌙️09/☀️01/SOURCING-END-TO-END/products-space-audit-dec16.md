# Products Space Audit — December 16

The read-only `repo cache status` reports Products mounted at `.cache/b/p/m` with a 4,294,967,296-byte image envelope, 4,039,954,432 bytes used, and only 35,893,248 reclaimable host blocks. `diskutil info` independently reported a 4,293,918,720-byte APFS container and 237,268,992 bytes free at the sample. The declared 25,769,803,776-byte budget does not enlarge the mounted 4 GiB image. Thus its internal ENOSPC is real even when the host still has free space. A `repo cache gc --dry-run --area=undeclared --reclaim=1GiB --json` plan selected no removals and estimated 389,236,327 bytes of products eviction to restore its configured headroom; it did not identify a target for this partition.

A read-only per-file `lstat` walk, deduplicating same inodes within each subtree and not following symlinks, found these allocated-block sums (not unique APFS physical extents):

- `.cache/b/p/m/c/e1e2a41dc5d89db431fd8c0686bd172bd271c22da24c0150742cebc4628a5af7`: 2,400,993,280 bytes, including 1,282,965,504 bytes in its two instances and 1,109,266,432 bytes in browser artifacts. This retained diagnostic cut is old and its former launcher was cancelled; removing it would discard the retained cut.
- `.cache/b/p/m/instances/prototype/448ceb50` and `cd04d1fe`: 641,495,040 and 641,499,136 bytes respectively, associated with stopped 6081 compatibility launches.
- `.cache/b/p/m/browser`: 1,277,550,592 bytes, and `.cache/b/p/m/vite`: 406,429,696 bytes.

The `repo leases status --all` snapshot listed no active holders whose resource contained the old instance IDs, the e1e2 cut, or `.cache/b/p`. This is a point-in-time lease observation, not an authorization to delete. APFS clones can share extents across the counted paths, so the sums overstate unique physical space and cannot prove that deleting an individual path would free the sum. Even the whole 2.40 GB cut is below the approximately 3.8 GiB host shortfall reported by the build owner. The safe next step is an owned, lease-aware reclaim or image-resize plan that proves physical space and preserves the currently required activation artifacts; no files, images, processes or leases were removed here.
