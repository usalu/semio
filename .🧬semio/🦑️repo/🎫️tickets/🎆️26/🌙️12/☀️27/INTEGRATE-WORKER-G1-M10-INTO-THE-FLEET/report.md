# 🔗️ g1-m10 back in the fleet (27 Dec 2026)

## What was wrong

- Replica sync on this Mac was switched off on purpose on 24 Dec 00:32: the daemon had been overwriting unpublished work. For three days nothing came in and nothing went out.
- The "weird commit state" was a consequence: `HEAD` stood at commit 785 with the stage of 23 Dec, while the archivist had gone on to 789. No git command was needed; refs and stage came with the replica.
- On 26 Dec 07:47 g1-m14 had ordered a receive-only rebaseline for this Mac. Simply switching sync on would have replaced about 1,100 unpublished edits and removed about 1,800 local-only files from the tree.

## What was done

1. Copy-on-write snapshot of the tree (396,306 files, hashes in `tree-1.manifest.jsonl`) and of the replica and git state, outside the tree.
2. Exact table of base, local and head per path (`classify.ts`): 16,700 incoming, 2,900 only local, 461 changed on both sides.
3. The 461 merged three-way: 260 mechanically, 54 structurally (locks, registries, tickets), 147 by seven agents reading both sides.
4. Every local file copied with a hash check, clashes set to the peers' version, sync on (03:38). Queue empty at 03:56.
5. The daemon stayed receive-only (basis `none`); one restart fixed it (blocker `g1-m10-910`).
6. Local work written back on top of the received versions (04:17). All edits went out with the received version as their base.
7. New files were held: the daemon asks git for all committed paths within 10 s, which took 23 s here; every timeout also threw away the uploads of that round. A local pack with only commits and trees, without deltas, and no `multi-pack-index` brings it to 5 to 6 s on a quiet machine and 7 to 9 s under a full build (its files are dated 2030 so that git always searches it first). All ~2,000 new files are published since 08:59, rounds take 1 to 2 s instead of 250.
8. One git object of ours whose content was missing in the store was rebuilt byte for byte and supplied by the daemon.
9. Peers' versions begun before they had ours, or written without our held files, had dropped parts of our work. Every file that lost lines was traced: 46 of 51 were edits on top of our version, the rest is merged back (`survival.py`, `lineage.py`, `remerge.py`).
10. Imports without their file came from the same hold on other machines. Rule used: take the version of the machine that first published the import (`author-of.py`, `fetch-missing.py`). One stand-in from g1-m20 went out from here at 08:58 (structured contribution source) and broke the plugin core everywhere; replaced by the author's files (g1-m03) at 09:42.

## Open

- The running daemon binary (21 Dec, e13d499a) has the hold on new files on every Mac. The fix is in the source; building, promoting and rolling out a binary is a decision of the dev (`native` hold in `✋️holds`).
- Stages `native`, `fleet-host` and `worker-status` are held for all Macs by that same rule.
- This Mac syncs fully but is **not ready as a build worker**, and will not become so by itself. `dependencies` needs proof of a current `native` pass; `native` changed after its last pass (18 Dec) and is held. Until 26 Dec 18:58 the older `dependencies` pass still counted (7 days). It needs the dev's decision on the hold; blocker filed (27 Dec, area `🚦️ready`).
- Two faults of the running daemon seen on 27 Dec, both without lost data. A single publish pass can block its loop for about 3 minutes (16:27 to 16:30 and 16:42 to 16:45); remote runs started from here are then refused with "no live replica cut". And between 16:49 and 17:08 its health record was refused because one finding text was too long; the present source drops only that finding (`🔒️lock/🩺️health`, `sift`).
- `🗂️layers-session`: a tool picked during a drag no longer counts for the lost-gesture watch (`meant()` of our former tool-choice).

## Copies (delete when nobody needs them)

`~/semio-g1-m10-integration-2026-12-27`: `tree-1/`, `keep/local/` (all local files as they were), `clash-final/{base,local,head,merged}/`, `removed/` (two paint crates), `state/`.

## Way back for the local pack

Remove `.git/objects/pack/pack-a35b45fe266cc7b5fdd336c55c99fffc86c43068.*`; `git multi-pack-index write` recreates the index. The pack ages: when the query gets near 10 s again, build a new one (blocker g1-server-1363 has the commands).
