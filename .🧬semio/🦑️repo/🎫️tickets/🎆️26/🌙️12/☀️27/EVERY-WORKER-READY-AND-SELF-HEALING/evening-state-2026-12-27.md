# 🌆️ State of the workers, 27 December 2026, 19:01 CET

Sources: each worker's own records in the fleet store (`evening-state.py`, 19:01) and the protection round over the mesh (`stop-file-round.py`, 19:01; g1-m10, g1-m20 and g1-m22 asked again at 19:03). Read-only.

## In short

| | 07:41 | 11:52 | 19:01 |
|---|---|---|---|
| Workers serving | 5 | 9 | **15** |

The two earlier numbers are from the main session's day log, which counted workers serving tests with a present record. 19:01 counts workers whose record is present and says "serves", so the counts are close but not the same measurement.

- 12 of the 15 serve their current version; 3 serve on the previous one because the rebuild fails: g1-m08, g1-m11, g1-m18.
- 2 answer but do not serve: g1-m03, g1-m12.
- 5 have sent no record for more than 12 hours or have none: g1-m04, g1-m05, g1-m09, g1-m13, g1-m19. Of these only g1-m05 answers the mesh.
- All four protections: 16 workers (9 at 16:17). None: g1-m05, g1-m12. No answer: g1-m04, g1-m09, g1-m13, g1-m19.

## Per worker

"Behind the hub" is the age of the oldest hub entry the worker has not read yet. "Waiting" is the number of changes it has read but not applied.

| Worker | Serves | Version | Rebuild | Behind the hub | Waiting | Four protections |
|---|---|---|---|---|---|---|
| g1-m01 | yes | current | ok | 0 min | 0 | yes |
| g1-m02 | yes | current | ok | 0 min | 0 | yes |
| g1-m03 | **no** | none | fails; this same message since 17:56, 10 attempts, but not serving since 12:43 | 16 min | 1,535 | yes |
| g1-m04 | no record for 79 h | | | | | no answer |
| g1-m05 | no record for 12.6 h | | | | | **none** |
| g1-m06 | yes | current | ok | 0 min | 4,052 | yes |
| g1-m07 | yes | current | ok | 2 min | 721 | yes |
| g1-m08 | yes | previous, since 31 min | fails in `⚖️placement/🗣️standing/🟦️.ts:4` | 0 min | 238 | yes |
| g1-m09 | no record | | | | | no answer |
| g1-m10 | yes | current | ok | 0 min | 0 | yes |
| g1-m11 | yes | previous, since 44 min | fails: memory is critical, time limit passed | 24 min | 1,487 | yes |
| g1-m12 | **no** | none | sync is off | 5.5 days | 42,324 | **none** |
| g1-m13 | no record for 48 h | | | | | no answer |
| g1-m14 | yes | current | ok | 0 min | 0 | yes |
| g1-m15 | yes | current | ok | 20 min | 514 | yes |
| g1-m16 | yes | current | ok | 0 min | 0 | yes |
| g1-m17 | yes | current | ok | 0 min | 0 | yes |
| g1-m18 | yes | previous, since 12 min | fails: its tree changed or was incomplete during the build | 38 min | 679 | yes |
| g1-m19 | no record | | | | | no answer |
| g1-m20 | yes | current | ok | 0 min | 0 | yes |
| g1-m21 | yes | current | ok | 37 min | 88 | yes |
| g1-m22 | yes | current | ok | 27 min | 0 | yes |

"Current" is each worker's own newest tree. A worker that is behind the hub serves without the hub's latest changes.
