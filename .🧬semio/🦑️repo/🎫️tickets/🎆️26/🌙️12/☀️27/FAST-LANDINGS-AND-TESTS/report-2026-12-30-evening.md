# 🛬️ Fast landings: report of the evening of 30 December 2026

"Measured" comes from a record or a run; "read" from the code only; "not run" is a result. State: 18:31.

## Stages waiting

| Order | Stage | Against live | Open |
|---|---|---|---|
| – | `producer-knows-the-fence` (8 files) | **LIVE 18:25:37** (main session) | repeat of its five test files on live's text: queued; large type check owed; promoted on the hub shortly after 18:35 (main session) |
| 1 | `a-held-class-holds-fleet-runs-too` (6) | rebased 18:19 onto 1a, reach clean, sum ec931674… | tests done: 144 passed, 1 failed (`ask-again`, red on live alike), exit 1, PROVEN; red on live 3 new cases, exit 1. Names: 0 importers would break. would-promote exit 0 at 19:17 (587 s). **LIVE 19:22:47**, types owed (joint check with part A) |
| 2 | gate chain, part A: ended-runs-teach-their-need, mandatory-booking-is-kept, three-gate-tests-follow-their-contract | fits, reach clean; exception for `mandatoryPlan` taken out 18:33; names: 0 importers would break | tests moved to the light way 19:35 (184 files; red run 5 files); types BEFORE the landing: one check together with fleet-runs (`next-two-landings-CHECK-ONLY-stage`, 21 files), queued; would-promote after green tests | Red on live (light way): cut-run 0 of 1, funded-plan 1 of 3; the three corrected gate tests pass on live, 14 cases.
| 3 | part B: a-service-grant-names-its-standing, service-capacity-test-starts-the-service | being changed by worker-readiness: only `booked` admits a plan | sum and tests to come |
| 4 | part C: a-failed-measurement-counts-in-full (4 files, sum 0dae56e3…) | corrected: larger of booking and last measured amount; own case red on the old text, green on the new (worker-readiness) | waits for B, may be rebased; would-promote stopped without a verdict, runs again when B stands; two cases of `🎈️unadmitted-charge` stay red for want of `adoptedAfterMilliseconds`: "the shipped policy is the policy of the language-agnostic cases" and "every case is charged as the hand-written answer and the independent Python oracle say" (tonight run on the chain only, not on live) |
| 4b | part D: a-request-with-one-size-is-refused-at-once (2 files) | on C's text; agreed by the gate's writer | lands after C; types together with C. Later: E `room-must-hold-before-the-clock-stops` (after 31 December), F "a one-size request is not trimmed" (only after a count) |
| 5 | `clean-up-only-from-a-real-checkout` (49) | fits, reach clean | types wait for g1-m16; tests not run |
| 6 | `m10-m21-instances-joined` (2) | fits | product code, so not on the hub; g1-m16 has no room; holds nothing up |

`room-must-hold-before-the-clock-stops` stays out (table of 31 December).

### Does a stage of the gate chain let more start? (read, not measured)

- ended-runs: no. mandatory-booking: no today; the mark `mandatoryPlan` that would matter is on live in no source file searched.
- a-service-grant: yes, a graph service plans on while its memory is lent. Hence apart from A.
- a-failed-measurement: in one case yes. After a failed measurement the charge is the booking alone; a run that holds more than it booked is charged less than on live. Correction asked of worker-readiness.

## Time of one landing, step by step

Example: `producer-knows-the-fence` (8 files). The steps lie on different runs, so they are not one clock time.

