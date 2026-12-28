# ⚖️ The reclaim and the content store work against each other (27 December)

Found by lean-builds (`why-the-hub-disk-stays-full-2026-12-27.md` in the shared notes); the rule is confirmed in `casEffectiveCapBytesV1`.

- The store's limit is its size plus the free space minus the reserve (27.8 GiB), so it grows into whatever is freed.
- The reclaim wanted 40 GiB above the same reserve. That can never be reached this way, so it was due at every hour.
- No reason for the 40 GiB is recorded: it came with the commit of 15 December.

## Stages

1. `reclaim-stamp-stage`: the time of the last reclaim survives a restart of the cache role.
2. `reclaim-target-stage` (after 1): starts below the reserve, asks for the gap to 5 GiB above it. The reserve is unchanged.

Both are green in scratch copies and red without the change. Typecheck and real run of both together are queued.

## Store size

Census of 11:02: 16.4 GB, about 15.7 GB of it pinned, held or leased. With 45 GB kept free the store would have about 6 GB. No minimum for good hit rates has been measured.

## Is the store too small? (11:40)

Common proposal with lean-builds: one figure, the store's reserve. The reclaim starts below it and asks for the gap to 5 GiB above it.

Misses of action results by reason, whole fleet (`repo fleet status --section=rates`):

| Window | Hits | Misses | Evicted | Files gone | Hit rate | Without both |
|---|---|---|---|---|---|---|
| 5 minutes | 4,156 | 3,046 | 183 | 0 | 57.7 % | 60.2 % |
| 1 hour | 44,334 | 53,015 | 1,211 | 175 | 45.5 % | 47.0 % |
| 24 hours | 566,928 | 886,255 | 18,723 | 37,885 | 39.0 % | 42.9 % |

Lower bounds: a forgotten key counts as new, and the memory of dropped keys went with the index each time.

The server writes 18.9 GB per hour against a bound of 15.6 GB. Entries dropped for space between 10:48 and 11:37 had a median age of 16 minutes; 473 of 5,138 dropped keys were stored again in that time.

Reading: most misses are new keys. Key churn looks like the larger lever, not the size of the store.
