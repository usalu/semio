# Storage Removal Provenance

The current partition directories have modification/change timestamps graph `10:49:15.833 UTC`, products `10:49:16.308 UTC`, dependencies `10:49:16.714 UTC` on 2026-12-13. These metadata timestamps establish directory changes, not who made them or which entries changed. At 10:52:07 the owned run `20261213T105207747Z-14404-bjn2hj` observed the generation missing; at 10:52:18 `20261213T105218550Z-14492-ms9n4w` observed the dependency partition empty.

The last observed official GC run `20261213T104900368Z-12122-2ssmzi` ran 10:49:00.368–10:49:08.070 UTC, before those timestamps. Its output explicitly says the linked dependencies image was kept and graph was not compacted because it was a serving store; it does not report deleting these three images. Earlier explicit scoped reclaim `20261213T104837542Z-11861-opermq` reported all three image sizes and zero entries removed.

No local inspected run or boot recovery ledger identifies the remover; attribution to GC or any other owner is not proven. The absence of a matching run is not proof of no other process or unlogged child.
