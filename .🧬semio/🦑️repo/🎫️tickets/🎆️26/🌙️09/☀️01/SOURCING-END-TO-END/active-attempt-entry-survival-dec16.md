# Active Attempt Entry Survival

At approximately 20:04 UTC, a read-only scan of distinct q369692 `(crate,key)` pairs in `hit` and `publish` events since 17:58 UTC through the last observed event at 20:01:58 found:

| Event kind | Distinct pairs | Entry JSON present | Entry JSON absent |
| --- | ---: | ---: | ---: |
| Hit | 762 | 102 | 660 |
| Publish | 568 | 499 | 69 |

There was no overlap between the two pair sets. Among keys first observed in the 18:00–18:09 UTC bucket, none of 630 hit keys or 20 published keys still had an entry variant. All 37 hit keys and 59 published keys first observed in the 18:50–18:59 bucket had one at the sample. The 18:56:47 capacity sweep documented in `unit-cache-capacity-sweep-dec16.md` lies between these observations, but its bounded evidence omits most keys; individual causation is not established.

This is local index-file presence, not a hash or object-integrity check, an expiry prediction or proof of future replay. Files may change during inspection; time and lane alone do not uniquely attribute every event to PID 6078. Current Cargo lane outputs and fingerprints are a separate layer and were not judged by this count. No cache or process was modified.

## End-of-attempt Follow-up

At 23:42 Berlin, 87 of 764 semantic hit keys and 677 of 862 cold publication keys from the now-settled owner still had a local JSON entry variant. The q369692 lane remained on its physical device and had an explicit restart hold. The entry and lane layers have separate custody. Object integrity, dependency-key reuse and Cargo freshness remain subject to the successor's actual checks. Observation `20261216T224225741Z-47930-5spnca`.

At 23:44 Berlin, the repository's existing six-hour pin API retained 19 exact cache entry keys from the settled owner under one task-specific pin. Selection required both miss and publication events, an existing entry with matching full key, at least 60 seconds of observed miss wall time, a cap of 20 keys, and no more than 400,000,000 distinct output bytes. The selected entries represented 312,838,676 declared output bytes and 6,364,960 milliseconds of historical miss wall time, including admission. The pin protects the entries from capacity eviction under the existing policy. A later source or dependency change can still make a retained key irrelevant, and a past miss duration does not establish a saving. Selection `20261216T224420311Z-50113-789b1r`, pin check `20261216T224447231Z-50579-glzqyh`, pin applied and read back `20261216T224451713Z-50668-8n5kqh`.
