# 🧭️ g1-m16 "without the cache" and g1-m08's lost uploads (31 December 2026)

Reading only: the hub's sources and the published records. No question to a machine, nothing run on one.
Times are local (hub). Paths: `C/` = `…/📚️library/⚡️caching/`, `U/` = `C/🦀️cargo/🗃️unit-cache/`, `CAS/` = `…/📚️library/🏗️build/🗄️cas/`.
"Rings" = `origins/<machine>/metrics/t3.ring` (10 minutes) and `t4.ring` (1 hour).

## Verdict

- **A. No: m16's compiles were not kept away by a refused partition.** They went through the unit cache program. What was off, inferred, is the **fleet** part (lookup and upload). Why it was off is not known.
- **B. m08's counts are confirmed exactly.** Most "entry gone" came in one half hour, when a stalled queue started to drain. Which program removed the entries or their objects is **not known**. The code has removers that do not look at the upload queue.

## First: where your facts differ

1. "They did not ask the cache": the ring counter `compiled` is the sum of `miss + unanswered + silent` (`…/📈️metrics/🛰️collector/🟦️.ts:117`), and only the cache wrapper writes those (`U/📜️script.ts:455`). So the wrapper ran and counted these units as cacheable misses.
2. "m16 lists no `r`": the census lists `.cache/b/*` only. On macOS the compiler can live in a funded image below `~/.l/…/x/p-…`. Ready logs of 22 December show m16 **and** m07 compiling there. No `r` says nothing (m07 has none either).
3. "`d` is a plain folder": it is on m07 too (2.1 GB of 34 GB capacity).

## A. g1-m16

### The partitions (READ, `C/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json`)

| Name | What | Capacity | Floor or need |
|---|---|---|---|
| `r` | compiler (`rust`), holds the unit cache | 96 GiB, 40 % of host | 8 GiB minimum |
| `d` | dependencies | 32 GiB, 20 % | 27.2 GiB needed on macOS |
| `p` | products | 24 GiB, 20 % | none declared |
| `o` | diagnostics | 2 GiB | none declared |

Host floor: 10 % of the disk, at least 16 and at most 32 GiB.

### When the compiler's place cannot be made (READ)

- An image that is not born and does not fit is refused: `image-does-not-fit-host`, "… needs N MiB but the host volume has only M MiB free" (`…/📦️budget/📐️elastic/🟦️.ts:98-126`).
- On macOS, without the funded case-sensitive image the plain folder is refused as case-insensitive, with a printed hint (`…/🏗️compiler/🟦️.ts`, `refuseCase`).
- Both are errors that end the build. I found **no** fallback to "compile without the cache" or to another cache.
- The only way to build without the wrapper: it cannot be sealed. One stderr line, then on (`U/🚪️launch/🟦️.ts:56-68`). Then nothing would be counted, so it did not happen here.

### Records (MEASURED, rings)

- 30 December 08:20-09:40: about 1,300 compiled; 0 stored, 0 restored from the fleet, 0 or 1 skipped. 22:00-22:30: the same picture.
- Remote lookups that missed: about 36 per 10 minutes at 08:10-08:40, then 0, whatever was compiled. Read as background traffic (INFERRED).
- The same machine stored 486 units at 09:50 and 848 in the hour 13, and restored 614 from the fleet then. Its cache and its place work.
- m07 in the same hours: about 3 remote misses per compiled unit.
- `ready.json`: stage `native` held, the `dependencies` image needs 27,890 MiB with 19,040 MiB free. The fault is dated 22 December and concerns `d`, not the unit cache.

### What fits (INFERRED)

The fleet part is off without a word when `SEMIO_REMOTE_CACHE_ENDPOINT` is missing or `SEMIO_UNIT_CACHE_REMOTE=off` (`U/🛰️fleet/📡️client/🟦️.ts:36-39`). That gives exactly: compiled counted, nothing stored, nothing fetched, nothing skipped. A missing compiler identity would have counted a skip, so it is not that.
Careful: `stored` counts finished uploads, not queued ones. m16 at 04:00-05:00 had 1,144 compiled, 0 stored but thousands of remote misses: there the fleet part was **on**. "0 stored" alone proves nothing.

### The line that decides

On m16, `<cache root>/y/lookups.jsonl` (root by the 22 December log: `~/.l/3f08/x/p-16c1dec9/m/u`): one row of 30 December about 09:00 with `outcome: "miss"`.
No `remote` key in it = the fleet part was off. With `remote` = it was asked, and this verdict is wrong.
The log holds at most 2 × 8 MiB and may have rotated.

## B. g1-m08

### Records (MEASURED, rings)

- 30 Dec 01:00 to 31 Dec 01:00: 23,304 compiled, 8,103 stored, 2,909 entry gone, 1,191 expired (also 7,704 skipped in all).

| When (30 Dec) | compiled | stored | gone | expired | free disk |
|---|---|---|---|---|---|
| 01:00-12:00 | about 13,800 | about 1,600 | about 270 | 0 | 29 falling to 14 GB |
| 12:10-12:40 | 1,144 | 0 | 0 | 0 | 15 rising to 35 GB |
| 12:50-13:20 | 908 | 2,303 | **2,539** | 0 | about 32 GB |
| 19:30-19:50 | 678 | 52 | 0 | 90 | 22 GB |
| 23:50 | 648 | 3 | 0 | **1,101** | 47 GB |
| 31 Dec 01:20-02:20 | 0 | 0 | 0 | 321 | 42 GB |

