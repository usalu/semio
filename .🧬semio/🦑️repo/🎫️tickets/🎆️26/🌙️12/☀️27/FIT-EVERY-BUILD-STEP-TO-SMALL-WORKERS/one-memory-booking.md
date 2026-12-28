# One memory booking for everything

28 December 2026. A page to decide on, nothing is built. Figures from tonight unless said otherwise.

## What is wrong today

Every kind of work books memory in its own way, and nobody adds it up.

| Who | How it books | What happened |
|---|---|---|
| One compile step | from its history; the first time guessed from lines of code | 5.2 GB booked, 8.6 used (g1-m21) |
| Tool build | 256 MB, then 2 GB, kept while it only waits | six at once: 12 GB booked, 1.5 used |
| Graph calculation | a fixed start price per process | first process set the price to 690 MB instead of about 2,100 |
| Checks, tests in the repo | their own class, partly measured | mostly right |
| Tests in scratch copies | not at all | 45 GB unseen on the hub, 03:12 to 03:40 (report of the main session) |
| Builds started past our launcher | not at all | two linkers of 5.7 and 5.9 GB on g1-m06, two restarts |
| Services (sync, AI servers) | use plus 128 MB | right, but the sync jumps by 1 to 1.5 GB within seconds |

Too small a booking ends in a full machine, too large a one in waiting: a 5 GB type check waited nine minutes with 10 GB free.

## Proposal: one rule, four parts

1. **One price list per machine and kind of work,** filled by measurement: the highest value of the last runs plus a margin. A named start price while nothing is known. Every booking says "measured" or "assumed". A price from another machine counts until there is an own one.
2. **A booking lives as long as the work.** Who waits for a lock, a download or a person gives it back and asks again.
3. **A booking follows the use:** it grows when the work grows, before the memory is gone, and shrinks when it does. Whoever needs far more than booked is stopped by its own limit, not by the guard of the machine.
4. **What did not book is counted all the same.** The gate subtracts what is really used by everybody, ours or not, before it admits anything.

**Effect:** the same work with fewer waits and fewer restarts. How much is not measured. For the six tool builds of 02:56 it was replayed: 3 to 5 GB (see "Checked"), not 10 as this page said first.

## The last step: work of ours that nobody booked

Asked by the main session after the 45 GB. My recommendation: **yes, in two stages.**

**Stage 1, name it (no risk).** When memory is critical, the status, the log and the notice name the largest process that has no booking: size, age, program, folder it was started in, in English and German. Whether ours or not. No arguments of foreign programs are shown, they can hold private things.

**Stage 2, end it, only if ALL of this holds:**

- memory is critical (the guard's level "danger", not "guard"), for at least two readings;
- the process has no booking, neither itself nor one of its parents;
- it was started by our work: its working folder lies below the checkout, `~/.l`, `~/.cache/w` or the scratch folder of a session, AND its program is a runtime or compiler we use (bun, node, python, cargo, rustc, a linker, a test program below these folders);
- it holds more than a high limit: the larger of 6 GB and a quarter of the memory;
- it is the largest such process; one at a time, first asked to end, then ended after 10 seconds.

**Never:** a program of the user, an editor, a browser, the Claude apps, a terminal, a shell itself; nothing whose folder cannot be read; nothing in "observe".

| For | Against |
|---|---|
| Would have caught the 45 GB (a scratch copy). NOT the two linkers on g1-m06: they came from a person's copy, `~/t/s26`, which is left out on purpose | A person may work in a copy below `~/.l` or a similar folder and lose a long build |
| The machine stays usable for the person | "Started by us" is a guess from the folder; a wrong guess costs somebody's work |
| | One more thing that ends processes; mistakes there are expensive |

So stage 2 only after stage 1 has run for some days on all machines and its log shows that everything it WOULD have ended was ours. A person's copy such as `~/t/s26` is deliberately not in the list.

**Cheaper and first:** tests in scratch copies run only through a wrapper with a limit (fast-landings builds it; my agents use `limit.py` until then). It ends the right process early and needs no guess.

## Order (asked for by the main session, 28 December)

Each part brings something by itself and can land alone. Sizes are my estimates: small = up to 100 lines, medium = 100 to 300, large = more; tests not counted.

| # | Part | Brings by itself | Size | Needs a new native program |
|---|---|---|---|---|
| 0 | Limit for tests in scratch copies (fast-landings) | no second 45 GB case | small | no |
| 1a | **Price list from measured peaks, graph calculation** (`owner-pool-start-price-stage`, in the morning bundle) | a 16 GB Mac starts 2 processes instead of 5 | done | no |
| 1b | Price list for tool builds: old high values out, the measured one counts (point 2 of `sealed-publication-holds-only-while-working-stage`) | bookings follow what a build really holds, about 1.1 GB instead of 2 | small, being written | no |
| 1c | One common store and function for prices (machine, kind, highest values, margin, "measured" or "assumed"); checks, tests and AI servers move to it one after the other | the same rule everywhere; every wait says whether its price was measured | medium, then small per kind | no |
| 1d | Compile steps: the first booking from a peak measured on ANY machine instead of from lines of code | the known large crates are booked rightly the first time | medium | **yes**, the broker is native |
| 2a | Give back while waiting: tool builds (point 1 of the same stage) | about 10 GB only when several builds want the SAME part; when they want different ones nobody waits and nothing is given back. 3 to 5 GB of the gain at 02:56 come from 1b, not from this | small, being written | no |
| 2b | Give back while waiting: every other holder that waits for a lock, a download or a person; first a list of who does it | fewer long waits with free memory | list small, repair small each | partly |
| 3a | Count the unbooked: the gate subtracts what is really used by everybody. First check how much of it the gate does already (it reads the free memory) | no admission into a machine that is full of foreign work | small to medium | for native callers yes |
| 3b | Stage 1: name the largest unbooked process and write down what stage 2 WOULD have ended | the proof for or against stage 2; people see the cause of a full machine | small | no |
| 4 | Stage 2 | see above; only after a yes of the user | small | no |

**When:** 1a, 1b and 2a are under way. 3b comes next, as a small stage after the running ones. 1c, 2b and 3a begin after the morning's landings and the measurement of the 9 GB crate. 1d joins the list for binary 1 (`binary-1-conditions.md`).

**How we see that it works,** from the published records, before and after each part: booked against used memory over all machines; minutes waited for memory; stops and restarts by the guard. The figures "before" are taken on the 28th, before the first part lands.

## Checked: the moment of 02:56 replayed (28 December, 06:00)

Record: six tool builds, 12,288 MB booked, 1,520 used; four of them held four DIFFERENT locks, so they built different parts; two are unknown. The rest is assumed (300 s per build, 330 MB for a builder, 110 for a waiter).

| Case | Highest booked, old | with the stage | Finished builds |
|---|---|---|---|
| six different parts (the record points there) | 12,288 MB | 9,216 on the first run, 7,440 after one measured run | 6 and 6 |
| all six the same part | 12,288 MB | 4,096 for a moment, then 1,536 | 1 and 1 |

The type check that waited nine minutes would NOT have got in at that moment under either text: three other bookings alone left too little. So "10 GB freed" is not true for that moment; 3 to 5 GB are.

## Open

- Which of today's bookings are read only by the native program: they change only with a new one.
- macOS compresses memory: the resident size of a process can be far below what it really holds. The guard's measure (physical footprint) is the right one for prices; a simple wrapper sees only the resident size.
- The jump of the sync service should shrink at its source (`save-lean-stage`), not be booked permanently.
- The user decides on stage 2, since it ends processes that nobody registered.
