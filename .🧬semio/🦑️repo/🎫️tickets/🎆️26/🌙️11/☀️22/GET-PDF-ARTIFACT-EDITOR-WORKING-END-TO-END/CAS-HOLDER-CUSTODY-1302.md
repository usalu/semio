# CAS holder custody, 13:02 UTC

The completed `🗑️generated/cas-reclaim-candidate-1226.jsonl` unreferenced-only dry run reported 16,926 scanned objects, 20,639,761,346 total and held bytes, 8,074 holder entries, two holder records, zero unreferenced candidates and zero freed bytes. It also reported zero `pinnedEntries` and `protectedEntries` in its holder summary. Those fields are not proof that the two holders are two running processes or that their entries have no other custody.

At 13:01:52 a bounded read of the default `/Users/ueli/.cache/semio/cas/v1/h` found two unexpired `unit-cache` root records with existing roots:

- `unit-cache-b17d9622dee231be`: `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u`, renewed 2026-12-26 18:53:19 UTC, expires 2026-12-27 18:53:19 UTC.
- `unit-cache-bcc3035b80c67964`: `/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u`, renewed 2026-12-27 13:01:51 UTC, expires 2026-12-28 13:01:51 UTC.

Each declares two indexes. These are root-level cache reference registrations: `🏗️build/🗄️cas/🫂️holders/🟦️.ts:21–30,41–48,61–62,103–121` defines liveness as unexpired registration plus extant root, and derives held digests from indexed entries. TTL is not a process-liveness witness. The new renewal shows recent owner activity on the second root, not which individual operation owns any entry. The first is not proven terminal or abandoned merely by its older renewal. The recorded dry run omits per-holder byte attribution and cannot prove which root alone holds a specific blob or how many physical blocks would be freed.

`releaseCasHolderV1` (:53–56) removes an entire root registration; no production call site was found in the scoped repository library search. It is not a safe retirement command for one completed PDF build. `pinnedUnitEntriesV1` (`🫂️holders/eviction.ts:40–55`) is an additional per-unit active-pin protection, not the definition of root-holder liveness. The normal owner collector may make a capacity eviction plan with its own checks and audit, whereas unreferenced-only mode deliberately avoids evicting held entries (`🧹️collector/🟦️.ts:222,253,293`). A terminal PDF operation does not by itself authorize dropping either shared root or all of its indexed references. No supported operation-specific retirement with a proved physical gain was identified here.

The sampled records are current observations, while the 12:31 collector result is historical and can change. No holder, entry, keeper, process or cache was modified; no collector or build ran in this audit.
