# Graph Retirement Refusal

Run `20261216T053715903Z-31361-jyg2a8` failed at its first heap handover while reopening the graph store: retirement catalog proof refused `Retired graph member changed` (reference `b3615796`). It reported 43 durable owner checkpoints and had restored five; the handover states completed work remains on disk. A same-snapshot retry can reuse applicable checkpoints, but will encounter the catalog refusal again unless it is resolved.

The sole retirement intent, `b37fc07ad2465de824c206bd4e56a2021fa893154af1d8fd4f5328b9f844d6a4`, is uncommitted for `inference/np` with 2,996 declared members. Its renamed directory contains 31 undeclared `*.selection.json` sidecars. Sample timestamps predate the intent by hours; listed members have matching descriptors. The proof correctly rejects undeclared members after rename. The inventory excludes unknown original leaves into `proof.refusals`, while candidate selection uses directories and rows without excluding a group containing such refusals; this explains how the incomplete plan was formed.

The normal optional group collector invokes the same closure proof, so another ordinary GC has not been shown to repair the refusal. No safe supported targeted repair was identified; no graph files or processes were mutated. The durable correction should prevent renaming a group with unaccounted leaves and provide a custody-checked recovery for this incomplete uncommitted intent.

## Guarded rollback

`graph-retirement-rollback.ts` verified the intent hash, original absence, all 626 directory identities, 2,996 member descriptors and content hashes, and the 31 paired sidecars in read-only run `20261216T060116661Z-58425-m4o398`. With explicit authorization, run `20261216T060122122Z-58505-7qugpf` acquired the real exclusive graph maintenance custody and canonical namespace writer, revalidated the complete inventory, restored the original group, and moved the original intent and all 31 sidecars to same-volume ticket `🗑️generated` custody. Planned members were retained. Locks were released when the command exited successfully. The quarantine and intent backup must remain until recovery is complete.

The sidecars enable wider-owner-selection cache reuse; without them the lookup falls back to normal inference. Old implementations may create new sidecars, so the permanent retirement fix remains necessary.