| Step | Time | Source |
|---|---|---|
| wait for a hub slot | more than 17 min for my steps queued at 18:17 to 18:19 (one began at 18:30, others still wait at 18:36) | measured, tonight's queue, not the fence |
| list what the last run wrote, tonight | 5.6 min (334 s) | measured, fleet-runs run started 18:30:35 |
| prepare the copy before the first test | 6.1 min for "fence-producers" (368 s), and 2.7 min listing before it (161 s) | measured, 30 December |
| would-promote | 6.8 min (407 s) | measured, 18:15 to 18:25 |
| hand-over to live | not measured | |
| live to promoted on the hub | 9 min 46 s (18:25:37 to 18:35:23) | measured, `promoted.json` of the hub; the tool pointers were swapped from 18:35:05 to 18:35:23, what filled the time before is not known |

The promotion alone uses up the target of 10 minutes. It has not been taken apart yet.

### One whole stage test tonight (fleet-runs, 18:30:35 to 18:57:30, load 60 to 78)

| Part | Seconds |
|---|---|
| list what the last run wrote | 334 |
| walk of live and links | 770 |
| rest before the first test | about 65 |
| 21 test files and the closing check | about 445 |
| `repo stage test` as a whole | 1,548 |

## Where the time of a stage test goes (measured, logs of today: 1a-alone, 1b, fence-producers)

| Step | Seconds |
|---|---|
| list what the last run wrote | 134, 189, 161 |
| full walk of live | 340, 565, 368 |
| would-promote (fence) | 407, of it copy 74 |

- Cause of the walk: the change journal is not asked since 29 December, on purpose, because macOS loses file changes silently. It stays so.
- `clonefile` of `🧰️framework` and `🌎️hub` 8.6 s, `✏️s` 14.9 s (load 62 to 71). The present first build with clones took 460 and 512 s on 27 December; where its rest goes is not measured.
- Being built: `stage-overlay-is-cloned-anew-stage`.
- First timing (19:17:33, load 78, empty base): copy ready after 270.5 s; whole step 304.8 s real, 7.6 s user, 59.4 s system. NOT a proof: the test did not start (exit 3, "The tool cargo has no pinned channel"), cause open. Largest parts left: nested-dependencies 97 s, `.🧬semio` 86 s. No figure of live's path on the same test yet, so no before and after.

### Copies for the light test runs

`mirror2.py` copied `🏃️process` and `📚️library` file by file: about four minutes for the first of two copies (18:25 to 18:29, load about 65). `mirror-clone.py` does it with `clonefile`: 3.6 s, same number of files as live (4,828 and 17,335). `prove-chain.sh` uses it.

My two halves of the whole chain were ended by me at about 18:30, before any test had run, because the last stage changes.

### The light way is the normal way since 19:27 (main session): page `light-stage-test.md`

`parallel-stage-test.sh` (FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS), extended by me 19:30 to 19:33: at most two runs at a time, strict check for live's files, last line OFFICIAL yes or no. No hub slot. Not for builds, large type checks, tests that touch the store or processes. Since 19:41 also: fewest files first, the kernel ends a program that reads live's text of a changed file, copied files are compared with live at the end.

| Same tiny stage, one test, load 70 to 80 | Whole | System time |
|---|---|---|
| light mirror (without 413 s waiting for a turn) | 82 s | 7.8 s |
| clone, empty base (test did not start, fault of the set-up) | 305 s, copy after 270 s | 59.4 s |
| clone over a used copy (test did not start, same fault) | 257 s, copy after 236 s; 5 files that changed meanwhile were repaired | 55.2 s |
| live's way | 1,073 s, passed | 94.4 s |

The clone is not developed further for now (rule of the main session: mirror under two minutes).

### What limits the light way (measured 20:02)

12.6 GB available, 1.6 GB bookable; six of 12 bookings are fingerprints of `repo capacity run` (3.1 GB booked, about 0.7 used). Hence two turns instead of four, 16 runs waiting. Each fingerprint delays its command by 63 s in the median (lean-builds, 98 steps). Decision asked of the main session.
Copy of an ordinary stage: 13 s (one clone of `🧰️framework`), before 63 s and more.

### Faults of the light way found in use, all mended by 20:24

