# Hold for rounds that replace the work of other machines

Condition for the first switch-on (coordinator, 23 Dec). Reason: `dec22-0545.md`. It extends the hold of patch 10 (`takeBackRoundV1`, `.cache/f/gates/rounds`, `rounds-held.json`); there is no second mechanism beside it.

## Rule
1. **Counted:** distinct paths with a put, link or delete whose present head was written by another origin. The author of the head counts, not the base. Unknown author counts as foreign. New paths and a machine's own latest work do not count. Results of the replica's own merges count too.
2. **Window:** per origin, sliding, `windowMinutes` = 15, over published and waiting changes together. The count survives a restart. A clock that jumps back does not empty the window.
3. **Limit:** `holdPaths` = 20. The change that reaches it is held with everything still waiting that belongs to it. Paths of one change set stay together, new files and deletes included.
4. **Already out:** what left before the limit was reached cannot be called back. The record lists it, and what it replaced is kept under `lost/`.
5. **While held:** the machine goes on receiving. Its other changes go out: own latest work, new files outside the held sets. Further replacements of foreign heads join the hold until it is released or the window is empty.
6. **The content comparison of patch 10 stays** and can hold earlier. It can never release a hold of this rule.
7. **Head changes while held:** the release shows the new state and needs a new yes. Nothing is published on a head that was not shown.
8. **Unreadable count or record:** counts as held, and the status says so.

## Release
- `repo replica rounds release <id>` shows first: number of files, whose work they replace (files per machine), the largest folders, a few examples, what already left. It changes nothing. Only the explicit yes on the command line releases, bound to the digest of what was shown.
- A person may release everything. An agent may release only files it holds a claim on; one file without a claim refuses the release and is named.
- A release is an event: who, when, why (required), id, number of files, digest. What is replaced is copied to `lost/` first; if a copy fails, that file is not published.
- `repo replica rounds withdraw <id>` takes the head back for the held files; the local versions go to `lost/`.
- English and German, outcomes through `repo-outcome`. Shown in `replica status` and the dashboard with the command.

## The number
From the journal metadata of `g1-server`, 21 Dec 20:00 to 22 Dec 08:00: 4,596 events, of them 1,461 with a base that was not the machine's own last put in this period. For 978 of these the author is unknown, because the path had not been touched before in the period. So this is an **upper bound**.

Holds in these 12 hours, if each is released and the next one counted after a full quiet window:

| Window | 10 files | 20 | 30 | 50 | 100 |
|---|---|---|---|---|---|
| 5 min | 26 | 14 | 14 | 5 | 2 |
| 10 min | 10 | 9 | 9 | 5 | 2 |
| **15 min** | 8 | **7** | 8 | 6 | 4 |
| 30 min | 3 | 3 | 3 | 4 | 5 |

- 05:45 is held at every limit in the table with a 10-minute window; 07:33 (42 files in the window) is held up to 30 and missed at 50.
- 20 in 15 minutes: at most 7 holds in 12 hours, on the machine that writes most for others.
- The data is one machine and one night. The number starts low on purpose; the status counts holds, releases and withdrawals, so that it can be judged later.

## Not covered
- Up to 19 files in 15 minutes pass, and slow writing over hours passes. Patch 10 still looks at their content.
- New files that contradict other work.
- A person or agent who releases without looking.

## Cases (shared, Python oracle, both languages)
05:45 in its real shape; the same split into rounds of 4; 19 and 20 files; own latest work, 300 files; unknown author; window edge; restart in the middle; clock back; change set with new files; delete of foreign files; receiving and other changes while held; head changes between showing and yes; agent with, without and with part of the claims; copy to `lost/` fails; damaged record; release event replayed on another machine; formatter run over 300 foreign files (held, one release).
