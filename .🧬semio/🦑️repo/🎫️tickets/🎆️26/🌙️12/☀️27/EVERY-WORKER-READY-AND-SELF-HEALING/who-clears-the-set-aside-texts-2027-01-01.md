# 🧺️ Who removes anything from `.cache/f/lost`? (1 January 2027, read in the code; what the mesh did, from its logs)

| Who | After | Only when |
|---|---|---|
| the sync (`pruneLostV1`, hourly upkeep) | 14 days (`retentionDays`) | the text's sum is the content of a `put` event in the store's journal |
| the mesh's emergency clearing (`reclaimLostVerdictV1`) | 2 days, when the disk is short | the same proof |

- **A text that was never sent has no `put` event, so neither takes it, however old it is.** A copy in the store alone is no proof. The English description of the mesh's `lostProof` says otherwise; the code and the German text are right.
- No whole manifest, other size, unreadable store, time ran out: the round stays.
- `lostEntries` = 20,000 is how many the sync removes at most per pass, not how many may lie there.
- In the log of the mesh: g1-m02 removed 0, kept 6,269; g1-m03 removed 0, kept 5,102; g1-m07 removed 0, kept 826.
- The fleet's collector does not touch the folder. The clearing of `repository-partitions` works below `.cache/b` only.

**What can still remove them:** somebody deleting `.cache` or the folder by hand.
