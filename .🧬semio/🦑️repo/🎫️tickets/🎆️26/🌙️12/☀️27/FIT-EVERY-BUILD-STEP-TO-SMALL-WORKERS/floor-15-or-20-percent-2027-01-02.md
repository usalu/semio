# Memory floor: 15 or 20 percent?

2 January 2027, 09:30, lean-builds. The floor is the free memory that the gate leaves untouched when it lets a job begin: 2,457 MB or 3,276 MB on a Mac with 16 GB.

**Recommendation: stay at 15 %.** 20 % would cost the small Macs about eleven hours of waiting a day together, and I find no sign that it would prevent pressure.

## Your four questions

| | 15 % | 20 % |
|---|---|---|
| **Danger:** pressure within 10 minutes after the jobs in question | 9 of 16 (56 %) | these jobs would have waited; at moments with equally little free memory and no such job, pressure came in 62 % of cases |
| **Waiting, real large requests of 18.5 hours** | as it is today | 61 of 297 held longer: middle 2 to 4 minutes on most Macs, 3 over an hour |
| **Extra waiting a day** | - | g1-m18 337 min, g1-m07 294, g1-m10 33, g1-m16 6, the others 0 |
| **Jobs ended by the guard** | not comparable, see below | not comparable |
| **4 GB build on g1-m10:** enough memory | 14 % of the time | 6 % of the time |
| **4 GB build on g1-m10:** no start within 6 hours | 67 % of start times | 79 % of start times |

- **The worst wait** is capped at one hour in my calculation; three requests reached that.
- **Jobs ended:** I have no figure for seven days. The Macs publish only their last few events, and this morning's new guards begin from zero. Known: on g1-m15 the guard ended 7 jobs between 1 January 21:35 and 2 January 03:05.

## Was the week at 20 % better?
15 % came between 21 and 25 December (the exact time is not recorded). Seven small Macs, without g1-m14:

| | Pressure per Mac and day | Swapping | Free memory, mean |
|---|---|---|---|
| 18-24 December (mostly 20 %) | 0.6 to 1.3 h | 0 to 1.4 MB/s | 7.6 falling to 5.8 GB |
| 26-27 December (15 %) | 0.7 to 1.3 h | 1.2 to 2.0 MB/s | 5.6 to 5.2 GB |
| 28-31 December (15 %) | 2.9 to 6.0 h | 2.2 to 18 MB/s | 5.7 to 4.5 GB |
| 1 January (15 %) | 10.1 h | 26 MB/s | 4.1 GB |

- **At first sight 15 % looks bad, but it is not the visible cause:** in its first two full days pressure was as before. It rose only from 28 December.
- **What did change steadily is free memory:** from 7.6 to 4.1 GB, already falling before the floor was changed. What took it I have not proven here; the page on memory goes into it.

## What it means
- **The floor is not what keeps large builds out.** g1-m10 rarely has 4 GB to give with either value. Of the five Macs I looked at, only g1-m14 often has it, and that one is closed to our jobs.
- **More room comes from memory that is freed,** not from this number.

## How sure is this?
- **Small number:** 16 jobs decide the danger question. It shows no harm from 15 %; it does not prove that there is none.
- **Requests:** recorded from 1 January 15:00 to 2 January 09:30, a period with much pressure. Seven days of single requests do not exist; free memory and pressure do go back that far.
- **The waiting is a replay:** jobs that wait would also have changed the memory for others.
- **Simplified:** the small lane for short calls and the extra charge under pressure are left out, so the real waits are longer with both values.
- **Added 11:10:** with the lane of 1,024 MB counted in, a 4 GB build could have started on g1-m10 in 4.6 % of the week at 15 %, not in 14 %. The extra charge for a full swap changes that figure by nothing (`surcharge-replay.ts`).

## If 15 % stays
- The word in the policy (`ebb32a89…`) lands alone at noon. One test row was written for 20 % and has to change; I do that before.
- The 25 red test cases that hang on the floor then learn 15 %.

Scripts: `floor-days.ts`, `floor-after.ts`, `floor-eras.ts` in `~/.local/share/semio/hold-watch/`.
