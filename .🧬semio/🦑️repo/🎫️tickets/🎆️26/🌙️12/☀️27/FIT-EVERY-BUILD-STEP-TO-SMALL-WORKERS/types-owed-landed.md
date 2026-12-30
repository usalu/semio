# ⚖️ Stages that went live with "types owed"

The first large check covers all of them together: their files and the files that import them, live as it is now against live from before the first of these landings. A stage leaves the list when its verdict is there.

| Live since (30 Dec) | Stage | Checked so far |
|---|---|---|
| 06:31 | lost-work-never-expires-stage | nothing; the trial on g1-m21 (remote-cache-exec) has given no verdict that I know of |
| before 30 Dec 07:48 | full-store-ends-the-offload-stage, store-writes-compressed-r2-stage | the same |
| 10:56:07 | tool-renewal-fits-small-workers-stage | nothing |
| 10:56:18 | old-tools-finding-stage | nothing |
| 11:40:08 | disk-stop-teaches-the-need-stage | nothing; 4,052 files with the changed ones alone |
| about 11:57 | collectors-hold-the-floor-stage | nothing |
| 11:56:50 | child-output-arrives-whole-outside-sync-stage | its 4 changed files: no error; importers open |
| about 12:50 | git-asks-no-monitor-stage (fast-landings, 14 files) | its owner checks the changed files; types changed for others: `toolEnvironmentV1` |
| about 12:50 | empty-runs-are-red-stage (fast-landings, 21 files) | its owner checks the changed files; changed for others: `LandTestOutcomeV1`, `landTestRowsV1`, `StageRunResultV1`, `StageFleetVerdictV1` |
| after 12:33 | pressure-run-asks-only-its-own-classes-stage | nothing |
| about 13:03 | finished-run-returns-stage | its 4 changed files: no error; importers open |
| today | half-sets-stage | **complete: 1 new error, only in its test**; cured by half-sets-types-stage, live 11:55:33 |

Checked in part: warden-uncovered-stage (changed file: no error; importers open). Complete: byte-range-tests-back-stage (no error).

## Not landed yet, no verdict from the small check (ended at 900 MB, 30 December 13:30)

`producer-knows-the-fence-stage`, `start-door-test-in-seven-stage`, `stage-typecheck-on-workers-stage`, `typecheck-booking-follows-the-size-stage` (its own files ended at 1,000 of 900 MB). When they land they move into the table above. `crate-search-says-unknown` (fast-landings) belongs to the large check too, as its owner asked.

## The large check on a worker

Tried on g1-m16, 13:26 to 13:30: it never began. The job booked 2,700 MB and the compiler asked for 3,192 MB beside it, with 719 MB to spare. Next step: the inner request has to run within the outer booking (asked of remote-cache-exec). Until then no large check has a place.
