# 🔍 What "secured" really rested on

2 January 2027, 04:14, by worker-readiness, after live-is-whole found two files missing in our copies.

## The fault
The short round looks only into folders where something was young at the last WHOLE look. A file changed for the first time in a quiet folder is missed. On g1-m21 the whole look of 04:05 found **209 texts** that the rounds of 03:00 and 04:00 had not seen.

## Which statements rested on what
| Mac | Last whole look | After that only short rounds | What was said, and what holds |
|---|---|---|---|
| **g1-m15** | 1 Jan 17:24 | 22:46 and 2 Jan 00:46 | "Nothing new to secure" (00:46), and that a restart would be harmless for its work: **NOT SHOWN.** It holds only for the folders looked into. Work of more than ten hours can be missing |
| g1-m01 | 1 Jan 23:12 | 00:30 | "No unsecured new work" (00:30): not shown for quiet folders. A whole look runs |
| g1-m16 | 1 Jan 17:00 | 20:11 | the same |
| g1-m21 | 2 Jan 04:05 | 03:00, 04:00 | closed by the look of 04:05 |
| g1-m07, m10, m14, m18 | 1 Jan, 16:47 to 17:16 | none | whole then; nothing is known since |

**The nine switched-off Macs rested on whole looks, not on rounds:** m02 18:30, m06 20:07, m08 19:02, m11 20:23, m12 20:49, m17 17:34, m20 17:53, m22 18:11, all 1 January. What was written there since is not secured.
**g1-m03 was never whole to the end** (19:36): 8 folders of the energy examples refused an answer. So "all Macs looked at whole" was not quite true for it.

**Always missing:** files above 1 MiB, names and texts like keys, and an edit that keeps the size and comes within ten minutes of an arrival.

## What the sync publishes
No record names unsent files (looked through: attest, activity, head, heads, converge). The list `queue` in `attest` looks like it, but names texts that come IN and are not applied yet (none of its sums is among the unsent ones, compared for nine Macs). Its own list lies below `.cache` and is closed to us. **Times of folders do not help either:** a file changed in place does not change the time of its folder (inferred from how file systems work).

## The cure, from now on
- **g1-m21: a WHOLE look every hour** instead of the short round. Measured: under six minutes, 200,062 folders.
- The sending Macs: whole now, one after the other (m01, m18, m07, m10), then m15 only while it has at least 1 GiB.
- **The word "secured" only after a whole look, and with its time.**
- Before a restart, a sync switched on or anything replaced: a whole look first.
- To be decided: the nine once a night. About ten minutes each.

## The whole looks of this night (all to the end, no folder silent)
| Mac | Ended | New to us | What it says about earlier words |
|---|---|---|---|
| g1-m21 | 04:11 | 209 | the short rounds had missed them |
| g1-m01 | 04:16 | 13, all written after 02:00 | "no unsecured new work" (00:30) was right |
| g1-m18 | 04:23 | 647, of them 644 new files | never looked at since 1 January 17:07; the backlog there was unknown |
| g1-m07 | 04:39 | 190 | never looked at since 17:16 |
| **g1-m15** | **04:45** | **0** | **"nothing new to secure" (00:46) was right.** A restart costs no saved work in the repository folder as of 04:45, apart from 200 files named in its list |
| g1-m10 | 04:47 | 0 | its backlog has left; 803 of the secured texts were sent since |
| g1-m16, m14 | follow | | |

**A second gap, found 04:38:** a moved file counts as sent by its text, although its new place never left. `paths-that-never-left.py` lists such places: 76 on six Macs without a copy under that place. Their texts are in the store, so its compaction stays held.
