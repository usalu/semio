# Old reds of the start code, 29 December

Reading only. No test, build or edit. File: `🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts`, 33 cases. Logs: `hub-live-reds.log`, `hub-never-3.log`.

## 1. A broken file in promote mode: exit 1 (line 64)

**The product no longer holds a broken file in promote mode.** The test describes what was wanted.

Path (read):
1. `🚦️trampoline/🟦️.ts` line 163: the promote run stages every entry with `{current:true,signal}`.
2. `📤️promotion/🟦️.ts` line 585: a current demand refuses a candidate with held files or holes (`currentExactSource`), before the hold-back at line 638 can apply.
3. `✅️verification/🟦️.ts` line 57: one `blocked` entry gives `rollback`; `🏃️promote/🟦️.ts` line 110 answers 1.

Origin:
- `current:true` at line 163 is older (present in `95907161be5`, 17 December).
- The refusal came with `d9a463a0f42` (21 December 00:17), the exact-source repair of `RESTORE-FLEET-READINESS-ON-G1-M12`. It is not in the commit before it.
- The assertion was added with `1495e8afd44` (19 December), so it has been red since 21 December.

Effect: a renewal runs in promote mode, so one file that does not parse in the closure of the door or of any kernel blocks the whole renewal, instead of being held at its last proven bytes. The sibling case (line 35) passes because a sealed-mode command there is not a current one.

Not verified: the child's own messages are not in the log, so step 2 is read from code, not observed.

Smallest repair, if holding is still wanted in promote mode: at line 163 demand `current` only when the command line is a current command (`sealedCurrentCommandV1(argv,policy)`). The owner of the exact-source rule must confirm this.

## 2. The process ends with exit 130

What is read:
- The child of `bun test` ended on its own with status 130. The test-file layer saw no deadline of its own (`expired` was false, else the file would not be reported as a program fault), and the suite runner recorded a failed file, not a cancellation.
- `🚦️trampoline/🟦️.ts` line 228 is the only `process.exit(130)` in the start code. It needs a second signal on a listener that already aborted.
- The two invented SIGINT cases (lines 322 and 542) call their listener once. Line 322 ran and passed. Line 542 never ran.
- The owner ends a program with SIGTERM to the whole tree, then SIGKILL (`🪓️termination`). The orphan watch of a door exits 143, not 130.
- Suite `build-sealed` has `budgetMs` 300000, stretched by load. The stretched value bounds each case (`bun --timeout`) and, plus slack, the file.

What is not established: who ends the process. **I could not pin the path to 130.**

Case or duration:
- Both runs stop after the same last message, at 511 s and at 550 s.
- That fits a case that ends the process. It also fits a load-scaled limit, since work and limit stretch together. I found no such limit whose own message or flag matches.
- Candidate: line 377, "a cold named fleet run launches once ..." (inferred). It is the first case with no trace, and its second half would print "Strict inherited partition admission required", which is in neither log.

Deciding runs, in this order:
1. The case at line 377 alone (`--test-name-pattern="a cold named fleet run"`). Exit 130 there names the case.
2. If it passes: the whole file with `--json`, for `runningMs` and `budgetMs`. Equal values mean duration.

## 3. What ran (same in both logs)

The output of the file is flushed at its end, so order is known and times are not.
- Ran, certainly: cases 1 to 22 (lines 35 to 343). Case 2 is red; the others printed no failure.
- Last with a trace: the case at line 360, "a cold kernel starts only one promotion ...", by counting the "No sealed partition group" messages (inferred; one message either way).
- Case 24 (line 377): started or not, unknown.
- Never ran or left no result: lines 430, 482, 529, 542, 558, 574, 596, 612 and 629 (cases 25 to 33).

## 4. The other reds (same in both logs)

| Case | First error line | Cause | Since | Test or product | Repaired where |
|---|---|---|---|---|---|
| rescue: the real stored child has its packages at exit | `Expected: 9, Received: 75` | inherited pin variables of the stage run | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| rescue: forwarded termination retains the owned rescue | `Expected: true, Received: false` | inherited pin variables of the stage run | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| fallback: a start module that does not link runs the current generation | `toMatchObject`: code 75, "cannot load ... requires its admitted generation" | inherited pin variables of the stage run | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| fallback: a generation that does not start yields to the previous one | the same | inherited pin variables of the stage run | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| fallback: without a stored generation, exit 75 and the typed notice | `Expected to contain: "no stored generation is intact"` | inherited pin variables of the stage run | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| pin-scope: on the real process table | `ambient pin without owner`: expected `ownerAbsent`, received `inherit` | the runner's owner stamp is inherited from an ancestor | not dated: depends on how the run is started | test | `start-code-tests-say-what-holds-stage` |
| host-start-refresh: only status commands can reach optional refresh | `Expected: false, Received: true` | vector and SQL oracle still allow a refresh for `fleet status` | `cb12bded8d0`, 20 Dec | test | `start-code-tests-say-what-holds-stage` |
| dependency-origin: scoped sync and the held checkout | `A test process may not remove or rename anything below the cache roots` | the checkout snapshot goes to `~/.l` | test guards of 28 Dec (inferred) | test | `start-code-tests-say-what-holds-stage` |
| refresh-idle: diagnostics stay stored-only | `error: repo service host stop` | no stored-only clause for `service host stop` | law of 21 Dec 13:18; never in a commit | product (proposal below) | not repaired |
| scheduler-controls: host stop uses stored groups | `repo service host stop`: expected true, received false | the same | the same | product (proposal below) | not repaired |
| scheduler-controls: cold resource control refuses without promoting | `Expected: 0, Received: 10` | the same: 10 promotions for the stop | the same | product (proposal below) | not repaired |
| named-exports: only checked importers are decoded | `the captured workspace package uses its owned source row` | bare package imports are not followed, and the test passes no `imports` | `a654c062bcc`, 22 Dec | half a change (proposal below) | not repaired |
| readiness stage whose promotion is starved (🧪️tests/🚦️trampoline, part 7) | `toContain "readiness stage repo cache verify could not promote the tree"` | the door is never asked: its snapshot is 5 h old but the fixture tree changed seconds ago, so `sealedExplicitActionV1` (🏛️sealed/🟦️.ts:189) now also waits out the host's publication spread (`hard&&(own===0||settled(0))`); the one call is the kernel's (inferred from the received text "1 change(s) that are not promoted") | 9351e548c80, 2026-12-28 | test | open: age the fixture tree past `spreadMilliseconds` or give the case a spread of 0 |
| command of a bootstrap stage whose promotion failed (part 7) | `toBeGreaterThan(1)`, received 1 | same: the door is held back by the spread, only the kernel is asked | 9351e548c80, 2026-12-28 | test | open: same repair |

