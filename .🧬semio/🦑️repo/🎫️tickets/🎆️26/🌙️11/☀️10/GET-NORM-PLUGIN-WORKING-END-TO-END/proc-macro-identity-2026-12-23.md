# Why EN 1996 large rebuilt what had been built before (23 Dec, read only)

## Proven
- `serde_derive`, unit key 765b7305, exists with two different libraries: 08504595 (built here 22 Dec 23:43, lane p24983) and ee2870a3 (from the remote cache, 22 Dec 17:27 and again 23 Dec 03:39).
  Evidence: entry serde 9e324c5e (02:44) lists unit 765b7305 and extern bytes 08504595; the present entry of 765b7305 lists ee2870a3.
- The dependents' keys differ with it: lookups component `extern:serde_derive` is c1e788f8 at 02:44 and d4795a3d at 03:39.
- 642 of 681 misses of lane p871e8 (04:03) depend, directly or through their units, on serde_derive 765b7305.
- Same pattern of differing bytes: `semio_framework_async_macros` 5fc98601 (built 22 18:37, again 23 00:21 on the fleet, restored 03:40 from the remote cache).
- Over 16132 consumer/producer pairs of 2203 surviving entries these two are the only producers whose bytes a consumer did not see. Both are proc-macro libraries. No rlib or rmeta. Evicted entries cannot be judged.

## How the key sees a proc macro
Not by bytes: `unit:<sha(portable key, path-sensitive roots)>:<SVH>` (`🪪️extern/🟦️.ts`). The present identity equals the value with no sensitive roots.
So the 02:44 value differs in the SVH (most likely) or in sensitive roots that none of the roots I tried reproduces.

## Not proven
Which input makes the SVH differ. The 08504595 library is gone, so it cannot be inspected.

## Do not do
Keying dependents by the unit key alone, without the SVH: rustc records the SVH of a proc macro in the metadata of crates that re-export its macros (`serde`), so a mixed set fails to load (E0460) instead of missing.

## Proposal
1. Find the input (build pause, small): build `serde_derive` twice with the recorded arguments in two roots (two cargo homes, two working directories), compare SVH (`rustc -Zls=root`) and sha256. Turn this into the language-neutral test "every proc-macro unit gives one SVH and one byte sequence in two roots", with a Python reader of the library header as the oracle. Then remove that input (remap or environment). Unit keys of existing entries stay.
2. Until then, independent of the cause: the collector evicts proc-macro entries last (61 units, a few hundred MB), so a library that dependents were built against is not rebuilt. `cas/🫂️holders/🧮️plan.ts`, one more tier, with vectors and the SQL oracle.
3. A rebuild of a key that the remote cache holds takes the remote bytes: publish must not replace a remote result with different bytes (first writer wins), and it records a "not reproducible" row (crate, key, both sha256 and SVH), so the next case names itself.

Written since (both **not tested**, type check only, not applied): `unit-store-evict-host-libraries-last.patch`, `fleet-first-published-wins.patch`, and for item 1 `proc-macro-double-build.ts`; see `build-pause-order-2026-12-22.md`.

## Local entries against the remote cache (23 December, about 05:00, read only)

61 local unit entries hold a host library. Same bytes under the same key remotely: 4. Other bytes: 0. No result found: 57.

How it was asked: the remote key of an entry is not stored in the entry. Every key this machine ever settled with the cache (22,979 marks in `fl/offered`) was requested, and the manifest of every result with a library named its local key.

| Group of the 57 | Count | How sure |
|---|---|---|
| remote key known from `y/lookups*.jsonl`, the cache has no result under it | 13 | certain |
| no remote key known, no result among all settled keys | 42 | the entry was never settled, or its remote result is gone; a result published only by another machine would not be seen |
| no result under this key, but another unit holds the same bytes | 2 | certain for the bytes |

The remote cache does not keep results for long: of the 200 newest `remote-publish` rows of this machine 192 still answer, of the 200 oldest 2.