| Time | Fault | Effect |
|---|---|---|
| 19:41 | a refused reading could be swallowed by a test | a false pass was possible; the kernel ends the program since then |
| 19:55 | imports by package name led to live | false reds |
| 20:01 to 20:10 | any change on live in the framework counted | false OFFICIAL no |
| until 20:14 | `🌎️hub` was a link and led back to live | "nothing ran", among them a-private-run and the first portion of part A |
| until 20:22 | the link check followed every path a text mentions, 15,833 files and more than 100 s | now 7,746 files, 22 s, 0 of live's |

### 20:19 and 20:23: the hub's sync ended by its watchdog under load

- Pause since 20:32: `hub-slots/quiet` and `light-turns/quiet`. New rule in both scripts: nothing starts while the sync has run for less than 15 minutes; two light turns, four after 30 calm minutes with a load of at most 60; every run with `taskpolicy -b`.
- My share, inferred: since 20:01 the light way cloned whole folders and cleared the old copies in the background. Clearing one full copy (of the clone stage, ✏️s included) was measured at 942 s and 118 s of system time. The figure "8 s system time" for the light way was a stage of one tiny test with a copy of three files; it says nothing about whole copies. Copies are only moved aside now; `copies-cleaner.py` clears them when the load is below 30.

### Tests red on live, looked at one by one (`old-reds-mended-2026-12-30.md`)

Eleven small stages, proven in light copies only, no official run: script-declarations-name-every-export, an-emptied-folder-leaves-the-snapshot, a-changed-roster-manifest-relists, the-current-door-test-runs-an-exact-capture, lane-loan-vectors-name-their-floor, declared-envelope-vectors-say-mandatory-plan, a-full-store-is-remembered-by-its-address, the-affected-synopsis-test-names-subtree, the-affected-folder-test-names-the-oracle (STOP: Rust), ask-again-knows-the-behind-memory, dependencies-offers-the-flag-its-sync-reads (STOP: Rust). Not red on live: root-command, fleet-collect. Open: lane-store-closure (needs Rust), AMBIENT LAW of typecheck, one case of affected.

### Clone stage: not ready

Copy after 133 s, 30 of 30 cases, but clearing a copy costs 942 s and 118 s of system time; with it a run costs more system time (173 s) than live's way (94 s). No type verdict, most suites not run on the last text.

## Tests off the hub

At 18:16 no worker had room (`fleet status`: 0 of 158 slots running, 117 queued); test files are open on g1-m16 only. Its line held five entries, the oldest since 17:30.

## In work

- Type check at about 2 GB: NOT shown, no measurement; a check with importers books about 3,704 MB today (`typecheck-at-2-gb-2026-12-30.md`).
- Refusal at once of a request that can never be admitted: `a-request-with-one-size-is-refused-at-once-stage` (2 files), red on live, green on the chain, given to worker-readiness as part D. It would not have refused the request of blocker 3797.
- Tests red on live: 84 test files found in logs and pages (`red-on-live-all-2026-12-30.md`), most not classified, not all red today. An agent checks and mends the most frequent ones.

## Needs the user

Nothing so far.

## After the pause: what must be true first, then the order (20:42)

Before any start: `gentle-copy.py` and the changed `trial-mirror.py` proven (longest gap of another write under 1 s while a copy is laid), sync 15 minutes without a restart, load below 40, word of the main session.

1. verify-pack of the hub's git history, alone (worker-readiness)
2. light, two turns: a-private-run (private-run, fingerprint-admission, closed-admission); room-is-judged with its new text; room-LIVE2 (4 files); restart-keeps-its-proof if its run has not ended. Place kept for `one-pack-is-checksummed-stage` (ten files, urgent since old git packs went at 20:19): before or after room-is-judged, the main session decides, asked by remote-cache-exec
3. slot: the three files of room-LIVE with a sandbox of their own; no step that builds a pool copy anew
4. small-calls, interrupted-verification, set-gate-3 (7 files), relay-books (5), part A in portions, C on A, the lent-plan runs
5. joint type check (54 files); the eleven stages for old red tests

