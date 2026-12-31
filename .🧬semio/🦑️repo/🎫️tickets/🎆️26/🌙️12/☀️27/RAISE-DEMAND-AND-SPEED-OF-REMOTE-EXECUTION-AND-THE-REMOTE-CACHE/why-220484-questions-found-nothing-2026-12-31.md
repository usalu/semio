# Why 220,484 questions found nothing (31 December 2026)

Read only, hub records only, no machine asked. **M** = measured, **R** = read in code or files, **I** = inferred.
Times are local (CET). Main window **W = 30 Dec 04:00 to 31 Dec 04:00** (24 h; the rings cover all of it).

## 0. The question's figures are seven machines, not the fleet (M)

163,318 found / 220,484 not found is the sum over **g1-m01 to g1-m07 only**. Recomputed for the 24 h to 04:22: m01 to m07 give 163,383 / 223,621, 39,956 compiled, 17,745 restored (quoted: 39,748 and 17,743). The hub is not in it.
`repo fleet status` cut the rates reader off after 0.4 s and summed the origins read so far (its own output: "Sources: 8 of 16 failed", rates among them). The "before" figures of `coordination-2026-12-31.md` are therefore partial. Take `--section=rates --json` for comparisons.

**Whole fleet in W: 552,954 found, 943,829 not found** (36.9 %). Source: the metric rings in the hub's store (`why-misses-series.ts`).

## 1. Reason

| Reason | Fleet, W | Share | m01-m07, to 04:22 |
|---|---|---|---|
| never stored, or not remembered (`new`) | 801,616 | 84.9 % | 170,927 |
| dropped for room (`evicted`) | 140,613 | 14.9 % | 52,122 |
| stale (content gone) | 1,598 | 0.2 % | 570 |

Not misses, counted apart (M): 27,994 timeouts; 916,912 writes refused "full" (all before about 09:00 on 30 Dec); 25 unauthorized, 65 busy, 130 unreachable. A refused write is one way to "never stored".

Two different days in one window (M):

| | 30 Dec 04-13 | 30 Dec 13 to 31 Dec 04 |
|---|---|---|
| workers: misses / of these evicted | 344,757 / 130,042 | 268,427 / 9,368 |
| workers: units compiled / restored from the fleet | 49,893 / 1,989 (3.8 %) | 54,797 / 31,072 (36 %) |
| hub: misses | 105,307 | 225,338 |
| writes refused "full" | 916,912 | 0 |

**Age at drop** (M, `why-misses-drops.py`, action results dropped in W; minutes, p10 / p50 / p90). A miss record does not name the drop, so these are ages of drops, not of the missed keys.

| Period | Cause of drop | Drops | Age | Never read |
|---|---|---|---|---|
| to 09:00 | dangling | 18,969 | 3 / 4 / 14 | 15,694 |
| to 09:00 | budget | 213 | 11 / 17 / 71 | 156 |
| after 09:00 | budget | 43,979 | 21 / 210 / 736 | 23,617 |
| after 09:00 | dangling | 15,231 | 13 / 16 / 35 | 10,906 |

Of 65,841 distinct dropped keys, 2,347 (3.6 %) are there again now.

## 2. Kind of record

**The records do not hold the key or kind of a miss.** What can be said:

| Part | Misses in W | How known |
|---|---|---|
| hub: graph server asking for requests (graph record kind) | about 325,000 of its 330,645 | M rate and count, I attribution |
| workers: Rust units | at most about 242,000 | I: at most 2 lookups per compiled unit plus 1 per restored one |
| workers: everything else (graph records, closures, test results) | at least about 371,000 of 613,184 | I, remainder; not separable |

Sample of claimed misses (M, `why-misses-claims.py`, claim journal 04:18-04:39, 16 machines): 2,695 distinct keys; of those stored by now, 969 units and 714 graph records. Test results: **not known**.

## 3. Who asks

Per machine, W (misses / compiled): hub 330,645 / 1,097; m02 77,694 / 20,315; m08 77,304 / 19,455; m07 75,649 / 8,359; m22 58,759 / 9,227; m17 54,345 / 5,973; m06 44,928 / 7,450; m16 42,500 / 11,846; m21 34,461 / 3,390; m20 31,984 / 5,382; m11 26,730 / 2,993; m03 25,304 / 3,722; m15 20,811 / 1,701; m14 19,943 / **0**; m10 13,571 / 1,854; m18 9,201 / 3,023.

**The hub: 22 keys, asked again and again.**
- M: `who-asks.py`, 420 s from 04:30: 1,752 misses, 22 to 25 in almost every 5 s interval, no change with the owner pool or `show projects` present.
- R: the graph server reads the request key of **every** requester each round (`🙋️wanted/🛠️server/🟦️.ts:295` -> `🙋️wanted/🟦️.ts:83-86` -> `:42`; rounds 5 s apart, `:348`). Requesters are all other origins: 22. Only a machine with 24,000 MB or more serves (`serveTotalMegabytes`); of the live ones that is the hub.
- M+I: 330,645 / 22 = **about 15,000 questions per key in 24 h**. No request was there to find during the sample. A key exists only while a machine asks for help.

