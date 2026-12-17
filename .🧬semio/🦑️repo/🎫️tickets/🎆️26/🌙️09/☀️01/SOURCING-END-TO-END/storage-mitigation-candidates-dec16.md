# Bounded Storage Mitigation Candidates

Read-only inspection on December 16 found no independently verified, officially targetable non-current candidate above 0.5 GB. No cleanup, GC, mount, fleet query, or active-owner operation was performed.

- The failed `qa4078f` lane home occupies 667,648 bytes by `st_blocks` across 2,267 files. Its interrupted build and expired restart hold do not make it an appreciable storage remedy.
- The implementation cache contains approximately 5,347,729,408 bytes by `st_blocks` across 329 files, with no duplicate hardlinked inodes in the census. This is a sum of allocated blocks, not proven reclaimable physical space on APFS because cloned blocks may be shared. The census includes known active loader families `f4f42a1b35aea802` and `5053d919b113e4e1`; the other families were not established to be retired and unheld. Individual snapshots are much smaller than 0.5 GB, and family totals do not establish safe disposal.
- The sealed store's `retireOrphanedSealedEntriesV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts:122` only retires a whole entry when its source is absent, it is not known to kernel tables, and no live staged candidate exists. The present census does not establish those conditions or an exact-generation cleanup route. Generic `repo cache gc --area=implementation` is not evidence that a specific inactive generation can safely be removed; it was not invoked.
- The earlier ticket generated-output census found about 742 MiB total allocated across many entries, including evidence and recovery snapshots, and no independently verified large disposable item. See `generated-storage-census-dec16.md`.

Consequently no candidate is recommended for deletion on this evidence. Preserve the active `q369692` lane, held `c121` source cut, local browser proof, and active implementation loaders.
