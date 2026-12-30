# Does a worker have to renew its tools at once?

28 December 2026, 23:29. For a decision in the morning; no code written. "Measured" comes from journals and records (`renewal-options.py 18:00 23:30 more`), the rest is marked.

> **Correction, 23:42. Read this first: recommendation C below does not hold.** Two things were wrong.
> 1. A worker with *newer, finished* tools is not refused: it takes the hub's job and runs it with its own version. It refuses only while it rebuilds and no longer holds the hub's version (it keeps its last three).
> 2. The table below counts waves, not refusals. Replayed with both (`hub-clock-replay.py <build minutes> more`), one worker, 18:00 to 23:30, build time 4.5 / 8.5 minutes:
>
> | | Renewals | Minutes with refusals, of 330 |
> |---|---|---|
> | today | 26 / 24 | 30 / 71 |
> | hub by the clock, workers as today | 26 / 24 | 23 / 28 |
> | hub by the clock, workers renew when asked | 8 / 8 | 96 / 128 |
> | every machine by the clock | 10 / 10 | 32 / 72; with files arriving 2 minutes later 78 / 114 |
>
> The hub part alone saves no renewals and some refusals. "When asked" saves renewals and costs far more refusals, because a worker's files have usually moved on when the hub asks. Few of both needs a worker that builds exactly the hub's version from source texts it takes by their checksums; not examined yet.
> The model lets edits arrive everywhere at once and counts only hub jobs.

**Short answer: no.** A worker does not need the newest tools, it needs the version the asking machine runs. Recommended: the hub publishes by the clock (C1), and a worker renews only when somebody asks for a version it does not hold (C2).

## Today

- 158 changes of tool files between 18:00 and 23:30, in 27 waves more than 90 s apart. 13 waves came from the hub alone (landings), 10 from people alone, 4 from both.
- The hub itself published new tools only 11 times in that time.
- Sampling saw 66 renewals on 17 workers from 21:26 to 23:25.
- What the refusal compares (read in the code): a request names a fingerprint of the tool files its sender runs, without paths and times. A worker takes the job when it holds a finished version with exactly this fingerprint. It keeps its 2 previous versions. So a worker with *newer* tools than the hub helps the hub no more than one with older tools, once it has dropped the hub's version.

## The options, replayed on 18:00 to 23:30

| Option | Waves that cost a renewal | Compared with 27 |
|---|---|---|
| A. every machine by the clock, 30 min | 10 | -63 % |
| A. every machine by the clock, 60 min | 6 | -78 % |
| B1. manifests (`package.json`) do not count | 20 | -26 % |
| B2. files outside the build product and its base modules do not count | 22 | -19 % |
| C2. workers follow the version that is asked for | at most 11 (the hub's publications) | -59 % |
| C1 + C2. and the hub publishes every 30 min | at most 10 | -63 % |

A and C1 are counted without exceptions for repairs and landings marked "now"; each of those adds one. C counts the hub as the only sender; how many requests come from people's machines was not measured.

## A. By the clock on every machine

- **Touches:** the rule when a worker is due (`🛫️flight`, one pure function), its policy (`🍽️serves/🧬️schema`), their vectors and Python model. The hub and people's commands publish by another rule (`🏛️sealed`), which needs the same clock.
- **Does the refusal go away by itself?** Only when all machines catch the same files at the tick. An edit that is still travelling then gives two versions for 30 minutes. Estimate: with 27 waves in 330 minutes, about one tick in seven has a change within two minutes around it.
- **Can go wrong:** exactly that; and a repair waits up to 30 minutes unless it is an exception. Exception needed: publish at once when the last publication failed.

## B. Changes that do not matter

- I first believed one import chain brings the backbone into the tools. Wrong: cutting it removes 7 of 5,533 files and saves nothing. 359 files of the build product import something outside it, over 538 places, most of them small base helpers; 110 lead into the OS product.
- Even with all of them cut, 4,255 files remain, and most waves come from the build product itself. So B is worth doing for clean borders, not for this problem.
- "Byte for byte the same in what is used" would need a check which parts of a file are used. If that check is wrong, a worker tests with other tools than it says. Not recommended.
- Not examined: which fields of the manifests the tools read. If only some, B1 is cheap.

## C. Renew when asked (recommended)

- **C2, worker:** it renews when a request names a version it does not hold *and* its own files are exactly that version. Otherwise it keeps what it has. Nobody asks, nothing is built.
- **C1, hub:** publishes every 30 minutes, at once for a landing marked "now" and after a failed publication.
- **Touches:** `👷️worker` (it already receives the fingerprint), `🛫️flight`, `🧷️tool-sources` (the same fingerprint over the live files), their tests; for C1 the hub's rule in `🏛️sealed`. All of it is part of the tools: one landing in a window, and it restarts the workers' execution service once (inferred, to be checked with `restarts-services.py`).
- **Can go wrong:**
  - After each publication of the hub, all workers are asked at the same moment and refuse for some minutes, as today. Fewer publications make that rarer, not shorter.
  - A worker whose files have already moved on cannot build the hub's version. It stays out until the next publication. How often that happens has to be measured.
  - A broken tool file is noticed later, because fewer machines try to build it. The hub's alarm on failed tool checks stays necessary.
  - People's machines that send jobs name their own version; with C2 workers would switch back and forth. Limit: only versions asked for by the hub, or twice within some minutes.

## What none of this changes

Restarts of services (cache, scheduler) follow the files of the services, not the tools' publication. Those stay a matter of the windows. People keep editing freely in every option.

## Suggested order

1. C1 alone: smallest change, hub only. Expected: refusals for "outdated" fall, because the hub's version moves less often. Measure one day.
2. C2 with its limit, first on one worker.
3. B1 if the manifests turn out to be cheap.