Waits for the change of `would-promote.py` (it clones the installed packages in one call): every would-promote, first cache-server's, its only missing paper. I tell remote-cache-exec when it is done.

## 21:05: the private run is live

- `a-private-run-takes-no-fingerprint` landed about 21:02 (4 files, 14 of 14 cases). Same empty command through `bounded.py` on the hub: 120 s before (84 s of it the fingerprint), 23.9 s and then 4.8 s after. Two single measurements, with four light runs working beside them; the median over many steps follows.
- "Live moved under the copy" counts only files loaded for certain, files beside a test and files in the stage's own modules. For `a-private-run` that is 230 files loaded for certain instead of 7,749 reached by name. The others are named in the log. Limit: an import made only when a line is reached, in a file that is not the stage's, is named but does not turn the line to no.

## 21:10: papers of `restart-keeps-its-proof` (from worker-readiness)

would-promote exit 0 (20:17, same contents, before the 6 new files were listed in `bases`). Types: in joint check 2 since 21:07. `store-writer`: 9 pass, 0 fail alone, on live's text and on the stage's; its two reds came in a run under `taskpolicy -b`. Not run: a real restart on a worker, Windows, Linux. Lands after nothing; `partitions-say-their-receipt` about ten minutes after it. Expected after the landing: every worker is "not ready" once more, about 10 s, a few minutes at worst.

## 21:13: table for the landings

All six fit live, dropped-names exit 0 for each (21:10).

| Order | Stage | Sum, files | OFFICIAL | would-promote | Types |
|---|---|---|---|---|---|
| 1 | cache-server-holds-its-folder | f5feb09d…, 2 | green on the stage, red on live shown; the literal line not found again at 21:12 | owed, next in the slot after joint check 2 | paid, joint check 1: no error of its own |
| 2 | restart-keeps-its-proof | 18531e86…, 8 | no so far (exit 1, `store-writer` under `taskpolicy -b`); rerun at work | exit 0 | running, joint check 2 |
| 3 | no-large-folder-is-cloned-at-once | 7d7aeb27…, 15 | owed, waits in the light line | owed | running, joint check 2 |
| 4 | interrupted-verification-is-recovered | 3d351ed8…, 10 | owed, waits in the light line | exit 0 | running, joint check 2 |
| 5 | room-is-judged-at-the-units-size | 75d79c87…, 14 | owed, 27 of 50 scheduler files valid and green | owed | running, joint check 2 |
| out tonight | small-calls-have-their-lane | 6572b342…, 15 | none | not asked | not asked |

## 21:20: changes since the table

- `restart-keeps-its-proof`: 11 of 12 files green (71 cases); `store-writer` 4 pass, 5 fail at load 76 (real limits of 60 and 100 ms), alone 9 pass on live's text and the stage's (log in EVERY-WORKER-READY-AND-SELF-HEALING). OFFICIAL no: exit 1, live moved. Handed over with types open.
- `room-is-judged-at-the-units-size`: new sum 7a419520…, one test file changed (`🚪️offer`), its types go into the joint check after number 2.
- `cache-server-holds-its-folder`: no OFFICIAL line existed; logs of 19:23 checked, four files green, both files of the stage unchanged since 19:08:55. The main session runs would-promote itself.

## 21:30: slow class gone, copy lock in order

- `taskpolicy -c utility` (from 20:3x to 21:23) made small file work 10 to 40 times slower (measured by the main session). Joint check 2 with it: the listing of the overlay was not finished after 16 minutes. Without it, started again 21:25:07: listing 77.7 s (260,759 files), whole overlay up to date after 168.6 s, types from about 21:29. Ended while it still listed, so pool-3 stayed finished and nothing was cloned.
- Runs that were already WAITING before 21:24 also carry the slow class: `light-turn.py` and `hub-slot.py` read the priority at their start. They have to be queued again. Mine are.
- Copy lock: it was a plain kernel lock, first come, held to the end of a copy; type checks and would-promote asked for it outside the light line. `gentle-copy.py` now keeps a line that follows `light-turns/order`, a running copy gives way to an earlier place, and 25 minutes of waiting go before all. Tests with real programs, independent of time; four deliberate faults caught.