Both rows: seven-part run on live and with the repair, 30 green and 3 red each (`🗑️generated/hub-cases-LIVE.log`, `hub-cases-REPAIR.log`). No case ends the process by itself.

### What ends the whole file with exit 130

Read, not run. The parent did not stop it: a stopped capture throws instead of answering status 130, and the deadline timer of `repo test-file` would have set `expired`, which prints a deadline text. So the program ended itself. The one `process.exit(130)` in reach is `🚦️trampoline/🟦️.ts:228`, on the second signal its listener hears. One outside SIGTERM or SIGINT is enough for that, because the test preload `🧪️testing/🧹️scratch/🟦️.ts:66` raises the signal again at its own process (inference). Who sends the first signal is recorded nowhere. Both dead runs (511 s, 550 s) stop after the same 35 lines "No sealed partition group of the door".
Who sends the signals (read, not settled): no code in the trampoline tests, their fixtures, `🚦️trampoline`, `📤️promotion` or `🏛️sealed/🟦️.ts` signals its parent or its group; the two cancel cases (lines 322 and 542) call the attached listener directly, once each. Memory is unlikely, because the memory watch kills with SIGKILL, which would show as a signal, not as 130. A listener left behind alone does not exit: it needs a second delivery. What fits is one outside SIGTERM or SIGINT to the long-running process while any start-code listener is attached. Both dead runs got past case 21 and printed no failure of cases 31 or 32. With the progress reporter active (`a-run-ended-by-its-limit-says-so-stage`), the next such death names its case.

"This is not a test failure" comes from `🔬️test-file/🏃️run/🟦️.ts` (program fault): no counts, no failure lines, no diagnostic and no expired deadline.

### The stage

`start-code-tests-say-what-holds-stage`: tests only, on live, `after: []`, 7 files, generator `start-code-tests-stage.py`. It parses; it has not been run. No file is shared with `test-copies-never-publish-stage` or `publishing-holds-a-broken-file-stage`.

The names to take away come from `pinScopePolicyV1.scoped` (owner stamp included), in one helper, `🧪️tests/🧫️fixtures/🧼️unpinned.ts`. The refusal under a pin stays covered by "inherited ownership and promotion cannot launch a fallback", which passes its own environment.

| Repair | A change of the product that turns it red again |
|---|---|
| fallback (3) | `runStoredGenerationV1` refuses without a pin, or no longer runs or ranks a stored generation |
| rescue (2) | the rescue directory is removed before the child closes, not removed after it, or the exit status is not passed on |
| pin-scope | `pinScopeV1` answers `inherit` for a pin without an owner |
| host-start-refresh | `fleet` returns to the list of `backgroundRefreshCommandV1` |
| dependency-origin | `withSealedDependencySyncWorkspaceV1` accepts a foreign working directory |

Other tests of `🏛️sealed` that hand `process.env` on:
- Already strip the pin: `🧪️tests/🚦️trampoline` and `🧪️tests/🔏️host-seal`, both with names as literals. The trampoline one leaves the owner stamp, which is harmless without a pin. Both could use the helper later; the first is in the broken-file stage.
- Do not strip and showed no red in these logs: `🧪️tests/👥️processes`, `🗂️store`, `🚪️exit`, `🌱️self-heal`, `🔀️interleavings`, and the module probe in the rescue test (line 79). They need no change now.

### Proposal 4: `repo service host stop` from stored tools

- Who calls it (read): people and agents. The only automated text is the refusal of the drain, which names `--force`. I found no code that runs the command.
- What happens today when the tree cannot be published: with a usable stored group the start falls back to it, so the service can still be stopped, after a promotion attempt first. With no usable group the command is refused (exit 75) and nothing is stopped; the law's cold case shows the 10 promotions.
- So the law is right: a command that stops a process should not publish code first. Proposal: a clause in `diagnosticStoredOnlyV1` for exactly `service host stop`, with no other flag than the language, as the vectors say (`--force` stays as it is). With no stored group it still cannot run; the law expects exit 75 there.

### Proposal 5: bare package imports

- Today `missingExportRowsOfSnapshotV1` checks relative imports only. The load check of a candidate still links everything the entry imports statically, so a missing export there is refused.
- What can reach a machine (inferred): a missing export behind a package name in a module that is only imported lazily. It would fail when that command runs.
- Proposal: follow the captured resolution of each file (`imports`, which the capture already records and `affectedFilesOfSnapshotV1` already uses), and let the test pass the vector's `imports`.
