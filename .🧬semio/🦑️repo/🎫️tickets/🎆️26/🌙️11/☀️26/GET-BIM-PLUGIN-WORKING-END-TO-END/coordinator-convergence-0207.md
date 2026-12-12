# Coordinator Return and BIM Convergence

## Replica and coordinator

The native replica status returned successfully around 02:06 UTC. The store was reachable and the `g1-server` origin had fresh events. The local daemon `g1-m15` was live on code `5f69e6235a8d…` with 65,183 incoming items in its reported queue. The coordinator's retirement record still names `g1-server` as the owner of the deliberate `g1-m15` pause. Shared-source trust remains unverified, and the health record reports publish lag and a failed pending self-check due to missing `codeSharingQuietV1`. The managed local update for `7ea0be8606a6…` advanced from validation to apply by 02:07:35 UTC. The same daemon had a subsecond heartbeat and 19,048 turns. A post-recovery recheck at that moment verified all 28 qb live preimages, both pins and all 28 preserved conflict blobs (`20261211T020735613Z-63728-kjxh1s`). These receipts show that coordinator activity is back and local recovery is incomplete. They do not establish that the current live source has fully converged or that this Mac can publish safely.

No Git mutation, stage application, forced restart, unretirement, restore to live files, or conflict acknowledgement was made. The retirement exists to prevent stale publication over other workers' uncommitted changes. The scheduler did not provide authenticated remote build placement. The normal daemon remains responsible for taking the coordinator-owned upgrade.

## Current BIM work and peer changes

All 28 staged qb source paths still match their exact live preimages and both House input pins match. The artifact remains staged, with descriptor `202a2ee5e0936846c0976acd901af4d660d37df2baf33a476672bc5f1239680c` and patch `3f5fa206943d928aa58dc99cdb6d6d86fd16b782862bfdb924d57bbae24b46a3`. A bounded scan found no newer live source implementation of the staged BIM producer. This observation is limited to the currently visible worktree while its incoming queue drains. See `qb-live-convergence-0204.md` and `bim-progress-0203.md`.

The exact qb descriptor and patch plus the two already-edited live framework geometry files are backed up in ignored `🗑️generated/replica-reconcile-preserve.zip`. All four file hashes were checked before writing and after reading the archive. Archive SHA-256 `ed40b69d906bb261fe35260d878621afbaaf86f67e5c7c7cf0154ad4960c3988`, size 106,081 bytes, receipt `20261211T020600826Z-62509-yeshz2`. This is a local recovery copy.

## Recovered local versions

The official conflict catalogue returned 356 notices for this Mac. The 32 notices in the BIM product, its ticket and the just-edited geometry scope were historical. The newest was from 02:29 UTC on December 10, roughly a day before this audit. All 32 were declared retrievable. The installed read-only recovery command saved their 28 distinct versions to ignored `🗑️generated/replica-bim-recovery`, verified every SHA-256 and exact length, and recorded the original paths, winners and notices in `recovery.json`. Total recovered content is 2,530,177 bytes, receipt `20261211T020659448Z-63239-8mi0rp`. Live winning versions and the catalogue remain intact. Those archived historical versions are available for deliberate comparison if a later authoritative source update changes a relevant path. No recovery of unrelated historical conflicts is claimed.

The current base must be revalidated again immediately before any eventual integration, build or source capture. This handoff is saved in the ticket on this Mac while its replica publishing trust remains unverified.
