# 🛬️ Landing times, workers, verdict reuse: baseline and audit, 28 December 2026

Read-only. No test, build or landing was started. Code judged: `check-group-2c-a-stage` (G2). The records were written by older live code.
**M** = measured (read from a record). **I** = inferred (from code, or by subtraction).

Short paths: `gates` = `🚉️land/🔬️gates/🟦️.ts`, `remote` = `🚉️land/🛰️remote/🟦️.ts`, `recheck` = `🚉️land/🔁️recheck/🟦️.ts`, `flow` = `🚉️land/🧭️flow/🟦️.ts`, `client` = `🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts` (all below `📚️library/🏗️build/`).

## Sources
- `landings.md` in the `locks.root` ticket (`…/☀️13/FLEET-ONE-MACHINE-…/`), last written 26.12 20:44.
- Landing logs: `~/.local/share/semio/*land*.log`, `…/SATURATE-…/🗑️generated/landings/*.log`, `…/day-1226/land-*.log` (37 logs with a run id, 24 to 27.12).
- `.cache/f/runs` (run records of command `land`), `.cache/f/landed-recent.json`, `.cache/f/land-baseline/live-verdicts.json`.
- Total = log mtime minus run id time (M). Gate seconds are the log's own and include capacity waits. The repeated summary block is not counted twice.

## 1. Baseline

### Successful `repo land` runs since 25.12 00:00 (M)
| End | Log | Files applied (changesets) | Total s |
|---|---|---|---|
| 25 00:26 | batch3b | 34 (4) | 9309 |
| 25 02:54 | retirement-device | 4 (1) | 5869 |
| 25 03:13 | stage-compute-3b | 4 (1) | 5380 |
| 25 04:42 | rust-batch5 | 13 (2) | 5019 |
| 25 09:03 | batch4 | 102 (6 of 14) | 21859 |
| 26 11:20 | owner-hang-2 | 11 (1) | 5229 |
| 26 20:44 | first-aid | 31 (1) | 4764 |

- 7 runs, 16 changesets, 199 files (M).
- Since 26.12 20:44: **no landing through `repo land`** (M: `landings.md` has no later entry; all later `land` runs ended refused, failed, cancelled or abandoned).
- `landed-recent.json` names 4 stages (67 paths) on 28.12 06:30 to 06:54 that are in no record of `repo land`. I: copied in by hand. No times exist for them.

### NORMAL: `owner-hang-2-stage`, 11 files, 26.12 09:53:49 to 11:20:58
**Total 5229 s (M)**, 4 rounds (first check and 3 drift rechecks).

| Phase | Seconds | |
|---|---|---|
| Tool image | 22 | M |
| Overlay build, 4 times (242, 278, 215, 250) | 985 | M |
| Type check, 4 times (388, 102, 89, 166), with 149 s capacity wait | 745 | M |
| Suite law, 4 times (326, 886, 451, 269) | 1932 | M |
| Tests, 4 times (38, 46, 220, 205) | 509 | M |
| Cargo | skipped, no Rust | M |
| Tool check | **never recorded** (the gate exists only in G2) | |
| Cheap gates | 5 | M |
| Waiting for a running `show projects` before admission (25 lines, about 30 s each) | about 750 | I |
| Waiting for locks | no wait printed; held 111 ms | M |
| Apply, verify, publication | **never recorded** separately | |
| Rest (total minus the rows above) | about 280 | I |

Where the gates ran: all on the hub, except the test files of the last round (g1-m02, m21, m18, m11) (M).

### LARGE: `batch4`, 132 staged files, 102 applied, 25.12 02:58:44 to 09:03:03
**Total 21859 s (M)**. A batch that split itself on red gates.

| Phase | Seconds |
|---|---|
| Tool image | 7 (M) |
| Overlay, 12 builds (141 to 258 each) | 2317 (M) |
| Type check | 3569 (M), with about 160 s capacity wait |
| Suite law | 2630 (M) |
| Tests | 11324 (M) |
| Cargo | skipped (M) |
| Cheap gates | 28 (M) |
| Rest | about 1980 (I) |

Gates on workers: none printed (M).

The largest single stage (201 files) **never landed**. Its longest attempt, `5a7-2`, took 13712 s (M): overlay 931 (277, 654), type check 1274, cargo 1561, suite law 1760, tests 11240, window wait about 250. The eleven 201-file attempts took 48 846 s (13.6 h) together and applied nothing (M).

Cargo on a normal landing: `rust-batch5` (13 files): cargo 798, type check 74, suite law 476, tests 3015, overlay 162, total 5019 (M).

