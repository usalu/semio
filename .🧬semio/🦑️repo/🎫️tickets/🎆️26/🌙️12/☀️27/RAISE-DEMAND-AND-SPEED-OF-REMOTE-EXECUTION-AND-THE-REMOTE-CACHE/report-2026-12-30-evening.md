# 🛰️ Report of remote-cache-exec, 30 December 2026, evening

Started 18:09. "Measured" and "inferred" are kept apart. Logs: `~/.local/share/semio/rce-logs/20261230/` on the hub.

## 1. Before (measured, about 18:10 to 18:20)

| Figure | Value |
|---|---|
| Units compiled on a worker, whole fleet | 8 in the last hour; 598 an hour one to three hours ago; 914 an hour three to six hours ago |
| Scheduler since its start at 17:55 | 0 completed, 9 cancelled while waiting, 12 declined at the door |
| Machines that may take work | 2 of 16 registered (g1-m16, g1-m21); both short of memory |
| Units compiled at home, last hour | 10,214 |
| Cache questions for build results, last hour | 53,432 found, 44,839 not found: 54 % found |
| The same without the hub | about 48,700 found, 31,400 not found: 61 % |
| Cause of "not found" | never stored 44,224; dropped for room 602; outdated 13 |
| Cache questions without an answer in time | 770 |

## 2. Why all 16 workers said `headroom: false`

- **Measured in the code:** the status field is false for every drained worker, whatever its memory (`placementHasHeadroomV1`). That is 14 of the 16.
- **Measured in the machines' own reports** (20 readings, 18:11 to 18:21): room at g1-m14 20 times, m17 19, m20 17, m21 17, m22 6, m16 5.
- For the two open machines the field asks for a job of 2,048 MB. Of 2,802 refusals since 29 December, 63 % were for at most 1,024 MB.
- **The accounting is not wrong.** Where a machine itself says no, live local requests are waiting (18:15: m08 22, m10 19, m11 16, m21 11), and a lent job never passes them. A request whose owner is dead is dropped before it can hold anything back (read in the code).

## 3. Marks

List with evidence sent to the main session at about 18:20 (`remote-cache-exec-marks-2026-12-30-evening.md` in the shared notes folder). Decision open. Nothing opened so far.

## 4. Classes

- **test-file and typecheck** run on g1-m16. While held elsewhere, 485 test files and 35 type checks were told "held back" since 29 December, 21:00 UTC (count of the log lines, not of different files).
- **cargo:** never tried. Waits since 18:21 for 2,248 MB on g1-m16, behind six others; room there at that time -346 MB.

## 5. Fallbacks

- `infrastructure`, `deadline` and `unmapped-path` are small now: 0, 0 and 8 in the last hour (`infrastructure` was 391 an hour on 29 December).
- Since the shorter wait landed (about 13:46), 1,059 of 1,121 units (94 %) that were worth sending and stayed at home did so because no open worker had room; 47 were `not-portable`, 8 `unmapped-path`.

## 6. Cache

- **The hub asks about 14,000 times an hour for results that do not exist,** three hours in a row, also with no remote job running. Connections are held by the graph's owner pool. Which program asks is being proven.
- **`repo remote-cache status`** still fails in the installed native program. Fields: `miss-new`, `miss-evicted`, `miss-stale`, `rejected-outdated`, in `server.counters.ac` and `server.session.ac`. The TypeScript command works (exit 0, 18:17). The repair is a native release, which is held.

## Cache server: landing of `cache-server-holds-its-folder` and one pause

- Live 21:33:49; successor 66795 started 21:38:52, listens since 21:39:35, holds `.server.open` (lsof 21:39:42, 21:40:35). No answer missing for 5 s or longer during the handover; slowest request 5.7 s; none refused.
- Before the landing, at about 21:32:40, the old process 86913 gave no answer for 7.5 s and went on without a renewal. Cause unknown. Slow copies on the hub were being replaced by fast ones around then; nothing shows a link. To be looked into only if it happens again without a renewal.
- worker-readiness ended its interim guard (89994) at about 22:10: `lsof` shows the server alone with `.server.open`. Its whole-folder question (`holder-census`, "tree") does not finish within 60 s there and answers "unknown", which allows no removal. Not tested: a real disk emergency, each cleaner one by one.

## g1-m18, 30 December, late evening

- Opened by its watcher at 23:08:05 after 30 calm minutes; five units until 23:23. Closed 23:41 at the wish of worker-readiness: `.cache/b/d` is not mounted there, the installed packages are missing, and the repair needs ten minutes without a write. Opens again on worker-readiness' word that it serves `test`.
- Owed by this session, not tonight: a worker whose result folder lies on the plain disk while its partition is missing refuses remote work by itself and says so (agreed with worker-readiness).
- lean-builds' installed-repo test: g1-m10 22:11 declined for memory (512 of 1,536 MB); g1-m18 23:33 not begun (`test` withheld). Second try on g1-m18 only with the main session's word.

## Before-figures for the whole fleet (30 December 04:00 to 31 December 04:00)

Measured from the metric rings of 16 machines and the hub with `fleet-day.ts <output.json> 2026-12-31T04:00:00+01:00`. The figures of 04:22 in the coordination file covered only g1-m01 to g1-m07. No figures could be read for g1-m09 and g1-m19.

| Figure | 24 h |
|---|---|
| Cache questions found / not found | 552,929 / 943,712 (36.9 % found) |
| Units compiled | 105,694 |
| Units restored from the shared cache | 33,141 (hub included) |
| Units restored from the machine's own store | 61,582 |
| Units sent to another machine | 6,767, that is 282 an hour on average; hourly 0 to 1,602 |
| Units sent and then compiled at home after all | 1,773 |
| Machines open for units at 04:22 | 1 of 15 registered |

Until about 09:00 on 30 December the cache was full and refused 916,912 writes, so this day is worse than an ordinary one. For the comparison take the hours after 13:00 as well.

## Marks and openings, 31 December

- g1-m18 open for units since 04:35:29. g1-m16's mark renewed until 3 January; 18 further marks renewed until 5 January, reason and setter unchanged.
- `waiting-questions-are-no-misses` cleans the count and takes load off the hub. It saves no compile time.

## Events that move the figures, 31 December

| Time | What | Effect to expect (not measured) |
|---|---|---|
| 04:35 to 05:05 | g1-m18 open for units | 50 units taken |
| 05:09:46 to 05:11:40 | g1-m10 open for units | 4 units taken |
| since 05:25:58 | g1-m21 refuses every job (32 images attached) | nothing sent there |
| 05:54:36 | glTF part 1 live | 1,236 crates of the hub workspace stale once: more units asked for, more not found |
| 05:55:26 | lock portion 1 live | 40 workspaces build again with --locked: more units asked for |
| later | `actor-input-is-decoded-once` of lean-builds | all plugin crates get new keys once |
