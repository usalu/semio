# After the closing of 06:34 (31 December 2026, written 13:55)

## 1. What closed everything: one faulty command of ours

- 06:33:57.802: a worker of lean-builds wanted to end one test run with all its children and chose them with awk (`838ce6cc`, transcript).
- 06:33:58: the app logged `received signal 'SIGTERM' quitting now`; the status display ended; the sync started anew at 06:34:12.
- Fault: in awk, `if(k[pp[x]])` creates the entry it asks for. The list then holds every process that has a child. Right: `if(pp[x] in k)`.
- Tried without `kill`, with a process number that does not exist: wrong form 102 processes (the Claude app among them), right form 1.
- Programs of a person on the hub with child processes were hit too. Which ones is not known.
- `relief.py` survived (started at 06:33:57, no child yet) and wrote until 13:04. Why my guard and recorder ended is not known.

## 2. The eight unsealed machines, 04:37 to 13:35

- g1-m01 sent 2,926 entries, 07:21:16 to 10:08:23, and now reports `ok`. The other seven sent nothing.
- 1,615 new, 1,271 edits on the newest text (none brings back an earlier one), 36 deletions (14 of files last written by others), 4 replacements of a text it did not know. List: `m01-sent-2026-12-31.tsv`, script `what-went-out.py`.
- The guard runs again since 13:35:18 for the seven. g1-m01 is left out until the coordinating session decides.

## 3. g1-m15: the relief works

| Stage | On live | Last touched by the machine (median) |
|---|---|---|
| m15-held-7 | 06:27:25 | 06:35:08 |
| m15-held-8 | 06:37:47 | 06:38:37 |
| m15-held-9 | 06:58:55 | 07:04:18 |
| m15-held-10 | 07:47:30, sent by g1-m15 itself | 07:47:32 |

Each group stopped 1 to 8 minutes after its own landing, while the later groups were still asked for. So the landing is the cause, not a general change. Sending per round fell from 128 to 322 s to 0.1 s, the whole round to 1.8 s, and the machine is 0 minutes behind (before: 31).

## 4. Hub disk

- 23.7 GiB free at 13:50.
- Not the cause (measured, files written since 06:30): shared store 0.01 GiB of contents and 0.4 of journals; `.cache/f` about 1.6; `~/.cache` nothing; Docker's file unchanged since 16 November; swap files unchanged since 30 December.
- Trace: two automatic collections report their content store with 74.48 GiB at 11:50 and 86.25 GiB at 12:50, and loose caches with 10.46 and 22.38 GiB. By measurement the loose folders hold only about 5 GiB in the part counted. Which folder really grew is NOT known yet; a full scan runs (`hub-growth-since-0630.txt`).
- The automatic collections (09:45, 10:47, 11:50, 12:50) all failed; the two with a record freed about 0.3 GiB and stopped at about 40 scratch folders they may not delete (EACCES).
- **Who removed the hub's Rust store (corrected 14:12):** the emergency clean-up of the mesh, step `repository-partitions`, 12:22:04, 5.3 GiB (`collect.jsonl`). Free disk was at 19 GiB. It is a cache and can be rebuilt. The running `repo cache gc` then called the Cargo home incomplete and started `repo tools setup` by itself.
- **Free disk through the morning (from a seven-hour `repo show projects`):** 27.7 GiB at 10:24, falling steadily to 18.4 at 13:15, although three clean-up steps gave back 8.2 GiB in between. Stopped since. What grew is not known; the mesh's own census of 11:17 finds 591 GiB in folders it does not know.
- Correction: the 12.65 GiB in the compiler image `p-16c1dec9` are a logical size. The image is 2.1 GiB, its content is from 22 December; nothing was lost there.

## 5. Unsent work set aside by incoming texts (14:12)

- The sync puts an incoming newer text in the place of an unsent local one and moves the local one to `.cache/f/lost`. Nothing is lost, but pairs of files are torn.
- Set aside on 31 December since 07:03: g1-m02 128, m11 64, m17 64, m22 38, m06 35, m20 34, m03 6, m18 0; m08 still being read. Mostly by g1-m01's 2,926 entries.
- Secured by `secure-set-aside.py` in `~/.local/share/semio/mNN-set-aside-2026-12-31/`. Texts too large for the verb are named in the output, not copied.
- That is why g1-m17, m11 and m20 cannot seal their tools (`release-handoff`; `checkout-snapshot`, then `local-site` and `driver-stages`).

## 6. How g1-m01 left "unsealed"

Its sync process started at 07:17:59, the first entry went out at 07:21:16. The program reads its seal only at the start. So any restart of the sync, the Mac or the account lets one of the other seven send its whole unsent stock.

## 7. 04:15

A normal update of the app (`going down for update` in its log), no kill.
