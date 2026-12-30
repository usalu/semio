# 🎟️ The store makes room for what builds have booked (design, 30 December, 03:25)

**In short:** today the hub's store takes every free gigabyte down to 28 GiB, so a build that needs room never finds it, although it books it. From now on the store counts booked room as used. The booking book already exists and already forgets dead builds. New are three things: the store reads it, it separates its own changes from those of the builds, and a build waits a moment until the store has given way.

**Kurz auf Deutsch:** Der Speicher des Hubs nimmt heute jedes freie Gigabyte bis auf 28 GiB. Künftig zählt er gebuchten Platz als belegt. Das Buchungsbuch gibt es schon, tote Builds vergisst es schon. Neu ist: Der Speicher liest es, trennt seine eigenen Änderungen von denen der Builds, und ein Build wartet kurz, bis Platz gemacht ist.

*Read in the code, nothing built. Agreed so far with remote-cache-exec: the three conditions in the last section.*

## What there is today
| Question | Answer in the code |
|---|---|
| Who books? | Heavy builds on this machine (`💽️disk/🎟️booking`). Not: light and "immediate" commands, builds on other machines |
| When? | Before the build waits for memory |
| How much? | What the same build added in earlier runs, plus 15 %, at most 70 % of the disk; without history an estimate |
| When does it end? | When the build ends. **When its process is gone**, at the next look at the book. At the latest after **12 hours** |
| Who looks at it? | Only builds, to see who is before them. **Not the store** |
| Does a build wait? | No, it only says that it would (`waiting: warn`) |

## The rule
> limit of the store = as today, minus the open bookings, never below its lower bound

- **Open booking** = booked − already written, never below 0.
- **Lower bound** = inputs of running checks and jobs (about 2.2 GiB in the night of 29 December) + records of listed plans (1 GiB).
- **Which bookings count:** all builds that have begun, and of the waiting ones only the first in line. A build may wait for memory for an hour; ten waiting ones must not empty the store for nothing.

## The trap: what is "already written"?
Today a build's own share is guessed from how the whole disk changes. Once the store reacts, that goes wrong in both directions:
- The store grows by 2 GiB: it looks as if the build had written them. The booking counts as used up and the build gets nothing.
- The store gives way by 2 GiB while the build writes 2: the disk looks unchanged. The booking stays fully open and the store gives way a second time.

**Cure:** the store looks only at what is neither itself nor swap: used disk − its own size − the swap files, where they lie on the same disk. At the first look at a booking it notes that number. "Written" is how much it has grown since. Whatever the store takes or gives drops out of the sum. **Swap has to go out too** (remark by remote-cache-exec): on the hub it took 1 GiB within a minute at 03:19, the very minute half a GiB had become free. Left in, it would use up the build's booking, and on a crowded machine that is the normal case. Their size is cheap to read on macOS (`/System/Volumes/VM`); where a system cannot say it, it counts as 0.

## A build must not come too early
The store looks about once a minute. A build that starts at once would still find the old state. So: if its room is missing, it asks the store to clean and waits **at most 60 seconds**, with a line that says how much is missing and for whom. Then it goes on as today. It never waits when nothing can be freed. **The line says so honestly:** when the store already stands at its lower bound, it reads "the store can give nothing more", and the build does not wait. In the night of 30 December that was the case: the store held 1.25 to 2.5 GiB, less than the lower bound.

## When somebody dies
| Who | What happens |
|---|---|
| The build | the booking goes at the next look, because its process is gone. **Gap today:** only the process number is checked. If another program gets the same number, the booking lives up to 12 hours. Cure: also compare the start time of the process with the booking |
| The store | it starts anew, reads the book and notes new starting numbers. Until then the bookings count in full; that errs in favour of the builds |
| The book cannot be read | no booking counts, the store behaves as today, one line says so |

## What it does NOT cure
**A check on another machine, like energy's in that night.** Its source goes into the store itself; no build runs on the hub, so nobody books. For that there is remote-cache-exec's small reserve below the floor (512 MB, only for inputs of running checks). Both are needed.

## Red tests, before any code
1. A build books 2 GiB, free room stands at the store's line: the store gives way by 2 GiB before the build starts.
2. The build writes 2 GiB, the store gives way at the same time: it gives way **once**, not twice.
3. The store grows by 1 GiB on its own: the booking stays as large as it was.
4. The build is killed: after the next look the store may grow again.
5. The number of a dead build belongs to another program: the booking does not count.
6. A booking of 500 GiB: the store stops at its lower bound, inputs of running jobs stay.
7. Ten builds wait for memory: only the first one's booking counts.
8. The book is damaged: the store behaves as without it and says so once.
9. Nothing can be freed: the build does not wait, and its line says why.
10. Swap grows by 1 GiB while the build writes nothing: the booking stays as large as it was.

Each as a table of cases that a second implementation in Python computes too; numbers 1, 2 and 4 also with real processes on a small disk image.

## In which order
| Step | Who | Size |
|---|---|---|
| 0 | small reserve for inputs of checks | remote-cache-exec, first in line |
| 1 | the pure rule with its table (limit, open booking, lower bound) and the check of the start time | lean-builds |
| 2 | the store reads the book and uses the rule | remote-cache-exec |
| 3 | the build asks and waits up to 60 seconds | lean-builds |

Steps 1 and 2 land together or 1 first; 3 only after 2, else builds wait for nothing.

## Agreed with remote-cache-exec (30 December, 03:40) / still open
- **Agreed:** only what is not yet written counts; a dead or old booking counts for nothing; there is a lower bound.
- **Agreed:** the starting numbers lie in memory, under booking number plus start time of the process. After a restart of the store the bookings count in full until the first look.
- **Agreed:** the inputs of running jobs are not added up at every look. The last census holds their sum (`classes.leased.bytes`); leased writes admitted since are added. That is rather too high than too low, the right side for a lower bound.
- **Agreed:** step 0 is landed; step 2 follows after step 1. They write the red tests 2, 3 and 8; the others are mine.
- **Open for me:** are 12 hours the right age? Longest build seen decides; I look it up.
