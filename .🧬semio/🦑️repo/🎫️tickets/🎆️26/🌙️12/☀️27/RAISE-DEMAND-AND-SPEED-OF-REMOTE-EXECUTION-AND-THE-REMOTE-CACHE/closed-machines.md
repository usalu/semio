# Closed machines: what still counts (29 December, 13:09)

From each machine's own records (disk and memory at most 2 minutes old). "Publishes" is the machine's own word that it sends what changes on it. "Rests" is what its sync still has to fetch or write.

| Machine | Disk free GiB (12:17 to 13:07) | Memory free, state | Publishes / syncs | Rests | Reason that still counts | Open? |
|---|---|---|---|---|---|---|
| m14 | 37 | 6.0 GB, normal | yes / yes | 0 | folders below `.cache` unsaved; kept for the new sync program | technically the best; main keeps it closed |
| m18 | 22.6 to 19.4, falling | 4.9 GB, normal | yes / yes | 36 files | very long sync turns this morning; disk near 20 | second choice, if its disk stays above 20 |
| m17 | 27 | 4.4 GB, normal | no (unsealed) / yes | 0 | was in memory danger at about 10:50 | third choice, for a trial |
| m15 | 11.6 to 25.3, jumping | 4.9 GB, normal | no / NO | 0 | sync off; disk was below 12 at 12:16 | no |
| m03 | 14.2 to 12.3 | 3.9 GB, normal | no / yes | 0 | disk | no |
| m20 | 14.7 | 5.4 GB, normal | no / yes | 0 | disk | no |
| m11 | 21.5 to 14.0, falling | 3.5 GB, WARN | no / yes | 0 | disk and memory | no |
| m06 | 15 to 21 | 4.3 GB, normal | no / yes | 2,493 | still fetching; files set aside | no |
| m12 | 14 | 7.5 GB, normal | no / NO | 42,324 | far behind, sync off, a reset order lies there | no |
| m02 | 17 | 4.0 GB, WARN | no / NO | 0 | stays closed (main); setup folder to protect | no |
| m08 | 5.6, falling | 4.7 GB, normal | yes / NO | 314 | stays closed (main) | no |
| m22 | 33 | 3.8 GB, normal | no / NO | 0 | stays closed (main) | no |

- A mark closes a whole machine; a class is held for all machines at once. "Open only for `test-file`" does not exist: an opened machine also gets compile jobs.
- Tools: whether a closed machine really runs the text that keeps test copies from publishing was read for its job service only (current on m02, m03, m12, m14, m17, m18, m20, m22; not on m06, m08, m11, m15). None of them has had the trial with the incident's job.
- g1-m01 is off by the user's own switch. m13 has reported nothing for almost four days.

## Added 14:36

- **Own folders below `.cache`** (worker-readiness, the machines' own reports of 14:25 to 14:31): m14 `live-tree` 211 MB, `native-mcp` 1,193 MB, `fleet-view-tests` 133 MB; m17 none; m18 none now. m01, m04, m05, m12, m13, m19 unknown (old reports).
- **`sync: false` is no reason to keep a machine closed:** m15 receives everything (472,385 of 472,385 files) and only does not send. Only m12's sync is really off.
- m17 and m18 open when they hold 28 GiB (main session): at 14:20 they had 23.6 and 19.0.
- m10 closed since 13:33:41 for its swap (8.4 GB); opens after half an hour below 6 GB.