**The graph's owner pool and reader are not the big asker (M).** The read running since 20:17 made 3,103 looks in its adoption loops, 889 of them missed (`read.log`), under 0.1 % of the fleet's misses. Its repeat polling is bounded to 15 minutes. "Keys nobody produced or ever will": of the wave's 6,063 owners, pool records list 4,409 distinct as stored, so at least 73 % are produced; for the other 1,654 "ever" **cannot be told**. (Those lists have 7,765 lines, so many owners are listed more than once; whether that is double work was not checked.)

Workers' distinct keys and repeats: **not known** (their logs are closed, the server logs no key per request).

## 4. Stored later, and how soon

- Claimed misses (M, sample above): **1,683 of 2,695 (62 %) were stored after the claim**, median 9 s, p90 5 min, longest 19 min. The other 1,012 were not there at 04:40 (still running, failed, or never stored: not told apart). These are misses followed by the work to fill them, not waste.
- The hub's 22 keys: none appeared in the sample.
- Stage `waiting-questions-are-no-misses` (R; not on live; its 16 bases still match live): a read with `x-semio-waiting` counts as `waits`, neither hit nor miss, on client and server. It marks the request poll, the served-answer poll, the owner-pool pointer poll and the re-read after a claim. It does **not** mark the take looks (`📦️project-records/🟦️.ts:365`). The graph server also asks one bell listing per round and reads all requesters only every 12th round.
- Estimate (I): it removes at least about 325,000 of 943,829 misses (34 %). From the user's 220,484 (no hub) it removes only the other polls: **amount unknown, probably small**.
- It saves requests, not compile or inference time.

## Largest causes

**By count:** the hub's graph server asking 22 machines every 5 s whether they want help: about 325,000 of 943,829 (34 %). Code: `claimWantedV1`, lines above; counted at `🌐️remote-cache/🖥️server/🟦️.ts:176`.

**By lost compile time:** units whose key nobody had stored. 105,787 compiles in W at 2.5 s each (mean of 19,183 stored units, `why-a-unit-seldom-serves-another-machine`) is about 74 h of compile (I). Most are not the cache's fault (texts really differ); the key repairs measured there would save 8.5 % of work done twice, in that study's scope.
The largest **avoidable** single event was the full cache of the morning (I): had workers restored 36 % instead of 3.8 % between 04:00 and 13:00, about 16,800 compiles, about 12 h, would not have run. It assumes the same mix of work. It is over (no refusal since about 09:00, evicted 3 % of worker misses since 13:00), but the cause can return: the cache's own status says bound 8.4 GB against 747 GB needed for its 48 h target.

**Inference time:** the records do not say how much was lost to misses. The read: 140 owners inferred on the hub, 1,490 fetched, in 8.4 h.

## The slow graph read is still running (M, `read.log`, 04:41)

1,630 of 6,063 done after 30,289 s; 4,433 wanted from the fleet.

| Hour of the read | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 (part) |
|---|---|---|---|---|---|---|---|---|---|
| owners done | 235 | 140 | 226 | 283 | 252 | 171 | 60 | 195 | 27 by 04:29 |

About 190 an hour, so about 23 h more at that pace (I).

## Proposed repair (one): land `waiting-questions-are-no-misses-stage`

It exists, so nothing is to be written. Place in live: `🙋️wanted/🛠️server/🟦️.ts:295` (asks everybody each round), `🙋️wanted/🟦️.ts:42` (read counted as a lookup), `🌐️remote-cache/🖥️server/🟦️.ts:176` (the count). Handover order: directly after the room stage (sum `5e79d5ad…`).

Gain:
- Requests: today 12 rounds x 22 = 264 reads; staged 12 listings + 1 x 22 = 34, **87 % fewer** from this poll (without rung bells). At the measured 15,000 to 17,000 an hour that is about 13,000 to 15,000 requests an hour less on a loaded hub.
- Count: misses 943,829 -> about 619,000; found share 36.9 % -> about 47 %. This is a truer number, not more cache use.
- Compile and inference time saved: **none**.

Test red today (not run): `🙋️wanted/🧪️tests/🔔️bells/🟦️.ts` of the stage, case "the rounds of a server ask the one requester that rang and everyone on a scan round; neither the client nor the cache counts a miss or a hit for it". Red on live by reading: `wantedAskedV1` and the waiting header do not exist there. Run with the stage's tests before landing.

Not proposed here, but needed to compare before and after: the rates summary must not print a partial sum as the fleet's.

## What stays unknown

- Key and kind of the workers' misses, and their repeats. The server would have to count misses by kind (the asker sends the kind with the read).
- How much compile or inference time followed which miss reason.
- Why the cache filled on the morning of 30 December (not examined).
- Why the read is slow.