## 21:36: joint check 2 and the first standing copies

- Joint check 2: 205 files, 15 stages, 21:25:07 to 21:34, exit 1, 160 errors in 1,184 files (check itself 275 s). 13 stages have no error of their own. `a-service-grant-names-its-standing` 18, `mesh-42` 38 (tests only). 104 errors in 45 importing files; those known from joint check 1 are marked, the others are compared with live.
- `restart-keeps-its-proof`: types clean; no importing file with errors imports its files by relative path.
- Standing copies, laid whole for the first time in the normal class: turn-8 (types) 523 files in about 2 s; turn-1 (light) 11,223 files and 7,998 folders in 95 s. The same stage took 350 s before, in the slow class.

## 21:41: restart-keeps-its-proof complete; the light way without the slow class

- `restart-keeps-its-proof` (18531e86…, 8 files): OFFICIAL yes, 12 of 12 files, types clean, would-promote exit 0. `store-writer` 9 pass: its reds came with the slow class.
- Red proof of `no-large-folder-is-cloned-at-once` on live's text: three of the four test files red, as intended. Whole run 185 s: copy 11 s (15 of 11,230 files laid), check for links 55 s, tests 118 s.

Landed: `cache-server-holds-its-folder` (f5feb09d…, 2 files) live 21:33:47, in effect 21:39:35 (5 min 48 s; a new process holds the file, no request refused; rollback folder exists; reported by the main session).

## 21:49

- `no-large-folder-is-cloned-at-once`: first run of its tests found a real fault (macOS gives non-empty folders below a cloned folder the time of the clone; the program promises to keep times). Mended, new sum 22c70574…, tests queued again, types of one file owed.
- Write gaps with a comparison (lean-builds, 21:36 to 21:46): longest 0.62 s with a copy, 0.97 s without. Laying copies is not what makes the gaps.
- TypeScript 7 at 1,900 MB is not enough for a stage with 407 files (ended at 1,925 MB); started again with 4,096 MB.

## 21:55

- Landed: `restart-keeps-its-proof` live 21:44:20 (complete at 21:41).
- Light line: three turns (main session), two when a beat in the last two minutes was older than 3 s. A waiting run notices a new text of `light-turn.py` or `sync_age.py` and starts itself again in its place; runs queued before 21:51 do not have that yet.
- "A type does not fit itself" (a file seen in the copy and on live): not in joint check 2, whose errors name only its own copy; it concerns the light type check on `turn-8`. To be mended in `turn-mirror.py` (mode for types), with a test.
- Joint check 3 queued in the slot: A, C, B (91c94caa…), D, no-large-folder (22c70574…), store-writer-test-drives-its-time (d99e59fe…); 53 files.

## 21:57

- `no-large-folder-is-cloned-at-once` (22c70574…, 15 files): OFFICIAL yes, 4 of 4 files, on the mended text. Types of the changed file, then would-promote, chained outside the slot.
- Light type check: files reached by package name came from live (seen twice). Mended with `own-packages.py`; the check gives no verdict when a file is seen twice; test 3 of 3.
- `room-is-judged-at-the-units-size`: sum now 5dbdd1ea…, 15 files, not final; not before 23:00 (remote-cache-exec). None of the errors in importing files names one of its new functions.
- Open: `🏗️buildscript/☁️offload` and `☁️stage-remote` are refused by the worker's sandbox probe in the slot; no run known in which they passed on live.

## 22:10

The five fence tests on live wait: verify-pack (worker-readiness, since about 21:14) is still running. They join the normal slot line by themselves when it has ended.

## 22:15

