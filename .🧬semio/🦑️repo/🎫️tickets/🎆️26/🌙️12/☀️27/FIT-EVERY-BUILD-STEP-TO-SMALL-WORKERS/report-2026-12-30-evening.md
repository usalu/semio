# 🪶️ Report, 30 December 2026, evening (lean-builds)

State: in work. "Measured" and "inferred" are kept apart; "not run" is a result.

## Before

### Waiting calls, all machines that publish (measured, 18:20)

Script: `waits-by-machine.py`; full output: `waits-before-2026-12-30-1820.txt`. Small = needs at most 1,024 MB. Each machine lists its longest waiting calls only.

| Calls | Listed | Median wait | Longest wait |
|---|---|---|---|
| small | 56 | 459 s | 7,283 s |
| large | 31 | 2,465 s | 6,116 s |

Single 512 MB reads had waited 2,184 s (g1-m02), 3,884 s (g1-m15), 1,441 s (g1-m07) and 1,244 s (g1-m06).

### Free disk (measured by the workers, 18:16, GiB)

m03 4.7, m02 5.6, m20 8.0, m01 10.2, m07 15.7, m06 16.7, m16 16.9, m18 18.3, m11 20.2.
Dry run of the collectors (cache-images, build-outputs, unit-cache, content-store, worktree-cache): g1-m02 frees 0 B; g1-m03 0 B in the four classes it finished; g1-m20 did not finish (one class, 0 B). The unit cache answers "hash area not supported by the installed repo program" on m02 and m03.

### Largest steps by peak times number of builds (measured, hub telemetry)

| Unit | Peak MB | Builds |
|---|---|---|
| `semio_plugin_actor_input_wire` (wasm32-wasip2) | 2,307 | 9 |
| `semio_plugin_actor_input_decoder` (wasm32-wasip2) | 2,275 | 8 |
| `semio_framework_artifact_flow_flow_document` (wasm32-wasip2) | 1,380 | 8 |
| `semio_framework_artifact_flow_flow_model` (wasm32-wasip2) | 2,004 | 5 |

Not compile units: type check 3.4 to 5.8 GB (17 alarms in four days), the hub's relay 4.3 GB (75 cancels by the guard in four days), a `git … index.threads=1` read 1.7 to 2.1 GB (89 cancels), graph planning 4.9 GB booked and 4.0 GB held on g1-m21.

## 1. Small calls

**Cause (measured by replay, `small-lane-replay.ts`):** the gate keeps a lane of 1,024 MB for small calls on a 16 GB Mac, but counts every running grant of at most 1,024 MB as a user of it. Each worker runs 5 to 8 resident services of 350 to 400 MB, so the lane is full for hours. The same ledger without the services admits the small calls at once.

**Second cause (read, and seen on the hub):** `python -c`, `node -e` and `bun -e` through `repo tools exec` were booked as a general command: 2,048 MB, at least 1,024. Measured peaks of small tools: python 6 MB, rustfmt 9, bun 10, node 13, rg 18, python reading a large JSON 79.

**Cure, written and not landed:** `small-calls-have-their-lane-stage` (a lane of 256 MB that services cannot fill; inline scripts booked as a small query). Out of tonight's landings: it must first be shown that `repo capacity run` works with the new policy and the installed program. All earlier trials of that call failed, also with live's unchanged files, because the trial wrote to live's `⚡️cache/implementation/partition.sqlite` through a link and the sandbox refused (kernel log). A new trial in a checkout of its own runs since 21:33.

## After, 21:40 (measured, same script; `waits-after-2026-12-30-2140.txt`)

| Calls | Listed 18:20 | Listed 21:40 | Median wait 18:20 | Median wait 21:40 | Longest 18:20 | Longest 21:40 |
|---|---|---|---|---|---|---|
| small | 56 | 28 | 459 s | **3,273 s** | 7,283 s | **16,463 s** |
| large | 31 | 20 | 2,465 s | **9,258 s** | 6,116 s | **18,193 s** |

**The two moments cannot be compared safely.** Both tables count LISTED calls (only the longest of each machine). Whether they were living callers was not kept at 18:20. An earlier text here said that waiting got worse; that does not follow. What holds: nothing of tonight that shortens waiting is on the workers yet.

**Proven waiting, 21:43** (`waiting-proven.py`, `waiting-proven-2026-12-30-2143.txt`): 47 listed, 46 with a living caller, 1 without (g1-m03).
- **g1-m15, real shortage:** 3,595 MB free, floor 2,457, 5.9 GB in swap. Our bookings there are resident services only (3.9 GB booked, about 1.8 used); about 11 GB are used by programs outside our bookings.
- **g1-m10 and g1-m18, a fault:** the first in line fits by the published record (1,152 of 1,299 to 1,737 MB; 1,632 of about 2,060) and does not start, for 5 hours and 86 minutes. Those behind it wait for memory. Probable, not proven: the installed `repo` there judges with its built-in floor of 20 % instead of the checkout's 15 %, which is 819 MB less. If so, only the native release cures it.

## 2. What landed tonight

| What | Effect |
|---|---|
| `capacity run` without fingerprint for private runs (21:00) | measured on the hub: 632 runs read a fingerprint between 01:00 and 21:04, none was ever joined; since 21:00 2 of 5 runs still did (ten minutes). About 11 hours of waiting a day is an ESTIMATE (632 times the median of an older sample of 98 runs) |
| Check of the installed `repo` (21:03, times added 21:13) | hub 4 of 4; `capacity run` 7.8 s. g1-m18 and g1-m21: files had not arrived by 21:40 |

Not a landing, but in use on the hub: `gentle-copy.py` (one copy at a time, in small portions) after clones of whole folders had probably ended the hub's sync at 20:19 and 20:23, copies of this session among them; the type check on a lasting copy (523 files laid instead of 27,656 entries, 3 s, peak 221 MB).

## 3. Mistakes of this session

- Clones of three whole folders at 20:18 and 20:22, in the minutes before both ends of the hub's sync. A match in time, no proof.
- Two test files written to live by hand copies through a link, from 20:22 on, without a landing. Found by the main session.
- Reported as true and corrected later: a new test as green that was red; the Rust partition refusing writes under 32 GiB free; a machine-wide slot in the birth test.

## Added at 23:06

| Subject | State |
|---|---|
| Far head | Live since about 22:00. Neither effect nor harm shown yet; it does not act on m02, m08, m12 (own files) nor in installed programs. |
| Recovery of an interrupted verification | Live 22:12, 59 of 59. |
| Light front | Not landed. Held because it would have turned a live test red (`publication-poll`, 14 of 15); mended, official 29 of 29. All tests it touches now run on the stage and on live. Types: joint check. |
| m02 | With the new cut its tools would be accepted (on a copy). 3 of 59 recovery tests are red with m02's own file: it reports no progress and starts a rebuild again; the snapshots themselves are right. Decision: main session. |
| Graph pair | Not ready: the proof on a finished graph needs the slot. Checking child 1,185 MB on 10 records, bound 1,250. |
| `capacity run` | Could never join from the repository root (fingerprint gives up at 50,000 entries). Removal recommended; decision: main session. |

**New tools:** `touched-tests.py` (which tests a stage really touches), the warning for unsent versions in `stage-reach.py`, `hand-mirror.py` lays named tests as files of their own.

**Mistake of mine:** a first run by hand looked green because the test was only a link and tested live.