- Now (`partitions.json` 02:26): `r` is a bare folder, no receipt, 16.4 GB; `r.orphaned` 0.6 GB (from 27 December); 42 GB free.

### What removes or moves entries (READ)

| Remover | Limit or trigger | Spares a waiting upload? |
|---|---|---|
| retirement of stale or old entries (`U/🧹️gc/🪢️supersession`) | stale; unused 7 days; more than 6,000 | removes the job too, counted `upload-entry-retired`, **not** "gone" |
| capacity eviction of the machine's object store (`CAS/🧹️collector/🟦️.ts:164-186`, `CAS/🫂️holders/🧮️plan.ts`) | store over its cap; removes **entry files**, then objects | **no**: it keeps entries of compile lanes (`i/`), not the queue. Only objects pinned by the uploader hold an entry |
| collection of unreferenced objects (`CAS/🧹️collector`) | older than 3 minutes, not pinned, not named by an entry | only through the pin |
| the uploader's pin (`U/🛰️fleet/📌️pin-plan`) | oldest first, at most 16,384 units and **8 GiB**; lease 1 hour | beyond that, or when the uploader is dead (`CAS/📌️pins`: dropped at once), nothing |
| prune of broken entries (`U/💾️store/🟦️.ts:373-391`) | entry lost an object | no (the object is already gone) |
| variants per key (`U/💾️store/🟦️.ts:343`) | newer variants of one local key | no |
| spill folder prune | size bound | yes, keeps queued keys |
| retiring a bare compiler folder (`…/🌱️birth/♻️retire/🟦️.ts:55-92`, run by `repo tools setup all`) | folder with no anchor, not in use | moves the **whole** cache and queue: no "gone" counted |

### Waiting and expiry (READ)

- A job is dropped as expired after **24 hours** (`uploader.maximumJobAgeMilliseconds`; `U/🛰️fleet/📤️uploader/🟦️.ts:288` and `retryJobV1`). Refused by the server: 4 hours, 2,048 jobs.
- The queue drains oldest first, 8 uploads at once, 120 s per job. It stops while the gate is closed, waits when the server is down, and runs only while an uploader process lives.

### Which fits (INFERRED)

- **Gone:** the units waited in a long backlog (stored far below compiled for 11 hours), stood for 40 minutes, and were then found missing in bulk. So they were removed **while waiting**. The two removers that fit are the capacity eviction and the collection of unpinned objects. The space freed at 12:20 and 12:40 falls into the stall; that is a coincidence in time, not proof that it removed these units.
- **Expired:** simply older than 24 hours when picked. The 1,101 at 23:50 came when the queue was touched again.
- **Why the queue was slow or stood: not known.**

## What each machine needs, smallest first

**m16**
1. Read the lookup line above (worker-readiness, its own log). Could go wrong: rotated.
2. Program: a compile with the wrapper but without the fleet part says so once and is counted. Risk: noise where local mode is wanted.
3. If confirmed: find why that command's environment lacked the fleet variables and repair it there. Risk: a source copy as workspace also loses the fleet facts.
4. Room, separate matter: `d` needs 27.2 GiB, 12.7 GiB are free. It does not explain these units.

**m08**
1. Read `<cache root>/y/evictions.jsonl` and `y/losses.jsonl` around 30 Dec 12:00-13:00 (reason `capacity` or `lost`, role, pid, free bytes) and `x/uploader.jsonl`. Risk: the event log is cut at 4 MiB.
2. Before the next `repo tools setup all`: find out which cache root m08 builds use. If it is the bare `.cache/b/r`, the setup may move and delete it, with everything still queued.
3. Program: the capacity eviction spares queued keys as it spares lane pins. Risk: a long backlog then holds the disk; it needs its own bound.
4. Program: find why the queue stands, show its depth and age. Raising the 8 GiB pin or the 24 hours costs disk on a machine that fell to 13.5 GB.

## Not known

- Which command environment m16 had; whether m16 and m08 use the funded image or `.cache/b/r` today.
- Who freed m08's 20 GB at 12:20-12:40; m08's object store cap and size; why its uploader stood.
- Whether "gone" meant the entry file or an object (one counter for both).
- I read the two refusals of A, but did not trace every caller that opens `r`.

## Checked by remote-cache-exec (31 December, 02:38), by reading

- **The warning about `repo tools setup all` on m08 is narrower.** `retireOrphanedOriginalCompilerV1` does nothing unless the funded case-sensitive image exists (`ports.lane`), and `quarantineOrphanedCompilerStoreV1` leaves a store alone that a process uses. So at most a replaced, idle store goes, and only recomputable cache with its queued uploads; no source and no unsent work. No reason to hold a setup back.
- **Confirmed:** the capacity eviction (`🧹️collector/🟦️.ts`, `evictHolders`; `🫂️holders/🧮️plan.ts`) takes the least recently used entries first and knows pins of live sessions, but no upload queue. The uploader sends the oldest first. So in a backlog the eviction takes just those that are next to be sent. Whether that happened on m08 is still not proven.
- **Confirmed:** `countUnitV1(…, "miss")` is written by the wrapper itself (`📜️script.ts:455`), so m16's units ran through it.

**Open for `a-build-without-the-cache-says-why-stage` (31 December, 02:38):** as written it speaks when the wrapper is missing. On g1-m16 the wrapper ran and, inferred, only the fleet part was off. Before its tests: also say once, and count, that a compile runs without the fleet part (`🛰️fleet/📡️client/🟦️.ts:36-39`).