| Landed tonight (times from the main session) | Live since |
|---|---|
| producer-knows-the-fence | 18:25:37 |
| a-held-class-holds-fleet-runs-too | 19:22:47 |
| a-private-run-takes-no-fingerprint | about 21:02 |
| cache-server-holds-its-folder | 21:33:47 |
| restart-keeps-its-proof | 21:44:20 |
| a-far-head-is-not-passed-for-ever | 21:56:51 |
| the-site-packer-is-declared | 22:12:26 |
| interrupted-verification-is-recovered | 22:12:35 |

Three light turns since 21:56:36: no beat of the sync above 5 s until 22:14 (looked at every 3 s), load 48 to 67.

## 22:17

- `a-far-head-is-not-passed-for-ever` changed `📏️decision/🟦️.ts` on live. Merged three ways into `mandatory-booking-is-kept` (new sum db5130ca…, before 8781055f…; no conflict; old text in `mandatory-booking-is-kept-before-far-head-2225`) and into the check stages of chain A, C on A and joint check 3.
- Joint check 3 now 64 files: also `old-tools-say-why` (ef7aa18c…) and `partitions-say-their-receipt` (c59734b3…, changed since joint check 2).
- Old red on live, new on the list: `📇️summary.test.ts` beside the hosts tests imports `hostsSummaryLineV1`, which does not exist (worker-readiness).

## 22:23: a late beat of the sync, by my own live type check

- About 22:20 one beat of the sync was 8 s old (watched every 3 s; the only one above 5 s since 21:52). The sync was not restarted; right after it 0.1 to 0.7 s.
- Very probable cause: `repo typecheck` on live (my check in the slot, from 22:14) found 5 generated outputs older than their inputs, started `run-many` for their owners, and that cloned a whole lane: 225,035 files in 119.56 s, because the lane `repo` had no valid pin. The beat fell into these two minutes. Two large type checks also ran beside each other; that is the weaker explanation.
- This breaks the rule "no clone of a whole folder on the hub". I had not known that this command can lead there. The second live check of the same kind is taken out of the line.
- First measured time of a whole lane copy as it is today: 119.56 s, 225,035 files, load about 60. The stage `snapshot-lanes-are-copied-in-portions` is what cures it.
- Light line back to two turns since 22:20.
- Type check of `interrupted-verification-is-recovered` against live: ended at 4,100 of 4,096 MB after 2 of 7 parts (no new error in these 128 files). Owed.

- `partitions-say-their-receipt` (c59734b3…, 5 files): OFFICIAL yes, 3 files, 12 cases, 22:22:05 (from worker-readiness). Types of one changed test file and a repeated would-promote are chained behind the light front.

## 22:28: live type check, the errors around the gate chain are old

- Live type check (22:14 to 22:26, 699.51 s, 32 files, 52 errors): all 38 errors of joint check 2 in these files are on live too (35 word for word, 2 with a longer type in the text, 1 more call of a function no stage touches).
- 26 further importing files are judged against live outside the slot (`TYPES7_ONLY` in `stage-types-7.sh`), with the texts of joint check 3 laid over.
- `a-held-class-holds-fleet-runs-too`: its 3 files without an error, types paid.

## 22:44: the light type check reads nothing from live any more

- Door: `🌎️hub` and `✏️s` have `node_modules` of their own with 613 of our packages; `own-packages.py` cured only the root. Mended in `own-packages.py`, `by_name.py`, `turn-mirror.py`, each with a test.
- Proof on the light front's 23 TypeScript files: 10,243 files loaded, 0 from live, 0 seen twice (before: 17,683, 4,069, 4,067); 12 errors in the copy, 13 on live, none new (before: 139 in the copy); peak 2,342 MB (before 3,875), 96 s (before 494 s, with importing files).
- 180 names "not found" were the compiler's own library files (`lib.….d.ts`, 90 for each build record); counted apart now, test 4 of 4. Second run of the proof started 22:44.
- Joint check 3: first in the slot by word of the main session, 102 files, only with a finished pool copy; not started at 22:44.

