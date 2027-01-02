# 🔐️ Two Macs stood still; a permission window of macOS is NOT shown

**Corrected 05:20. The reasoning below was wrong for g1-m03 and is open for g1-m06.** g1-m03 came free by itself between 05:12 and 05:17. Nothing new had arrived or been handed over there before the hang. Its service started anew by itself at 02:16:52; the native program was not ready after 900 s, the checkout's code does not start (exit 70), and since 02:35:28 a sealed script version runs, with its sync still off. The load of 28 at 02:16 was that start, not a session. What caused the hangs is not known: a stuck connection to the hub's store and a stall of the file system are left.

The part about moving the checkout stays as a thought for later. To it belong: services at login, sessions, build stores, absolute paths in lock files. A link at the old place probably does not help, because macOS judges the real path (inferred).

2 January 2027, 05:17, by worker-readiness. Marked: **measured**, **read**, **inferred**.

## What hangs (measured 05:13 to 05:15)
| Asked through the gate | g1-m06 | g1-m03 | g1-m12, for comparison |
|---|---|---|---|
| ping | at once | at once | at once |
| free disk, load | at once | at once | at once |
| list the root of the checkout | no answer in 40 s | no answer in 40 s | 1.1 s |
| read two files of the checkout | no answer in 40 s | no answer in 40 s | 0.6 s |
| look below `.cache/f` | no answer in 60 s | no answer in 60 s | 0.7 s |

- So it is not one file and not only `.cache`: **everything of the checkout hangs, and the checkout lies below `~/Documents`. Everything outside answers.**
- **Since:** g1-m03 01:56:45 (at 01:53 it still read there), g1-m06 04:53:42.
- **For whom:** for our gate and our sync service. Whether a session on that Mac can still read there is not seen. On g1-m03 the load rose to 28 at 02:16, so something went on working.

## Why I think it is a permission window of macOS (inferred)
Our own module for this (`🏡️resident/🔐️consent`) knows two cases: a refused call answers at once with an error, and **a call that does not come back means that a window waits for an answer**. We see the second. Against a broken disk speaks that both Macs write to the same disk elsewhere. A hanging network drive is not ruled out, but the store is a different folder.
g1-m08 had the same picture on 22 December (entry g1-server-1251, "consent hang"; the trigger was not proven then either).

## What only the user can do
At g1-m03 and g1-m06: look whether a window asks for access to the Documents folder, and answer it. The asking program is probably `SemioFleetHost` or `repo`; I cannot see its name from here. None of us answers such a window or goes round it.

## The lasting cure: a checkout outside the guarded folders
macOS guards Documents, Desktop and Downloads. Below `~/semio` no such window would come (read in our module: "a checkout that needs no consent").
**What a move touches on each Mac, as far as I can see:**
1. The sync stops, everything unsent is secured by a WHOLE look, the folder is renamed on the same disk. The renaming itself is quick.
2. Every place that keeps the full path: the services at login, the entry program's record, caches and the state folder named by a hash of the path, mounted images. Rust keeps full paths as well, so its store is probably built anew.
3. The user's AI sessions are tied to the old folder. They would have to be opened anew in the new one. **That is the real price.**
4. While some Macs are moved and others not, every place where a path is written out must work for both.

**Cost in hours: not known.** I would try it on a trial Mac first and name a time then.

## Smaller and sooner: one and the same identity
- **Read:** the yes of macOS belongs to an identity, and ours is meant to stay the same when the runtime changes. But our programs are signed with a certificate of each machine: here the host app names `semio-g1-server`, the sync program `Uelis-Mac-mini-2`.
- **To be found out:** whether a program that is laid by `adopt`, signed elsewhere, counts as a new identity and makes macOS ask again. **If so, every new sync program could stop a Mac exactly like this.** change-sets has to know that before g1-m14.

## What macOS' permission service says (asked once each, 05:22:39)
No line about our programs in 15 minutes on g1-m06 and g1-m03; on the healthy g1-m12 18 lines, a check every ten minutes. So on g1-m06 our host program stands still before it asks macOS anything. This speaks against a window, without excluding it: questions in the name of another program, and those older than 15 minutes, do not show.
