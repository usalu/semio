# ⏱️ m18: turn length against what arrived and the load of the hub, 29 December 2026

| End | Turn s | Publish s | Events others wrote meanwhile | Applied (its log) | Hub load, middle |
|---|---|---|---|---|---|
| 03:24:39 | 405 | 396 | 50 | 4 | 58.5 |
| 03:30:50 | 371 | 334 | 23 | 184 | 56.4 |
| 03:45:14 | 864 | 473 | 120 | 220 | 67.4 |
| 04:02:25 | 1031 | 946 | 76 | 1 | 60.9 |
| 04:15:33 | 788 | 779 | 54 | 136 | 67.5 |
| 04:29:29 | 836 | 826 | 77 | 120 | not known |
| 04:40:45 | 676 | 666 | 149 | 31 | 74.8 |
| 04:52:28 | 703 | 695 | 116 | 32 | not known |
| 05:05:55 | 806 | 799 | 66 | 46 | 55.5 |
| 05:17:04 | 670 | 661 | 290 | not known | 70.4 |
| 05:36:45 | 538 | not known | 308 | not known | 91.5 |
| 05:46:17 | 572 | not known | 30 | not known | 63.7 |
| 05:57:52 | 693 | not known | 271 | not known | 56.3 |
| 06:08:23 | 633 | not known | 58 | not known | 55.4 |
| 06:25:58 | 1055 | 1046 | 648 | not known | 50.6 |

Ends and lengths after 05:17 come from the readings of `activity.json`, so the end can be off by some seconds. Events: journal segments of all other machines, by their clock. Load: `hub-load-of.py`, the metric rings of the hub. The number of waiting blobs is not usable: the record lists at most 256 (inferred: it read 256 at every reading from 05:49 to 06:28).

## Whose processors, whose work
- The 100 percent are the **hub's** ten cores, not m18's. **m18 itself is nearly idle**: 12.2 percent busy, load 2.1 on 10 cores (its record of 06:28:59, in the middle of a long turn; one reading). So its turn works on about one core or waits.
- Hub, middle values of the last three hours (its own rings, one row a minute): processors 100 percent, load 64, processes of the repo tools 188 percent of one core (about 2 of 10 cores), highest 318. The rings name nobody else.
- Hub, one look at the processes at 06:29:07, in percent of one core: tests, stages and other bun programs 246, `fseventsd` 106, one git command (`filter.lfs.clean`) 93, `nfsd` 90, Python programs (mostly the readers of this ticket) 82, replica daemon 50, Spotlight 69. So on the hub it is mostly tests and what file changes cause, not the sync itself.