## 23:00

- `mcp-light-front-r2` (e2fea4f4…, 28 files): light type check exit 0 at 22:59:43 over 424 files; 0 from live, 0 seen twice, 0 not found; 126 errors in the copy, 127 on live, none new; peak 2,377 MB, 512 s.
- Counter-proof with two planted errors (`plant-type-errors.py`) follows directly; until then no verdict by word of the main session.
- "No-follow authorizer DATA directory required": the schema folders (22:06) were not enough. The authorizer also looks at the folder of every quoted relative `.json` path, even of an absent file. Mended in `turn-mirror.py` (22:59), `authorizer-sees-links.py` shows what is left. Proof on live's text queued (`schema-folders-proof-CHECK-ONLY-stage`).

## 23:03: joint check 3

- 103 files, 13 stages, started 22:48, 90 errors in 1,040 files, check itself 334.5 s; no stage has an error of its own. Types paid: mcp-light-front-r2 e2fea4f4…, no-large-folder 22c70574…, partitions c59734b3…, a-tree-is-verified 2de73fdb…, published-records 097e4044…, old-tools-say-why ef7aa18c…, store-writer-test d99e59fe….
- B (91c94caa…) breaks `🚨️policy/🧭️entrypoints/🧪️tests/🟦️.ts` lines 41 and 46 (`serve()` no longer answers true): the test has to come into the stage.
- Gate chain A, C, D: no error of their own; importing files as in joint check 2. Not yet shown on live: `sealed/promoter/capacity phased.test.ts` (6 errors, imports from ended-runs).
- Light check (7.0.2) against joint check (5.9.3): 25 of 27 errors seen in files where both report errors, the 2 missed in `expect(...).toBe/toEqual` lines; one more of that kind in a third file. Proposal: light check as the ordinary way, one joint check for every batch.
- `joint-errors.py <log> <sums> [earlier logs]` sorts the errors of a joint check by stage.

## 23:13

- Landed: `a-tree-is-verified-in-its-own-module` (2de73fdb…, 3 files) live 23:12:14 (main session).
- `no-large-folder-is-cloned-at-once` (22c70574…): OFFICIAL yes 21:52, types clean, would-promote exit 0 at 23:07:02 (copy 138 s, together 194 s, peak 672 MB). Before it lands: the older tests of stage-run, overlay refresh and change-sync on the stage and on live, and one real pool copy laid with its text (word of the main session). Being prepared.
- `partitions-say-their-receipt` (c59734b3…): only would-promote and the list of affected tests are missing.

## 23:52: one real pool copy with the text of no-large-folder

- `real-pool-copy.sh --seed 20261230`, 23:33 to 23:52, stage 22c70574…: complete. 263,280 files, 178,063 folders, 29,434 links in 1,122 s; 16,074 calls, none fell back to `cp`; longest single step 437 ms.
- Beside it: longest gap between small writes 0.94 s (0.14 s without the copy), oldest beat 2.1 s (0.9 s), load 42 on average, 70 at most.
- Free disk 34.03 GiB before, 32.05 lowest, 35.24 after (others wrote and cleared meanwhile).
- Sample against live: 500 files (sum, time, rights), 100 folders, 50 links: no fault. 9 folders have a new time because the older tree walk laid them, as today.
- For comparison, today's way: a whole lane of 225,035 files in 119.56 s, with a beat of 8 s (22:20).

## 31 December, 00:07

- Landed (main session): `store-writer-test-drives-its-time` 00:05:37, `old-tools-say-why` 00:05:39, `mcp-light-front-r2` (2740960b…) 00:06:04.
- Complete and handed over: `partitions-say-their-receipt`. Clearing of old copies: about 24 of 50 done, no visible gain (35.16 to 33.61 GiB free while others write).

## 31 December, 00:21: older tests of no-large-folder, side by side

