# Graph Heavy Owners and Progress Ring

The owner-farm schema declares heavy owners at 50,000 rows and books 4,294,967,296 bytes per heavy child. `ownerFactsHeavyV1` reserves that child through the process tree memory plan. `discoverOwnerOrderedV1` reports refusal and falls through to the ordinary farm or parent. Disabling the farm cannot create safe headroom; no supported option was established to add the 4 GiB without a genuine capacity grant.

The active progress ring had 256 packs containing 1,353 records for 1,195 distinct keys. A bounded header-only scan in `20261213T221106605Z-9434-wgxwrv` measured 5,044,607,266 recorded payload bytes against 1,418,519,739 bytes in the latest record per key, leaving 3,626,087,527 bytes in superseded key versions; duplicate keys do not prove equal content. The directory occupied 5,045,407,744 allocated bytes in `20261213T221041241Z-9208-gv1dyq`.

The checkpoint publisher rotates one slot at a time and removes another pack only when every record is stale or replaced. Mixed packs retain older records until rotation, explaining amplification. A safe compactor would need exclusive appropriate custody, validate records and newest-key selection, and reserve temporary rewrite peak; no live compaction or deletion was established safe. No build, cleanup or source edits were performed.
