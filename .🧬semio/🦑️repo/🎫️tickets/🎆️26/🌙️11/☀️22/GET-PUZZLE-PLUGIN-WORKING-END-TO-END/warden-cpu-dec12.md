# Warden CPU, 2026-12-12

## Measured cause
Not /proc reads of the process table. Bun CPU profile (own instance, `--observe --directory <scratch>`, 25 s): `lstat` 42 %, usage walker (`📏️usage/🟦️.ts`) 78 % total.
The disk watermark ticks every warden tick and asks the free space of the cache images. Each image is a *directory partition* (`.cache/b/{r,d,g,p,t}/m`, 0.4M/0.9M/0.1M/0.17M/5k entries). Its used bytes come from a recursive lstat walk (6 CPU-s for `d` alone, about 16 CPU-s for all). `nativeDirectoryUsedBytesSyncV1` refreshed in the background whenever the number was older than 5 s, with `cell.fresh()`, which also queues one trailing walk behind a running one. Walks take longer than 5 s, so the walks ran back to back, forever (about 1000 syscalls/s, 2 to 3 cores on the old code; the user saw about 1).

Second, smaller cost: the per-tick cap probe (`observeTreeMegabytesV1`) listed /proc and read `status` of all ~440 processes per capped subject (up to 8 per 5 s, about 660 reads each), plus smaps_rollup per member. Harness: 8 probes cost 4.5 ms CPU and 9.6 reads after the change.
Table charge (smaps_rollup of 18 processes >= 32 MB, about 90 ms CPU per tick) is unchanged: it decides memory pressure.

## Fix
1. `🛡️warden/🔁️loop/🟦️.ts`: Linux footprint of the default ports comes from the table of the same tick (parent links, charged rows, smaps read at most once per process per table); `read` option on `defaultHostWardenPortsV1` makes it testable.
2. `💾️storage/📁️directory/📏️usage/🟦️.ts` + schema `usage.refreshDutyBasisPoints: 50`: background refresh waits `max(recent 5 s, 200 x last walk time)`, at most half of `synchronousMaximumAgeMilliseconds` (already served as is up to 15 min). New `cell.refresh()` joins a running walk and never queues a trailing one. `statfs/🟦️.ts` uses both. No threshold or policy number changed; memory decisions untouched.
3. Warden `Sources` list now includes the usage walker, its schema and statfs, so a change of them hands the warden over through the normal digest check.

## Handover
Normal mechanism: the digest of `Sources` differs, the running warden ends itself and the next caller starts the new code with `--handover <oldpid>`. It happened by itself (460273 -> 806989 -> 856233 -> 900424). Nothing was killed or restarted by hand.

## CPU
Before (live warden 460273): 207 CPU-min in 76 min, about 2 cores in a 10 s sample (2089 ticks of 10 ms in 10 s), 1000 read syscalls/s.
After, live warden 900424 (measured on the live one): 6 to 10 % of one core in quiet 30 s windows, bursts of 25 to 40 % for 2 to 3 minutes when the walks of all five partitions fall together; cumulative 2:54 CPU in 12:17 including start-up = 24 %. See final sample in the report.
After, own instance (observe, scratch directory, profiler): steady state after 2 minutes about 1 % sampled JS CPU per 30 s; start-up (first 90 s) 1 to 3 CPU-s per 30 s.
Remaining: the walks themselves (intrinsic, about 16 CPU-s per cycle, at most once per 450 s per tree), schema re-validation (`jsonSchemaSubsetSnapshot`, a few %), the table charge.

## Tests
- `🛡️warden/🧪️tests/🟦️.ts`: new test "the cap probe of a tick reads no /proc table again..." (counts reads through the injected `read`; old code reads `/proc/*/status` of every process).
- `📐️statfs/🧪️tests/🟦️.ts`: new "a tree that takes seconds to walk is not walked back to back" (twenty minutes of simulated ticks, counts walks) and "a refresh that finds a walk running joins it" (counts walks).
- Warden file: 81 pass, 2 fail; the 2 failures (kind cap schema test, classification oracle: git foreign read / toolchain pinned expectation) are about the `kinds` table, not touched here, failed identically before my changes' effect on them (they failed in the first run too).
- statfs file: 6 pass 0 fail; usage tests 14 pass; meter 8 pass; directory tests: 17 to 18 pass, 1 to 2 fail varying (child-process exchange timeout 5 s and meter test) under load average 22.
