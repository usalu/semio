# Compacting the journals: what it would do now

> **Corrected on 28 December, 20:25 (found by worker-readiness, checked in log and source).** What stops the nightly run is not the text file. After "The code of the worktree does not start" the sealed code runs instead, writes its snapshot and then fails with `ENOTDIR … v1/deletes/._g1-m07`: the ledger reads macOS's `._<machine>` files as folders. That happens while it gathers what to keep, just before it would collect contents.
> **So until the decision: do not repair that code, and do not delete the `._*` files in `/Users/Shared/semio-store/v1/deletes`** (17 today). Either one lets the next run at 03:30 collect two weeks at once. The run of 28 December did not get that far (ended from outside, exit 143, sender unknown).
> What it would collect: contents nobody refers to, older than 3 hours. That includes new files a worker uploaded but could not publish, unless the worker touches them again. The sentence below about the text file is therefore wrong as a reason; leaving the file alone does no harm.

28 December 2026, 06:30. Read and calculated; nothing was run.

## Is there a designed one, and why does it not run?

Yes. `tech.semio.fleet.compact` on the hub, every night at 03:30; the setting `replica.compaction.automatic` is on. It writes a snapshot, removes journal segments that lie below it and are older than 3 hours, removes contents nobody refers to, and keeps two snapshots.
The last record of a finished run is of 13 December, and it removed no segment. Last night it stopped at its start: "The code of the worktree does not start (🧩️change-group/📖️texts/🔣️.json: languages must be a non-empty list of names)". That line is 13 times in its log; the file is on live since 24 December. Why the runs between the 13th and the 24th removed nothing is not known.
**Do not repair that text file before the decision: the next night would compact by itself.**

## What it would take away (calculated by its own rule at 06:28)

211 segments, 301 of 320 MB. About 19 MB stay.

| Machine | Has not read of it |
|---|---|
| m19 (retired) | 301 MB |
| m05 | 71 MB |
| m04 | 66 MB |
| m12 | 44 MB |
| m13 | 37 MB |
| m22 | 5 MB, only behind at the moment |
| all others, the other unsealed ones too | nothing |

The rule leaves out machines that are silent for 12 hours or report `sync: false`. m12 and m22 fall under that now.
The machines in the table would meet a gap in the journal. They declare `snapshot-resume`, but the code says that this does not suffice to jump a gap safely (`journal-gap-jump`); no machine declares that. Their files stay on their disks; how the old program treats unsent work at a gap was not tested.

## A loss for everybody

The running program recognises an old content that comes back by looking it up in the journals. Without them, only the committed history and its local memory remain. Old files of a machine that is behind could pass as new work.

## How much shorter would a pass be?

One full read seems to cost about 47 s (a short pass took that on m11 and m22; inferred). A pass makes up to three. So it saves perhaps 1 to 2.5 minutes of 15 to 17. Not measured.

## Recommendation

Not today. If it is wanted later: first m22 up to date and m12 decided, a full copy of the segments beside the store, then once by hand, not by the nightly service.

## The hold (28 December, 20:45)

`compaction-hold-stage`: a switch in the tree, `🗜️compaction/✋️hold/🔣️.json`. Asked by `📜️script.ts` before any code is chosen, and again by the two removing functions. Missing or unreadable means held. Exit 79.

| Way in | Runs | Sees the hold |
|---|---|---|
| nightly job `compact --collect-blobs` | script | yes, also when it would fall back to sealed older code |
| script `compaction --apply`, automatic compaction of the script daemon | script | yes |
| `repo replica compaction --apply`, also called by the disk recovery | installed native program | **no**; stopped by the store's lock `v1/compaction.lock`, dated ahead by the main session to 4 January, 20:00 |
| `repo replica compact`, by hand only | installed native program | **no**, and it takes no lock; only a word to all sessions |

Saved: all contents nobody refers to, 34,691 files, 1.75 GB, in `~/.local/share/semio/unreferenced-contents-2026-12-28/`.

**Snapshots fill the hub:** 159 files, 52 GB, about 3.3 GB a day since 13 December. Removing old ones alone would be a smaller step than the whole compaction. Open: does a machine that is far behind still need an older one?

## Letting it run again: only after the user's yes, in this order

Two brakes hold it: the switch in the tree (script ways) and the lock folder in the store (the native way, also the disk recovery). Both have to go; the lock last, because from then on the disk recovery can start the compaction by itself.

1. **Before:** the stuck new files are published; m12 and m22 are up to date or given up; the machines that report `sync: false` are looked at (the rule for journal parts does not wait for them); a fresh copy of the journals and of the contents nobody refers to (`unreferenced-contents.py`, `save-unreferenced.py`).
2. **Repair the ledger** (`🔁️replica/🧯️delete-breaker/🗑️ledger/🟦️.ts` must skip `._*` names). Without it the script way still ends at `._g1-m07`, just before it collects contents.
3. **Switch:** in `🗜️compaction/✋️hold/🔣️.json` set `"held": false` and state the new date and reason. Wait until all machines have it. Without a reason in both languages the release does not count.
4. **Look first:** `repo replica compaction --plan` names what would go and removes nothing.
5. **Lock:** remove the folder `/Users/Shared/semio-store/v1/compaction.lock` (dated ahead to 4 January, 20:00; from 22:00 that day it no longer holds by itself).
6. **Run once by hand and watch,** not by the nightly job.

To hold again: `"held": true` in the switch, and the lock folder dated ahead. The second is needed until a native program that knows the switch runs everywhere.


## One more condition (28 December, 23:57, decided with the main session)

The collection also removes contents that no journal names. Such a content can be the only copy of an edit that was never sent: the sync copies a text into the store before its checks, and later may replace the author's file. So the collection must not run again before these contents (34,691 on 28 December, 1.75 GB, copied to `~/.local/share/semio/unreferenced-contents-2026-12-28/`) are matched with the `lost/` folders and with the unsent files of the machines.

## 1 January 2027, 12:31: counted again (fast-landings and the coordinating session asked whether fewer files would shorten the rounds)
293 files, 388 MB, oldest 23.7 days. By its own rule 269 could go (366 MB), 24 would stay. Read by every Mac but m19 and m09: 160 (all older than 7 days), 133 would stay. Unread and not asked by the rule: m12 84, m13 86, m04 106, m05 109.
**Corrected: the disk recovery no longer calls `compaction --apply`** (live, `🧹️disk-recovery/🧬️schema/🔣️.json` "replica-store": collector manual; `🔌️real/🟦️.ts` "No writer of the recovery calls this", with a law test). The line in the table above is out of date.
Advice: not before the memory "was this text ever sent" lives outside the journals (third build, item 14).