### Test gate time that is not test execution
Sum of `bun test` "Ran … [x s]" against suite law plus tests: owner-hang 1042 of 2441 s, first-aid 1281 of 2525 s (M). The other 1200 to 1400 s are queueing for capacity and process start (I). "test-file waited N s" counts from the start of the gate and cannot be summed.

## 2. Workers (G2)

| Gate | On a worker? | Path | Limits (`🚉️land/🔣️.json`) |
|---|---|---|---|
| typecheck | yes, one unit for all scripts | checkout-test offload with overlay delta (`remote:95-101`) | `typecheckSeconds` 1800 |
| suite-law, tests | yes, one unit per file | same (`remote:103-123`); parts of at most 24 files | `parallel` 4, `testSeconds` 900, `maximumTests` 24 |
| a test file queued on the hub | offered after 45 s | `gates:331` `offload` | `grantWait.offloadAfterMilliseconds` 45000 |
| cargo | yes, check phase only, in groups | `🦀️rust-change/🚦️gate/🟦️.ts:197-211`, `:266` | suites run on the hub (`:201`) |
| live baseline of tests | yes | `📒️baseline/🟦️.ts:179` | |
| live baseline of the type check, lock-sync, debug-lines, dangling-imports, tool-check, limits, rust-workspace, bench | **no** | hub only | |

Also: `remote.waitSeconds` 120, `pollSeconds` 15, `attempts` 3, `fleetCircuit` 2 infrastructure refusals (4 unsubmitted), `SEMIO_LAND_REMOTE=never`.

### Every way back to the hub
`remote`: 50 disabled; 60 circuit open; 59, 73, 82 cancelled; 72 fault (retried); 77 no room within 120 s; 78 room predicted too late; 79 an earlier file already waited in vain; 86 reason not retryable; 88 three failed asks; 98 and 108-110 no capable worker; 97, 121 nothing verified; 114 single file left open; 124 exception.

`gates`: 422 test banned on workers; 423 no fleet port; 424 circuit open; 426 circuit opening aborts the other pending asks; 446-450 full store or a non-capacity reason, after which the gate is not offered again; 434-447 partial answer, the open files run here. At 557-558 only the `hub` set of open test files runs here; **the others are not run at all** ("unplaced").

`client`: 73 no endpoint; 75 no replica cut; 76 unreadable input; 84 no Ready peer; 86 session declined; 94 request too large; 105 upload timed out; 119 bounced by workers; 124, 130, 132, 134 result too large, bad exit, not JSON, invalid; 128 worker fault; 151 all candidates claimed; 168 unmet; 177 exception.

Rust port: `🦀️rust-change/🚦️gate/🟦️.ts:200` disabled, `:201` phase, `:207-211` local, unmet, fault.

### How often (M, "no fleet worker verified it" and cargo "gave up" lines, 37 logs, older code)
| Reason | Count |
|---|---|
| **Capacity** | **75** |
| handed back to the queue twice, no machine has headroom | 31 |
| no compatible or eligible worker (the type check needs 8448 MB) | 30 |
| no other machine has headroom | 12 |
| queue timeout | 2 |
| **Infrastructure** | **62** |
| request upload took too long | 28 |
| fleet observation over 8000 ms (store, divergence report, scheduler policy) | 17 |
| replica has published no cut | 8 |
| "14 No other machine can take the action" | 6 |
| store does not answer / content store 401 | 3 |
| **cancelled** (I: mostly siblings aborted by the circuit) | 17 |
| result not JSON | 2 |

The circuit opened 28 times. In all these logs exactly one gate result came from workers. The upload cause (one presence request per file) is reported fixed in 5a8 (`findings-2026-12-27.md`); **no landing since has measured it**.

## 3. Verdict reuse (G2)

**Across landing runs: no passed verdict of typecheck, a test file, cargo or the tool check of the staged tree is reused.** A rerun after a red or a cancel starts again.

| What exists | Scope | Key |
|---|---|---|
| Recheck memo | one process, drift rounds only (`flow:127-148`; dropped at `flow:181` when blind) | per gate a list of input files and globs; stale if a changed path matches (`recheck:223-232`) |
| typecheck | gate row | import closure of the checked scripts plus `**/tsconfig*.json`, `**/package.json`, `**/*.d.ts` (`recheck:29`, `:128`) |
| test file | per file | import closure, beside-data and member folders (`recheck:32`, `:41`), literal paths; `**` if any source computes a path (`recheck:56`) |
| suite-law | gate row | the four law tests' inputs plus every suite table, project file, platform file and test file (`recheck:140`) |
| cargo | gate row | touched crates, dependents, their needs, workspace files; `**` for computed includes (`recheck:102`); everything without a journal (`recheck:140`) |
| tool check | none | run again whenever `bench` is stale, that is after any changed file (`gates:470`, `recheck:227`) |
| lock-sync | gate row | lock and patch inputs |
| debug-lines, limits | gate row | no inputs listed, so always kept |
| live-tree baseline (not the staged tree) | across runs, `live-verdicts.json`, 516 rows (400 passed) | file, import closure, member folder, setup files, bun version and `bun.lock` (`🔁️verdict-reuse/🟦️.ts:139`, `:154-163`); no clock (`📒️baseline/🟦️.ts:215`); law tests also by a whole-tree digest (`:224`) |
| incremental compiler state | across runs, not a verdict | typecheck cache is keyed by the **overlay path** (`🔬️typecheck/🟦️.ts:140-144`, `gates:178`): another slot starts cold |