`765b7305` (serde_derive) now holds `ee2870a3` locally and remotely: the remote copy replaced the local `08504595`.

| crate | unit key | local sha256 | remote cache |
|---|---|---|---|
| dsl_derive | 109fa566 | b915a480 | no result found |
| dsl_derive | ec48146f | f252dcfc | no result found |
| futures_macro | 6d3c30b8 | 2ca72f37 | no result found |
| futures_macro | d046a183 | 2ca72f37 | no result found |
| futures_macro | eb061f2c | 2ca72f37 | no result found |
| futures_macro | f00d604c | d8614e65 | no result found |
| semio_framework_async_macros | 22835b01 | d92b0696 | no result found |
| semio_framework_async_macros | 30058736 | 8ffc9b98 | no result found |
| semio_framework_async_macros | 52f504fc | d92b0696 | no result found |
| semio_framework_async_macros | 5fc98601 | 2182414d | same bytes |
| semio_framework_async_macros | 9329d556 | 8ffc9b98 | no result found |
| semio_framework_async_macros | ee72920d | d92b0696 | no result found |
| semio_framework_dispatch_macros | 04955a04 | 63b75982 | no result found |
| semio_framework_dispatch_macros | 06be6849 | 63b75982 | no result found |
| semio_framework_dispatch_macros | 11d13a1f | 44372a45 | no result found |
| semio_framework_dispatch_macros | 2e1348ab | 44372a45 | no result found |
| semio_framework_dispatch_macros | 6ef1acca | 733d17b1 | no result found |
| semio_framework_dispatch_macros | 7aca9241 | 71286cde | no result found |
| semio_framework_dispatch_macros | 84d7b3ed | 63b75982 | no result found |
| semio_framework_dispatch_macros | bc2142b9 | 733d17b1 | no result found |
| semio_framework_dsl_record_derive | 486723a5 | 7c5646a9 | no result found |
| semio_framework_dsl_record_derive | 59fd992e | 7c5646a9 | no result found |
| semio_framework_dsl_record_derive | 70754169 | 52aaa91a | no result found |
| semio_framework_dsl_record_derive | 80a843a5 | 7c5646a9 | same bytes |
| semio_framework_dsl_record_derive | a448e7d0 | 6307ddad | no result found |
| semio_framework_dsl_record_derive | cbb0e3a5 | 6307ddad | no result found |
| semio_framework_dsl_record_derive | eda1c521 | 6307ddad | no result found |
| semio_framework_machine_derive | 1daab107 | c77ceeb6 | no result found |
| semio_framework_machine_derive | 5c3ea13c | 5c2fbec8 | no result found |
| semio_framework_machine_derive | 9b8a5ae6 | 5c2fbec8 | no result found |
| semio_framework_machine_derive | a168bbf4 | fa1786c2 | no result found |
| semio_framework_machine_derive | e8fcd6e1 | c77ceeb6 | no result found |
| semio_framework_machine_derive | ec4000e8 | 5c2fbec8 | no result found |
| semio_framework_schema_derive | a139bbc0 | 729b6e2d | no result found |
| semio_framework_schema_derive | d530f477 | 729b6e2d | no result found |
| semio_framework_value_derive | 2db4bdb2 | 4ef257da | no result found |
| semio_framework_value_derive | 37135912 | 7a241cbb | no result found |
| semio_framework_value_derive | 5c14a910 | 7a241cbb | no result found |
| semio_framework_value_derive | 62b10b50 | 7a241cbb | no result found |
| semio_framework_value_derive | 7588cfd7 | ab69dee0 | no result found |
| semio_framework_value_derive | 7a0266b0 | 4ef257da | no result found |
| semio_framework_value_derive | 92ec96b4 | 4cb9211d | no result found |
| semio_framework_value_derive | c3fdb4b2 | 4ef257da | no result found |
| semio_framework_value_derive | c7bdbd36 | 4ef257da | no result found |
| semio_framework_value_derive | d3f45ddc | 4ef257da | no result found |
| semio_framework_value_derive | f8c80d5c | 4ef257da | no result found |
| semio_framework_value_derive | fde5109e | 4ef257da | no result found |
| serde_derive | 2b0d0bc3 | e8009de6 | no result found |
| serde_derive | 508060ae | e8009de6 | no result found |
| serde_derive | 6def7a0e | 5e26debf | no result found |
| serde_derive | 765b7305 | ee2870a3 | same bytes |
| serde_derive | 7eae1c08 | 060d4448 | same bytes |
| serde_derive | 91601725 | 5e26debf | no result found |
| serde_derive | c60a1f00 | 5e26debf | no result found |
| serde_derive | f97926af | e8009de6 | no result found |
| tokio_macros | 21fe8520 | edfda335 | no result found |
| tokio_macros | 359f8e97 | edfda335 | no result found |
| tokio_macros | 924d17e8 | 89ecefe4 | no result found |
| tokio_macros | dd1c2891 | edfda335 | no result found |
| wit_bindgen_rust_macro | 30e2f648 | b401f44a | no result found |
| wit_bindgen_rust_macro | 6f4efce0 | 3e118fe4 | no result found |

