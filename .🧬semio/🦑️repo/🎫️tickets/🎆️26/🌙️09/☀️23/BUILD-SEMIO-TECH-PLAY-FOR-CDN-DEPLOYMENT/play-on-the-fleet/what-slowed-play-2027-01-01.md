# 🐌 What cost play the most time in the night to 1 January 2027, sorted by lost minutes

Counted from the pool's log and the job outputs, 31 December 22:40 to 1 January 05:10 (`lost-minutes.py`, `mac-hours.py`, `stretches.py`). In Mac minutes: two Macs waiting ten minutes each are 20. Each number says how it was found. Rows may overlap where it is said.

**What came out:** 9 components finished with descriptor, 50 tries, 568 Mac minutes inside them, 266 of these in tries that ended green. In the broad run from 00:42 to the pause at 03:53 three Macs had 573 minutes: 302 with a piece of play, 121 with pieces of others, 150 with none.

| # | What | Mac minutes | How found | State | Who |
|---|---|---|---|---|---|
| 1 | **A Mac was open but took no piece of play:** g1-m07 105, g1-m10 38, g1-m22 7. Too little disk on g1-m07 (10 to 11.4 GiB, 12 needed), too little memory to grant on the others | **150** | counted | open | remote-exec (lanes stay behind after a job, up to 3.3 GiB each), worker-readiness |
| 2 | **Stopped at the last step for memory, because a grant cannot grow:** stdio-media three times, mathematical once. Each came after all the other work | **93** | counted, 4 tries | open, needs the native release | remote-exec |
| 3 | **One macro crate made about 110 units compile anew in every job:** 6.2 minutes each, in about 12 jobs until 00:24 | **about 74** | 499 s before, 128 s after, times 12; overlaps with rows 2, 4 and 5 | **mended 00:13:58** | lean-builds, done |
| 4 | **The last two crates of a component,** one after the other, up to 10.6 minutes (stdio-bim) | **68** | counted, 20 green builds | open | lean-builds |
| 5 | **Stopped by disk or memory guard:** stdio-image on g1-m02 and on g1-m07 | **55** | counted, 2 tries | partly: it no longer goes to these Macs | as row 1 |
| 6 | **Waiting for memory after a Mac had taken the piece** | **47** | counted, 21 times | partly mended 22:46 | as row 2 |
| 7 | **Handing over:** sending the source, lane, clearing up | **41** | counted, 50 tries | better with a fixed digest | remote-exec |
| 8 | **The describing tool, about 3 minutes in every job although nothing of it is new:** some 430 crates are restored one by one for one finished program | **39** | counted, 10 builds | open | lean-builds or remote-exec: keep the finished program in the store |
| 9 | **Stopped because the Mac's own people waited** | **35** | counted, 3 tries | right as a rule; loses all finished descriptors | remote-exec: a job takes its lane along |
| 10 | **Red by the code:** one missing dependency line (PDF), XLSX half sent | **23** | counted, 4 tries | PDF mended, XLSX waits | live-is-whole, authors |
| 11 | **Own store empty,** everything over the hub | **about 15** | estimate from nest and mathematical; the Macs clear below 24 GiB | open | worker-readiness, lean-builds |

Not in the table, since it is a decision and no loss: others' pieces before play (121 minutes until 03:53), and the pause since then.

## What to do first, by what it gains

1. **Free disk, rows 1, 5 and 11: 220 minutes.** The two stages that let a job take its lanes with it; then a Mac stays above 12 GiB, and above 24 it keeps its own store.
2. **Grants that can grow, rows 2 and 6: 140 minutes.** A piece needs its 4,000 MB only in the last minutes. Until then it could start with 2,500 on many more Macs. Native release.
3. **The last two crates, row 4: 68 minutes,** and with them the peak of 4,000 MB. The same cure serves both: smaller last crates. They also make the files large (137 to 309 MB raw).
4. **The describing tool as one finished program, row 8: 39 minutes.** For the 25 small components still open it is more than half of their time: 3 of about 5 minutes.

## What already helped

- Macro crate: a full repeat of stdio-media went from 787 to 115 s, on a Mac that had never built it 165 s.
- Describing with the component: 982 to 331 s.
- Searching for undeclared crates by reading (`undeclared-crates.py`, 25 s) found four faulty manifests before three of them cost a run.