Misses although nothing relevant changed:
1. A computed path makes the input `**` (`recheck:56`, `:228`): any counted change reruns the file. 22 of 25 test files were in this state (M, findings of 27.12).
2. Any `package.json`, `tsconfig*.json` or `*.d.ts` in the tree reruns the type check (`recheck:29`).
3. Any test file anywhere reruns suite-law (`recheck:140`).
4. Any change reruns bench and tool check (`recheck:227`, `gates:470`).
5. A deaf or missing journal: cargo depends on everything (`recheck:140`, `:226`).
6. Every fleet request has a random nonce (`client:92`), so the action cache can never answer it.
7. `🔁️verdict-reuse` (with a 24 h clock in its lookup) is not called by the test gate (`gates:312-353`).

How often reused (M, 37 logs): 16 scoped rechecks. "kept: no input changed": debug-lines 15, limits 15, lock-sync 4, type check 3, dangling-imports 3. Test files: 10, in 4 reports. suite-law and cargo: never. Across runs for staged gates: 0 (none exists). Live-baseline hits are not logged.

## 4. The three changes, ranked
Savings are upper bounds: they are the measured seconds the phase took, not a measured effect of a change.

### 1. Keep passed verdicts, keyed by observed reads, in drift rounds and across runs
- **Saves:** owner-hang: rounds 2 to 4 took 2434 s of gates and 743 s of overlay, **3176 of 5229 s**. first-aid: 2033 s and 685 s, **2718 of 4764 s**. Large retries: 201-file reruns repeated gates that had passed (13.6 h in eleven attempts).
- **Files:** `recheck`, `flow`, `gates` (read and store per file and per gate), `🔁️verdict-reuse/🟦️.ts`, the test runner in `🔬️test-file` to record reads (`observed-reads-design.md`), `🔬️typecheck/🟦️.ts` (program file list as key, cache not keyed by overlay path).
- **False-pass risk: medium to high.** A read that is not observed (spawned process, directory listing, a file that did not exist) keeps a stale green. Count absent paths and listings as inputs, keep `**` where observation is incomplete, and use the shadow comparison (`recheck.shadowLandings`).

### 2. Get test files and the type check running on workers, side by side
- **Saves:** owner-hang first round 752 s of serial gates against 388 s for the longest one, about **360 s**; in all, up to the **1200 to 1400 s** per landing that test gates spent not executing tests. Large: the tests gate alone was 11 324 s in batch4.
- **Why it does not happen:** 75 capacity and 62 infrastructure fallbacks against one worker result. The type check is one unit of 8448 MB. suite-law is declared 65 536 MB in `gates.sideBySide`, so nothing runs beside it on the hub.
- **Files:** `remote`, `gates` (order), `🚉️land/🔣️.json` (`sideBySide`, `remote`), `🔬️typecheck` (split per project), test file budgets.
- **False-pass risk: low to medium.** A worker refuses on a differing base. The "unplaced" files (`gates:557-558`) are the real risk and should not grow. First measure the 5a8 upload fix.

### 3. Make the overlay refresh cost proportional to what changed
- **Saves:** **985 s** (owner-hang), 1004 s (first-aid), 2317 s (batch4): 140 to 280 s per build even in rounds that print no full walk. After change 1 only about one build of 250 s remains to be shortened.
- **Files:** `🚉️land/🪟️overlay/🔄️refresh/`, `🪟️overlay/🟦️.ts`, `📜️change-journal`.
- **False-pass risk: low to medium.** A missed change tests stale bytes; the byte-identity check and the full walk on lost events must stay.

### Not ranked
The admission wait of about 750 s (I) in the normal landing is already partly addressed in G2, which starts that wait beside the gates (`flow:147`). No G2 landing exists to measure it.

## Never recorded
Tool check; apply, verify and publication time; snapshot and affected-test selection time; per-file capacity wait; any G2 landing.
