# Faster sync, same rules

**The new program sends no file that already lay unsent when it first started. At least 21,454 new and 10,221 changed files stay behind; the number for each machine is in the table "What stays behind".**

**Not ready yet, nothing is asked of you.** The program is written, but not compiled, not tested and not measured (30 December, 23:55). This page says what it is meant to do, so that you can decide quickly once the figures are there.

## What is wrong today
Files you create on a machine often do not reach the others for hours. For every new file the sync asks git whether the project's whole history knows it. Git needs 78 to 99 seconds for that, the sync waits 10 and gives up. So new files stay, and each round costs 10 seconds and more, again and again. Changes to existing files leave meanwhile, and on the other machines they name files that never came. On the evening of 30 December that broke 33 places in the shared state.

## What gets faster
- **New files leave** once git has answered, a minute or two after you wrote them, not after hours.
- **Rounds get short:** git is asked beside the work, and nothing waits for it.
- **Less memory during a round:** by calculation about 30 MB for a table that takes about 400 MB today.

## What stays as it is
- **Whose text wins.** No rule about that changes, neither for better nor for worse. When two people change the same file, the sync decides as it does today, and it can still set a text aside. The program that is meant to cure that is separate and not ready.
- **Old unsent files stay where they are.** About 21,000 files on your machines were never sent. An answer from git alone would send them all at once, old leftovers among them. So at its first start the program writes a list of everything unsent, also of changed files, and holds what is on it. You see the number in the machine's status. A file you change afterwards is sent. We bring the rest in one set at a time, as now.
- **A machine that joins** holds only files that differ from the shared state, normally none.
- **A large mistake stays on one machine.** More than 500 new files within ten minutes pause the sending of new files there until somebody confirms. This brake is new.

## How a held file leaves
- **One file:** change it and save it. Saving it without a change is not enough.
- **Many files:** we check them and bring them in as sets, as now.
- **The pause after more than 500 new files:** somebody confirms the number on that machine. The command for it comes with the final version; until then only we can do it.

## What stays behind
| Machine | New files | Changed files | Counted from its copy of |
|---|---|---|---|
| g1-m01 | 1,292 | 1,163 | 30 Dec 04:43 |
| g1-m02 | 3,772 | 1,749 | 30 Dec 17:01 |
| g1-m03 | 2,499 | 52 | 30 Dec 21:51 |
| g1-m05 | 4,459 | 3,056 | 29 Dec 22:13 |
| g1-m06 | 1,205 | 130 | 30 Dec 06:45 |
| g1-m08 | 1,641 | 1,630 | 30 Dec 12:29 |
| g1-m10 | 3 | 92 | 30 Dec 21:36 |
| g1-m11 | 1,095 | 732 | 30 Dec 12:02 |
| g1-m12 | 446 | 132 | 30 Dec 04:38 |
| g1-m15 | 361 | 28 | 30 Dec 21:06 |
| g1-m17 | 643 | 275 | 30 Dec 06:58 |
| g1-m18 | 26 | 7 | 30 Dec 21:20 |
| g1-m20 | 1,528 | 697 | 30 Dec 13:11 |
| g1-m21 | 35 | 10 | 30 Dec 22:04 |
| g1-m22 | 2,449 | 468 | 30 Dec 20:20 |
| **Together** | **21,454** | **10,221** | |

g1-m07, g1-m14 and g1-m16 have none left. Of machines that are not named here we have no copy.

**These are lowest numbers, not exact ones.** On g1-m10 we read two folders completely in the night to 31 December and found 108 waiting files there; this list knew 61 of them. How complete it is for the other machines is not known.

The same file can wait on several machines and is then counted on each. The copies are from different times, so the real numbers at the first start will differ somewhat; each machine then shows its own.

## What it does not cure
- A file that somebody deleted can come back when another machine still holds a changed version.
- While a very large git pack is being copied, a machine writes no other file. The cure is written and comes as the next step.
- What you save in the minutes while the program is exchanged may land on the list. It then stays until you change it and save it once more.
- New files with an old date (unpacked from an archive, for example) count as old and stay until you change and save them.
- Deleting works as today: a file deleted before the first start is not on the list.

## A danger you should know
Eight machines only receive at the moment: g1-m01, m02, m06, m11, m12, m17, m20 and m22. If their sync restarts at the wrong moment, they may begin to send, and thousands of old files would go out over the present state. One thing that prevents such a restart today is a check that fails on eight small files. **Whoever repairs those files must first have the new sync program, or its list of unsent files, on these machines.** Details: self-check-and-silent-machines-2026-12-31.md.

## In which order it would go out
1. One machine that sends today and holds little: g1-m14 has no old unsent files.
2. The other machines that send, those with few old files first.
3. The eight silent machines last, one at a time. The new program looks for its seal every minute, so there it begins to send **by itself**. Its list has to hold everything old at that moment; a test shows exactly this before the first machine gets it.

## How to go back
The old program file stays on the machine. Going back is the same command with the old file, by the plan about 5 minutes. The new program changes no stored data; it adds the list of its first start, one copy on the machine and one in the shared store. If you go back to the old program and forward again, what lay unsent in between is added. If the list is lost, the machine sends no files and says so.

## What you would decide
Whether one machine, g1-m14, may run it for some hours. You would be at that machine for the first hour, because macOS may ask for a permission.

## Figures
| Same made-up data, both programs at the same time, three runs each | Today | New |
|---|---|---|
| 600 new files, git too slow: sent within 60 s | 0 (two runs) | not measured |
| 6,000 new files | not measured | not measured |
| A change's way to the other machine | 15 to 34 s (two runs) | not measured |
| Memory | not measured at real size | not measured |