19 files on the stage (OFFICIAL no, exit 1) and on live's text: 16 green on both; `🦀️cargo` (path of the test copy too long, 53 of 36 characters) and `overlay-mount-safety` (2 of 6) red with the same cases on both; `🔄️refresh` 9 of 9 on the stage, 8 of 9 on live. No new red. `🪣️stage-sweep` not run (banned on the hub).

## 31 December, 00:33

- Live: `partitions-say-their-receipt`, `hub-executes-nothing-for-others` (4e530a35…), `no-large-folder-is-cloned-at-once` (22c70574…).
- Slot: a second slot only for type checks in a finished pool copy (`hub-slot.py`, file `hub-slots/pool-slot`; test `hub-slot-pool-test.py`). In use since 00:31:34 beside a compile.
- By mistake I overwrote the existing `hub-slot-test.py` at 00:28; restored byte for byte from the last commit at 00:30 (no later change found in the session logs). It depends on time: with the program from before my change it failed 2 of 3 times under load.
- Joint check 4 never started; joint check 5 (73 files) replaces it.

## 31 December, 00:53: joint check 5

- 73 files, 8 stages, 00:31 to 00:52 in the slot for pool copies beside a compile; 101 errors in 842 files, check itself 521.64 s. No error of its own: A, C, B (cbd78d67…), D, `hub-executes-nothing-for-others` (live; the program said "30 files", so it is not shown that unchanged files were judged). `roles-say-their-memory` one (test, `start` missing).
- pool-0 and pool-1 are being laid anew since 00:53 with `lay-pool-copies.py`: outside the slot, gives way to every waiting copy.

## 31 December, 01:03

- The five fence tests on live's own text: exit 0, 28 cases passed, none failed (00:57:15 to 01:01:59, normal slot line); one case of `🧾️generation` did not run. `producer-knows-the-fence` owes nothing any more.
- Part 2 written: `snapshot-lanes-are-copied-in-portions` (12 files, a37075af…), then `an-idle-lane-is-taken-over` (10 files, 2836a745…); both change once more after my decisions.

### Joint check 6 and the reach of all waiting stages (31 Dec, 01:09 to 01:26)

- Joint check 6, official compiler: 01:09:32 to 01:22, 8 stages, 86 files, 522 files judged, the check itself 323 s. One own error, in `a-repair-does-not-wait-for-every-file` (test of `early-repair`, TS2769). 71 errors in 27 importing files: 20 files known from earlier logs, 7 files being compared with live's text.
- Old red found: `host-capacity/tests/service-held` asks `hold-and-wait` for names that live does not export either.
- `stage-reach.py` over all waiting stages: STOP native for part B (`resident/schema`, embedded, compared by content in `status/identity`), STOP worktree for `set-gate-3` (12 files of `change-group`, for the main session to decide). `a-repair`, `a-held-stage` and `roles-say` had the same native STOP and get or have new sums.
- Rule from this: `stage-reach.py <stage name>` comes first, before types and tests are spent.

### The copy lock stood still for 27 minutes (31 Dec, 01:35 to 02:02)

- Seen: three light turns "running" for 15 to 25 minutes, seven programs waiting at `copy.lock`; `copy-lock-watch.py` (new) showed one holder for the whole time.
- Cause: a list of test files with cut-off paths (last 120 characters). One began with `/`; `up()` in `turn-mirror.py` climbs with `dirname` until the path is empty, which never happens at `/`. Pure computing time, 11 minutes, no file laid.
- Ended at 02:02:18, after my word to the main session, whose agent owned the run. The refusal's copy then took 8 s, the repair stage's 32 s.
- Mended at 02:03: `parallel-stage-test.sh` refuses missing, cut-off or absolute paths before it takes a turn; `turn-mirror.py` checks them before the lock, and `up()` refuses an absolute path. Its own tests pass.
- Still open: the plan (6 to 41 s) is made while the lock is held; the successor `turn-mirror-all.py` is to make it before.
- Same check found a wrong name in the repair stage's run (`probe.test.ts` for `🔬️probe.test.ts`).
