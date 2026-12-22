# Unit-cache-off space audit

The active Process lane `p1a3e63` had a recorded `lane.size` of 12,313,559,214 logical bytes, a stale timestamped memo rather than exclusive disk use. The owner explicitly defines this as logical tree bytes (`🗃️unit-cache/🧵️lane/🟦️.ts:248–255`). A bounded per-directory scan after the run’s failure (`20261221T055510485Z-30432-86jrjd`) found:

| Directory | Logical bytes over paths | Unique-inode allocated bytes | Repeated hardlink paths |
| --- | ---: | ---: | ---: |
| `wasm32-wasip2` | 11,638,846,547 | 5,960,409,088 | 3,915 |
| `prototype` | 992,011,950 | 523,079,680 | 1,072 |

The earlier snapshot (`20261221T055335918Z-27171-h6575l`) measured the target directory at 1,433,600 allocated bytes and temporaries at 133,349,376 bytes; both are point-in-time. `wHHyN73/l` graph, compiler log and JSONL total about 76.4 MB logical; four out of 256 lane stamp buckets held 1,609,728 allocated bytes across 393 small files (`20261221T055435818Z-29382-1bem4c`, `20261221T055445952Z-29686-glbgfk`). These are bounded observations, not a full accounting; APFS clones can share extents despite distinct inodes and per-category scans do not deduplicate across categories. The large logical/allocated gap is substantially explained by repeated hardlinks, not proven multi-gigabyte duplicate cache blobs.

The unit-store writes objects to the CAS owner (`💾️store/🟦️.ts:177–185`) and restores files using `COPYFILE_FICLONE` when supported, otherwise a copy, never a shared inode (`:250–262`). Default host CAS was on device 16777230 and the compiler lane on 16777251 (`20261221T055421496Z-28953-ejl5ta`); the active invocation’s override was not established. Source does not establish that disabling the cache removes multi-gigabyte compiler-image allocation; Cargo still needs its build products, and the cache may restore matching units.

More importantly, `SEMIO_UNIT_CACHE=off` makes the wrapper return without cache settings and immediately invoke its inner compiler (`📜️core.ts:66,194–200`), before that wrapper’s `awaitCompileAdmissionV1` per-unit broker path (`:239–243`). The outer store and scheduler may remain governed, but equivalent per-unit broker enforcement must be demonstrated separately before treating the flag as a safe substitute. No build, source, cache, lane, process or policy was changed.
