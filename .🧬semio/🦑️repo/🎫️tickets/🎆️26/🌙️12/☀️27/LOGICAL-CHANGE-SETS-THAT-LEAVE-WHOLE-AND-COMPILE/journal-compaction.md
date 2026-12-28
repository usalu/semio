# Compacting the journals: what it would do now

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
