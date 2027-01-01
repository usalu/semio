# What a silent machine sends when its sync starts again (31 December, 00:39)

**It does begin to send, within minutes, but slowly: not a flood, a stream over a day.**

## Measured in the journals: two machines that were "unsealed" on 28 December and send today
| | g1-m03 | g1-m15 |
|---|---|---|
| Sync started again | 30.12. 02:42 | 29.12. 22:30 |
| First entry | 02:47 | 22:38 |
| First 10 minutes | 16 | 10 |
| First 3 hours | 770 | 146 |
| First 24 hours | 3,832 | 1,349 |
| Of its puts in 24 hours: over another machine's text without having had it | 19 | 30 |
| Of its puts: an OLD version of the same path again | 17 | 2 (one of them `Cargo.lock`, after 2 minutes) |

- What people wrote anew on these two in those 24 hours is in the numbers and cannot be told apart.
- "Over another text" is judged from the journals of the last 16 days.
- Not in the numbers: conflicts that a receiving machine held back.

## Why slowly (read by change-sets, earlier)
New files need an answer of git's history within 10 seconds; without it they stay. Edits do not need it and leave at once. That this explains the slow stream here is inferred. When git answers fast, for example after a restart of the whole Mac, more could leave at once. So the numbers above are no upper limit.

## The guard
`unsealed-guard.py`, running since 00:35:30: a real new entry in the journal of one of the eight -> `sync-off` for that machine, then a list of what went out (`unsealed-sent.jsonl`). By the numbers above that would be a handful of files.

## Is there a switch "receive, but do not send" in the installed program? (read in the text of the commit of 21 December, 00:17)
- Three things make the sync receive only: no seal at the start; a running reset (rebaseline); its own retirement entry. But the daemon does no work at all for a retired machine, so it would not receive either. A reset ends by itself and then sends.
- So: no such switch found. `sync-off` stops both directions and survives a restart.
- A limit on how many files a start may send: none found. The brake exists for deletions only.

## What could start them unseen (31 December, 00:51, from change-sets' reading)
The TypeScript self-check of the shared worktree fails today, first at `pending-restores/🧬️schema`, with seven text files behind it. If a landing mended it, every sync would restart on the new code and ask for its seal again; the eight would probably begin to send. So no such mend before the eight are dealt with. Finished stages that would do it: `self-check-last-schema-stage` and `self-check-catalogues-stage`; Fast landings has been asked to hold them.

**Corrected on 1 January 2027, 07:21 (change-sets):** this was read on the TypeScript side. The Macs run the native program. It restarts on new code only when it has a native program built from exactly that code, from a sealed copy in the store or built on the Mac itself (`native/build.json`). Without one it goes on waiting, whatever the self-check says.