## Why the remote cache keeps so little (read only: `repo remote-cache status`, 23 December 04:21)

The limit is the **bound on blob bytes**, `boundBytes` = 44,991,464,597 (41.9 GiB). Not age (`maximumAgeDays` 30, drops by age 0), not staleness (drops 0), not the index (296 MB of a 30.5 GB bound).

| Figure of the server | Value |
|---|---|
| Referenced blob bytes / bound | 39.4 GB / 45.0 GB |
| Written per hour (`retained.bytesPerHour`) | 32.6 GB (814 GB, 461,663 writes in 24 h) |
| Needed for the 48 h target (`needBytes`) | 1,563 GB |
| Funded hours / median age | 1 h / 20 min, against a minimum of 24 h (`fundedBelowMinimum`) |
| Results dropped: over budget / blob gone (dangling) | 216,475 / 69,388 |
| Server disk: free / reserve | 61.6 GB / 29.8 GB |

How the bound is made (`remoteCacheBlobBoundV1`, `🏗️build/🔣️policy.json`): `blobSharePercent` 50 of the host store cap in force, raised to `needBytes`, so here the whole cap; then never more than the cap minus what other holders keep (unit cache entries of the server's own worker, pins, leases, links) minus `headroomPercent` 25 (or the young bytes, if larger), and at least 5 %. The cap in force follows the free space of the server's disk. So the retention follows the server's disk: the write rate alone fills the bound in under 1.5 h. That the disk, not the 256 GiB `capBytes`, sets the cap in force is read from the code and the free figures; the status does not report the cap itself.

Consequence: a result survives when it is read again within about an hour. All 61 local host libraries are 143 MB, 0.3 % of the bound: a pin class for host library results (the pin order is `fresh, graph, live, superseded, adopted`) would keep them at almost no cost. Server change, not made.

## Local backup (23 December)

`🗑️generated/proc-macro-backup`: 61 entries, 57 objects, 138 MiB, normal copies (no file with a second link). The units their keys were made from would make 424 entries, 1.06 GiB: left out, because those rebuild to the same bytes (only the two proc macro libraries ever differed), so the keys come out the same.

- Put back: `bun proc-macro-backup.ts restore` (dry run: 61 present) then `--apply`; `--replace` also outdates an entry that now holds other bytes. Through `repo capacity run --memory=768 --cpu=1 -- …`.
- Proven into an empty scratch store (`--root=`, `SEMIO_CAS_ROOT=`): 61 missing, 61 restored, then 61 present.
- Take a new copy: `bun proc-macro-backup.ts backup` (remove the folder first).
- Do not delete the folder when cleaning `🗑️generated`.
