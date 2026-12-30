# 🗣️ What git answers to the question "did the history touch these names", and what each program does

29 December. Read in the source; "today" is the installed and live text, "candidate" the frozen text of 08:40, "repaired" `next-binary-repair-stage` (not compiled).

Checked again row by row against the source at 13:00 (live `publish` and `committed`, stage `next-binary-rounds-stage`). "New name" is a file no journal knows; a name our own journal entry is the newest of is sent in every row.

| git's answer | today, new name | candidate of 08:40 | rounds stage, round 2 | after the repair due |
|---|---|---|---|---|
| no `.git` at all | sent | sent | sent | sent |
| `.git` that is no repository ("not a git repository") | sent | **held for ever** | sent | sent |
| repository without a commit | sent | sent | sent | sent |
| newest commit readable, name untouched | sent | sent | sent | sent |
| damaged or missing object, an older commit answers, name untouched | **sent** (an earlier version of this table said "held": wrong) | **held**, reason `history`, no finding | **held**, same | sent |
| same, name touched by the older commit | held, `history` | held | held | held, finding after an hour |
| no commit readable, "dubious ownership", git not found, killed, cancelled | held, asked again | held, `history-wait` | same | same |
| slower than 10 s | held, asked again every round | waits in the background, everything else goes out | same | same |
| damaged index | not read by this question | same | same | same |

A deleted name that comes back needs a complete answer in every program; an incomplete one holds it (`history`).

The tip of the history (`committed_tip`) had the same gap: "no repository" left every kept answer unused. Repaired too.
