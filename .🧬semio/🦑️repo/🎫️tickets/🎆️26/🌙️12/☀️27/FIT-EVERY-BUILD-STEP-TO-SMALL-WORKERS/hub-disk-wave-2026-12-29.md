# 🌊️ Why the hub's free space goes up and down (29 December, 05:35)
**It is the store of the remote cache, `~/.cache/semio/cas/v1`, and its own clean-up. It is not a leak.**

| Time | Cache holds (GiB) | Hub free (GiB) |
|---|---|---|
| 01:20 | 55.2 | 40.2 |
| 01:33 | 39.4 | 48.6 |
| 02:26 | 51.7 | 33.8 |
| 03:16 | 54.8 | 44.2 |
| 03:52 | 35.6 | 47.6 |
| 04:18 | 38.2 | 40.8 |
| 04:42 | 45.4 | 33.3 |
| 05:08 | 45.1 | 33.6 |
| 05:13 | 31.9 | 44.2 |

Sources: `guard-collections.jsonl` in the store and `.cache/f/sidecars/build-cache.log` (last row).
- **Growing:** 4.6 GiB of new objects within 40 minutes, with only part of the store searched. The service (`remote-execution/sidecar cache`) wrote 579 MB in 41 s, more than half of all that readable processes wrote (`file-events/who-writes.py`).
- **Shrinking:** the clean-up starts at about 90 % of the limit in force (which moves with the free space, 48 to 60 GiB) and frees 10 GiB and more within minutes.
- **Why it stayed low for so long this time:** at 04:42 and 04:44 the clean-up reported `idle` and freed nothing, at 04:57 it was cancelled. Why, I have not looked into.
- **Ruled out:** swap (4 GB throughout), the paint build, `bootstrap/code` (slow and permanent, about 6 GB a day), the build folders, `node_modules` in the pool slots (links only), the idle clean-up of the images (0 bytes).
- Not every row matches to the GiB: other things write as well.

## Answers of the cache's owner (remote-cache-exec, 05:45; reported to me)
- **`idle` at 04:42 and 04:44:** the trigger counts the bytes about to arrive, the clean-up does not. 48.78 GB held, mark 49.04, with 0.29 arriving 49.07: called, looked, left again. The same at 04:44.
- **Cancelled at 04:57:43:** the new cache service had taken over one second before; the handover cancelled the round, and nothing takes it up again. What emptied the store by 05:13 is not traced.
- **What comes in:** mostly compiled Rust libraries, 12.7 GB of new objects within 30 minutes at 05:23. So native builds do feed the wave, through the cache and not through their build folders. My 4.6 GiB in 40 minutes was only the part of the store I had searched.
- **On their list:** the clean-up counts what arrives; the successor takes up a cancelled round; storing less.
