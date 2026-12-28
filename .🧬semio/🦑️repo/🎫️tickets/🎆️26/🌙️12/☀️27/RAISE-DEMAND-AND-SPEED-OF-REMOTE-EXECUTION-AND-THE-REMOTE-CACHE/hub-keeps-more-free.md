# 🛟️ The hub keeps 40 GB free (plan, 27 December, nothing built)

## Why not just a larger reserve

The reserve of the role `cache-host` (3 % = 29.84 GB) is one number for several things: the store's limit, the start of the reclaim, and the refusal of writes. At 40 GB the reclaim would start at once with today's 38 GB free, and hourly from then on.

## The change

A second, softer value for the role in `🗄️cas/🧬️schema/🔣️.json`: `keepFreeBytes`, 40 GB for `cache-host`, none for the others. Only `casEffectiveCapBytesV1` uses it: the store may grow to `store + free - max(reserve, keepFree)`. `casReserveBytesV1` stays as it is, so the reclaim (starts below 29.84 GB), the refusal of writes and the emergency are unchanged. No other machine has this role.

## What is thrown out in the first hour

The collector starts when the store is above 90 % of its limit, and then it goes down to 75 %, not just to the limit. With a store of 33.1 GB:

| Free at the start | New limit | Thrown out | Free afterwards |
|---|---|---|---|
| 38.2 GB (now) | 31.1 GB | about 9.7 GB | about 48 GB |
| 42 GB | 34.9 GB | about 6.9 GB | about 49 GB |
| 45 GB | 37.8 GB | nothing | 45 GB |

So not 2 GB. Order: first what nobody refers to (0.8 GB at 20:23), then the least recently used. Pins of running builds and leases stay. 27.8 GB are held by the live index of the cache server; there its own rule decides, also least recently used first.

**Price:** the server writes up to 19 GB an hour. A smaller store means that results are thrown out sooner; how much the hit rate falls I cannot say. I would measure it: the hour before against the hour after.

## Steps

1. Stage with schema, function, vectors and Python model: limit with and without the value; reclaim and write refusal unchanged; other roles unchanged.
2. Landing at a moment with more than 45 GB free: then nothing is thrown out at the start. It changes tools, so the workers rebuild; bundle it.
3. The cache server takes it by itself after 5 to 10 minutes (own files).
4. Measure for an hour. Way back: the same way.

## Stop the collection at 75 %, 85 % or 90 %? (data of 27 December, 21:00)

Source: `guard-collections.jsonl` and `.1` (5,056 records, 20 to 27 December), `census.json`, the server's counters. Read only.

**What happens now (last 24 hours, limit about 27 GiB at the median):**

- 88 clearings of 1 GiB or more, 262 GiB thrown out, median 2.8 GiB: one every 16 minutes.
- A clearing starts at 90 % and ends at 82 % at the median, not at 75 %: the rest is pinned.
- Of 285 clearings of 2 GiB or more, 225 were back at 98 % of the old size within the hour, after 6.5 minutes at the median; 6.2 GiB came in within that hour.
- Time of one clearing: median 214 s, one in ten over 17 minutes (59 cases, from the first "locked" record to "collected"; it is an estimate). 39 "locked" records that day, 9 "failed".
- How much of what was thrown out came back cannot be told: the records name no content. The server classifies its own misses: 1,472 of 60,356 were "evicted" (2.4 %). Since when it counts that is not recorded.

**Who removes the 27.8 GiB of the live index:** only the server's own rule. The index is one pin (`remote-cache-live-…`, 29.8 GB, no entries). The guard evicts entries of holders, not pins: it evicted entries only on 24 December (unit caches). The server evicts least recently used down to its bound (`remoteCacheBoundV1`: 50 % of the limit or what the live graph needs, at most limit minus what others hold minus 25 %), then the guard may delete the blobs.

**85 % or 90 %:**

| Stop at | Freed per clearing (27 GiB limit) | Clearings a day at 262 GiB | Kept on average, more than today |
|---|---|---|---|
| today (reaches 82 %) | 2.8 GiB | 88 | - |
| 85 % | 1.4 GiB | about 190 | about 0.4 GiB |
| 90 % | next write starts again | back to back (214 s each, about 400) | about 1.1 GiB |

A clearing has to look at the whole store (138,000 objects) whatever it frees, so a smaller step costs about that much more often, with the same lock.

**Recommendation: leave 75 %.** 85 % would double the clearings for some hundred MiB, at most 1.5 % of the store. The data say nothing about the hit rate that would buy; they do not support a change.

**For the plan above:**
- With the 40 GB the server, not the guard, will give most: the guard cannot go below the pin (29.8 GB is more than 75 % of a limit of 31 GB), so it keeps finding little until the server has let go.
- The limit also refused writes. As built (`hub-keeps-more-free-stage`) writes are refused at the old cap, so the new room moves collections only.
