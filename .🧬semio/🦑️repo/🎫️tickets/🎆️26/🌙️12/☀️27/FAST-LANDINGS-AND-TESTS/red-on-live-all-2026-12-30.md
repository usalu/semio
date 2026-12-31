# 🧾️ Test files red on live for older reasons: all sources, 30 December 2026

Read-only audit. No test, build or git command was run that changes anything; no source file was edited.

## Method and limits

- **Path prefix.** Paths are relative to the repo root. Where a row says `L/`, the prefix is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.
- **Logs read.** Every `🗑️generated` log of 29 and 30 December in `☀️27/FAST-LANDINGS-AND-TESTS` (204 files, scanned by mtime), the `🗑️generated` logs of `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS` and `LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE`, and the `rce-logs/on-m16` directory (65 files). `RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE` has no `🗑️generated` folder. Failing files were taken from the Bun summary lines `…: failed`. Case names come from `(fail)` lines where the log shows them.
- **Reports read.** `EVERY-WORKER-READY-AND-SELF-HEALING/red-on-live-2026-12-30.md` and `red-on-live-judged-2026-12-30.md`; `FAST-LANDINGS-AND-TESTS/report-2026-12-30.md`; the `report-2026-12-30.md` of RAISE-DEMAND, FIT-EVERY and LOGICAL-CHANGE; `☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/coordinator-day-2026-12-30.md` (grep for "red on live", "fail on live", "old reds").
- **Stages.** `~/.local/share/semio/*-stage/stage.json` (1,863 manifests). A stage "repairs" a file when a manifest path ends with the same last three path segments. This is a name match, not a reading of the stage's content. "LIVE" means the stage's `tree/` copy of that file has the same SHA-256 as the live file. "not live" means it differs, so the stage has not landed or landed in another form. Names like `🟦️.ts` repeat across folders, so matches on them are weak.
- **Times.** "Live mtime" is the file's modification time in `/Users/ueli/Documents/semio`. It shows whether live's text changed after the red runs.
- **Not done.** For most rows in Table B, the failing case names and error lines were not extracted; the logs were counted, not read one by one. Classification there is "unknown". Where a row says "guess", it is my reading of a stage title or of a single line.

## Table A: files with evidence read in the logs or reports (sorted by logs)

| # | Test file (relative to repo root) | Logs (last seen) | Failing cases | Error (one line) | Live mtime | Stage that repairs it | Class |
|---|---|---|---|---|---|---|---|
| 1 | `L⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer/🔁️reuse/🟦️.ts` | 5 (06:10, 09:07, 12:20, 15:37, 15:44 on 30 Dec) | "neutral dependency Source owner Store command reuse" (15.8 s); "(unnamed)" | "Closed declared execution conditions required" (report) | 20 Dec 13:18, unchanged | `producer-knows-the-fence-stage`: report says it repairs this file (8 files); not verified against live for this file | fault in code (guess: refusal hides a read-only cleanup; from the report) |
| 2 | `L🔬️test-file/🎯️affected/🧪️tests/🟦️.ts` | 3 (09:07, 09:34, 12:01 on 30 Dec) | "changed directory members count each canonical case once…" (34 s); "repo test-file --affected --dry-run on the real checkout…" (26.7 s); "an empty affected selection…"; "executing an empty affected directory…"; "the catalogue declares --affected…" (0.55 ms) | exit 2 inside the test on live too (report); "changed directory members" fails on live by its value (report) | 30 Dec 12:50 (changed after the red runs) | `empty-runs-are-red-stage`, LIVE since 12:50 | old test for the two laws that demanded exit 0 (report); the other reds unknown |
| 3 | `L🔬️test-file/🧪️tests/🕳️nothing-ran/📮️answers.test.ts` | 2 (06:10, 09:34 on 30 Dec) | "a word that names no test does not end with exit 0" (60 s, stopped by limit); "exit 0 without any row is no pass"; "exit 0 with a passed row for another file is no pass"; "a file that does not load is a red with a name" | exit 0 where exit 4 is wanted | 30 Dec 12:49 (changed after the red runs) | `empty-runs-are-red-stage`, LIVE since 12:50 | fault in code (exit 0 without a verdict) |
| 4 | `L🌐️remote-execution/🧪️tests/🏷️refusal-cause/🗣️sentence.test.ts` | 2 (06:10, 15:44 on 30 Dec) | "the sentence about a machine that refused a gate job names the cause it gave" (1.5 ms) | not captured beyond `failed` | 30 Dec 17:09 | `refusal-names-its-cause-stage`, LIVE since 17:10 | fault in code (feature missing when red; now landed) |
| 5 | `L🌐️remote-execution/🧪️tests/📮️withheld/📣️optional.test.ts` | 1 (06:10 on 30 Dec) | "a report that names what withholds the machine is accepted" (2.5 ms); "the causes of a report are named among the optional fields" (35.7 ms) | not captured beyond `failed` | not checked | `workers-name-what-withholds-stage`, LIVE since 17:52 | fault in code (feature missing when red; now landed) |
| 6 | `L⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🧪️tests/🟦️.ts` | 2 (09:07, 15:44 on 30 Dec) | not captured | "refuses the fence" (report: a second copy of the rule) | 30 Dec 18:25 (changed today) | `producer-knows-the-fence-stage`, LIVE by hash | fault in code (second copy of the rule, report) |
| 7 | `L🌡️host-capacity/🧪️tests/🪨️lane-store-closure/🟦️.ts` | 3 (11:47, 12:02, 12:02 on 29 Dec) | "the real disk recovery never reaches the snapshot capture, the test-file runner, the typecheck or vitest" (19.4 s) | not captured | 20 Dec 13:23 | none found | unknown (guess: runs of 19–120 s at hub load; same log has 120 s limits) |
| 8 | `L📸️snapshot/⏩️advance/🧪️tests/📡️feed.test.ts` | 3 (11:47, 12:02, 12:02 on 29 Dec) | "feed roster changes add and remove Cargo and dependency owner roots" (1.7 s); file mapping is a guess from the test name | not captured | 20 Dec 08:31 | `capture-looks-itself-stage` (not live) | unknown |
| 9 | `L📸️snapshot/⏩️advance/🧪️tests/empty-directories.test.ts` | 3 (11:47, 12:02, 12:02 on 29 Dec) | "a renamed or deleted folder leaves neither the persistent snapshot nor the lane root, whatever the journal names" (2.0 s); file mapping is a guess | not captured | 20 Dec 08:31 | none found | unknown |
| 10 | `L🔬️typecheck/🧪️tests/🟦️.ts` | 3 (07:25 29 Dec; 08:34, 09:01 30 Dec) | not captured | not captured | 28 Dec 22:21 | none found (`land-stop-stage` matched by name only) | unknown (guess: type check over the 900 MB budget on the hub) |
| 11 | `L🏛️sealed/🧪️tests/🧺️shared-generation/🟦️.ts` | 3 (03:57, 04:05, 06:25 on 29 Dec) | not captured | not captured | 21 Dec 14:46 | `publishing-holds-a-broken-file-stage` (not live) | unknown |
| 12 | `L🏛️sealed/🚦️trampoline/🧪️tests/` `refresh-idle.test.ts`, `host-start-refresh.test.ts`, `scheduler-controls.test.ts`; `📦️dependency-origin/🟦️.test.ts`; `L🏛️sealed/🚦️trampoline/🛟️fallback/🧪️tests/🟦️.ts`; `L🏛️sealed/🧪️tests/🛟️fallback/🟦️.ts` | 2 each (hub-never-3 07:15, hub-live-reds 07:47 on 29 Dec) | not captured | not captured; coordinator (30 Dec 10:56): trampoline 33 cases, 3 red, all also red on live | 20–22 Dec | `start-code-tests-say-what-holds-stage` (not live) | unknown |
| 13 | `L🏛️sealed/🪪️pin-scope/🧪️tests/🟦️.ts`; `L🏛️sealed/🧪️tests/🔭️named-exports/🟦️.ts` | 2 each (07:15, 07:47 on 29 Dec) | not captured | not captured | 20 Dec; 22 Dec | `start-code-tests-say-what-holds-stage`; `sealed-faults-stage` (not live) | unknown |
| 14 | `L🌐️remote-execution/🧪️tests/🧮️need-placement/🟦️.ts`; `L🌐️remote-execution/🧪️tests/🧿️refusal-facts/🟦️.ts` | 2 each (06:43 and 08:44 on 29 Dec) | not captured | not captured | 29 Dec 13:18 | `tests-know-the-floor-stage`, LIVE | old test (guess: the stage makes the tests read the floor from the policy) |
| 15 | `L🌐️remote-execution/🧪️tests/🎟️lease/🟦️.ts` | 2 (06:43, 08:44 on 29 Dec) | not captured | not captured | 30 Dec 17:51 | `placement-reads-the-lease-stage`, `load-report-room-stage` (not live) | unknown |
| 16 | `L📸️snapshot/⏩️advance/🧪️tests/🟦️.ts` | 2 (09:13, 09:45 on 29 Dec) | not captured | not captured | 20 Dec 08:31 | `queue-waits-for-a-living-capture-stage` (not live) | unknown |
| 17 | `L🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts` | 2 (01:06, 01:54 on 29 Dec) | not captured | not captured | 30 Dec 15:13 | none verified | unknown |
| 18 | `L🚉️land/🎭️stage-run/🛰️fleet/🧪️tests/🟦️.ts` | 2 (03:32, 06:04 on 29 Dec) | not captured | not captured | 30 Dec 12:50 | `held-back-counts-rounds-stage` (LIVE, name match) | unknown |
| 19 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🌿️git/🧪️tests/🔕️silent-monitor/🟦️.ts` | 1 (30 Dec 11:43, `git-red-first`) | "a daemon that answers is heard, one that is silent, too talkative or absent is not, and a cancelled question ends at once" (3.95 ms); "against the real file system monitor daemon of git…" (281 ms) | the installed program asks git for all paths of the history with a 10 s limit (report) | not checked | `git-asks-no-monitor-stage`, LIVE 12:49 | fault in code (load-sensitive, report) |
| 20 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧲️adopt/🧪️tests/🟦️.ts`; `…/🔀️merge/🧪️tests/🟦️.ts`; `…/🔁️replica/🧪️tests/🌿️git.ts` | 2, 1, 1 (12:55 on 30 Dec, `off-git.log`) | not captured | not captured | 21 Dec 20:39 | `tests-off-git-stage` (not live, name match) | unknown (guess: a test's git child reaches the real repo) |
| 21 | `L🧹️cache-gc/🛌️idle/🧪️tests/🗜️images.test.ts` | 1 (14:11 on 30 Dec) | not captured | not captured | not checked | `old-images-test-goes-stage` (deletes it; "live gives image space back") | old test (guess from stage title) |
| 22 | `L🏡️resident/🧪️tests/🛡️consent-service/🟦️.ts` | 1 (04:22 on 29 Dec) | not captured | not captured | 20 Dec 13:28 | `resident-tests-own-environment-stage` (not live) | environment (guess: stage title says the tests use their own environment) |
| 23 | `L🌡️host-capacity/🧪️tests/🛡️warden-hold/🟦️.ts` | 1 (11:02 on 30 Dec) | not captured | not captured | not checked | none found | unknown |
| 24 | `L🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts` | 1 (06:43 on 29 Dec) | not captured | not captured | 29 Dec 06:41 | `standing-test-types-stage` (not live, name match) | unknown |
| 25 | `L🌐️remote-execution/🛰️sidecar/🧪️tests/🧮️closure/🟦️.ts` | 1 (16:32 on 30 Dec, rce `queue-lines-are-no-other-result-stage`) | "a watch with memory hashes only what moved: the digest equals the one of a watch without memory, a stamped record is believed, a changed file is read again" (0.70 ms) | `failed (pass)` label in the log; stage run, live not shown | not checked | none found | unknown |
| 26 | `L⚙️operations/🧪️tests/🗜️runtime/🟦️.ts` | 1 (01:18 on 29 Dec) | not captured | not captured | 24 Dec 04:37 | none found | unknown |
| 27 | `L🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts` | 1 (01:26 on 29 Dec) | not captured | not captured | 29 Dec 01:23 | `kernel-guard-stage` (LIVE, name match); `mesh-41-*` (not live) | unknown |
| 28 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/…/🧪️tests/🧩️component/instance-node-props.test.ts`; `…/🌲️raycast/🟦️.test.ts`; `…/🎨️gltf-material/🟦️.test.ts`; `…/🎞️rig/🧪️tests/🎭️stage/morph-strokes.test.ts` | 1 each (18:03 on 30 Dec, `instances-tests.log`) | not captured | not captured | not checked | `m10-code-10-stage` (LIVE, name match, weak) | unknown; outside `repo` (os renderer), not verified as red on live |

### Named in the reports but without a log line

| Source | Test file | Logs | Failing case / error | Live mtime | Repair | Class |
|---|---|---|---|---|---|---|
| RAISE-DEMAND report, 6u | `L🌐️remote-execution/🧪️tests/🤝️eligible` (the 507 test) | 1 (report, 30 Dec) | expects the word "full", which the message no longer has; uses a made-up store without an address | not checked | none; test-only change | old test (report: program right) |
| RAISE-DEMAND report, 6u | `L🌐️remote-execution/🧪️tests/🔐️write-denied` (401 and 403) | 1 (report, 30 Dec) | the test's store answers 404 for `/v1/leases`; the program does not remember the refusal (`writeDeniedMemoMilliseconds` exists nowhere) | not checked | none | fault in code and test (report) |
| FIT-EVERY report, 06:27 | `L🧹️cache-gc/🧪️tests/🟦️.ts` | 1 (report, 30 Dec) | 8 of 34 red in sandbox, with live's text too; not collected: old `chromium` tool folder | not checked | `lost-work-never-expires-stage` (coordinator 06:22; live status not checked) | unknown (report: "not known") |
| FIT-EVERY report | `🪣️stage-sweep/🧪️tests` | 1 (report, 30 Dec) | 1 of 36 red; the sandbox forbids `mount` | not checked | none | environment (sandbox), per report |
| Coordinator, 10:24 | remote-only requires every selected remote receipt to be verified (file not named) | 1 (coordinator, 30 Dec) | red on live | not checked | `stopped-runs-teach-their-peak-stage` (not live) | unknown |
| EVERY-WORKER doc, 30 Dec 16:22 | `L🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts` | 1 (doc) | "build resident roots authenticate growth and release all bookings" (expect toBe); "root owner observations use the real tree unless explicitly injected" (numbers expected) | 26 Dec 21:15 | `a-service-grant-names-its-standing-stage` (not live); `gate-chain-and-mark-union` (test only) | unknown |
| EVERY-WORKER doc | `L🌡️host-capacity/🧪️tests/⏲️service-held/🟦️.ts` | 1 (doc) | file does not load: asks for names live does not have yet | not found at this path | none | unknown (waits for "item d" per doc) |
| EVERY-WORKER doc (judged) | `L🌡️host-capacity/🧪️tests/⚖️fair-admission/🟦️.ts` | 1 (doc) | "after 301000 ms"; "no smaller run and no growth of a running grant is admitted ahead of an aged head…" | not found at this path | `three-gate-tests-follow-their-contract-stage` (not live) | old test (judged: contract of 23 Dec says the opposite) |
| EVERY-WORKER doc (judged) | `L🌡️host-capacity/🧪️tests/🌊️growth-starvation/🟦️.test.ts` | 1 (doc) | "a patient head reserves its memory…" and "growth-large" (2 cases) | not found at this path | `three-gate-tests-follow-their-contract-stage` (not live) | old test (judged) |
| EVERY-WORKER doc (judged) | `L🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🚪️gate/🟦️.ts` | 1 (doc) | "two running grants that both wait for the growth of their work…" | not found at this path | none | old test, no deadlock (judged: simulated machine keeps 12,000 MB) |
| EVERY-WORKER doc (judged) | `L🌡️host-capacity/🧪️tests/🎈️unadmitted-charge/🟦️.ts` | 1 (doc) | 3 cases: "the shipped policy is the policy of the language-agnostic cases"; "every case is charged as the hand-written answer…"; a third on failed measurement | not found at this path | `a-failed-measurement-counts-in-full-stage` (not live) | fault in code (judged: rule `memory.idle.adoptedAfterMilliseconds` = 30 s missing on live) |
| EVERY-WORKER doc | `L🌡️host-capacity/🧪️tests/🌤️followup.test.ts` | 1 (doc) | "e2e run, envelope declared" | not found at this path | none | unknown |
| EVERY-WORKER doc | `L🌡️host-capacity/🧪️tests/🎟️lane-loan/🌱️growth.test.ts` | 1 (doc) | "idle host: the growth of the only grant is admitted by the lane loan" | not found at this path | none (`m08-bring-framework-process-stage`, unsent work, by name) | unknown |
| EVERY-WORKER doc | `L🌡️host-capacity/🧪️tests/🎟️lane-loan/🟦️.test.ts` | 1 (doc) | "the borrower is traced as a lane loan and its spare is available - floor - charge" | not found at this path | none | unknown |

## Table B: all other test files in the logs (generated, sorted by logs)

Columns: path, logs, last seen (30 Dec or 29 Dec), live mtime, repair candidates from stage names (the name match above), class. The class is "unknown (not read)" because the cases and errors were not extracted for these rows.

| # | Test file (under `repo` build tree) | Logs | Last seen | Live file mtime | Repair candidates (non-CHECK stages) | Class |
|---|---|---|---|---|---|---|
| 1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer/🔁️reuse/🟦️.ts` | 5 | 12-30 15:44 | 12-20 13:18 | none found | unknown (not read) |
| 2 | `…/build/🏛️sealed/🧪️tests/🧺️shared-generation/🟦️.ts` | 3 | 12-29 06:25 | 12-21 14:46 | publishing-holds-a-broken-file-stage (not live) | unknown (not read) |
| 3 | `…/build/📸️snapshot/⏩️advance/🧪️tests/empty-directories.test.ts` | 3 | 12-29 12:02 | 12-20 08:31 | none found | unknown (not read) |
| 4 | `…/build/🌡️host-capacity/🧪️tests/🪨️lane-store-closure/🟦️.ts` | 3 | 12-29 12:02 | 12-20 13:23 | none found | unknown (not read) |
| 5 | `…/build/📸️snapshot/⏩️advance/🧪️tests/📡️feed.test.ts` | 3 | 12-29 12:02 | 12-20 08:31 | capture-looks-itself-stage (not live) | unknown (not read) |
| 6 | `…/build/🔬️typecheck/🧪️tests/🟦️.ts` | 3 | 12-30 09:01 | 12-28 22:21 | futile-refresh-is-not-asked-stage (not live), land-stop-stage (LIVE), m08-bring-repo-library-stage (not live) | unknown (not read) |
| 7 | `…/build/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts` | 3 | 12-30 12:01 | 12-30 12:50 | image-need-control-stage (not live), old-reds-fast-landings-stage (not live), ready-true-cause-lower-stage (not live) | unknown (not read) |
| 8 | `…/build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts` | 2 | 12-29 01:54 | 12-30 15:13 | cargo-jobs-publish-nothing-stage (not live), gate-submitted-stage (not live), implementation-digest-1-stage (not live) | unknown (not read) |
| 9 | `…/build/🚉️land/🎭️stage-run/🛰️fleet/🧪️tests/🟦️.ts` | 2 | 12-29 06:04 | 12-30 12:50 | blob-test-stage (not live), cache-client-tests-wait-for-the-count-stage (not live), held-back-counts-rounds-stage (LIVE) | unknown (not read) |
| 10 | `…/build/🏛️sealed/🧪️tests/🚫️copy-publication/🟦️.ts` | 2 | 12-29 06:36 | 12-29 08:40 | none found | unknown (not read) |
| 11 | `…/build/🏛️sealed/🪪️pin-scope/🧪️tests/🟦️.ts` | 2 | 12-29 07:47 | 12-20 13:10 | start-code-tests-say-what-holds-stage (not live) | unknown (not read) |
| 12 | `…/build/🏛️sealed/🧪️tests/🔭️named-exports/🟦️.ts` | 2 | 12-29 07:47 | 12-22 05:45 | sealed-faults-stage (not live) | unknown (not read) |
| 13 | `…/build/🏛️sealed/🚦️trampoline/🧪️tests/refresh-idle.test.ts` | 2 | 12-29 07:47 | 12-22 05:45 | none found | unknown (not read) |
| 14 | `…/build/🏛️sealed/🚦️trampoline/🧪️tests/host-start-refresh.test.ts` | 2 | 12-29 07:47 | 12-20 13:29 | start-code-tests-say-what-holds-stage (not live) | unknown (not read) |
| 15 | `…/build/🏛️sealed/🚦️trampoline/🛟️fallback/🧪️tests/🟦️.ts` | 2 | 12-29 07:47 | 12-22 05:45 | start-code-tests-say-what-holds-stage (not live) | unknown (not read) |
| 16 | `…/build/🏛️sealed/🚦️trampoline/🧪️tests/📦️dependency-origin/🟦️.test.ts` | 2 | 12-29 07:47 | 12-21 20:10 | start-code-tests-say-what-holds-stage (not live) | unknown (not read) |
| 17 | `…/build/🏛️sealed/🧪️tests/🛟️fallback/🟦️.ts` | 2 | 12-29 07:47 | 12-20 13:10 | start-code-tests-say-what-holds-stage (not live) | unknown (not read) |
| 18 | `…/build/🏛️sealed/🚦️trampoline/🧪️tests/scheduler-controls.test.ts` | 2 | 12-29 07:47 | 12-21 13:18 | none found | unknown (not read) |
| 19 | `…/build/🏛️sealed/🧪️tests/🚦️trampoline/part-1.test.ts` | 2 | 12-29 08:24 | ? | none found | unknown (not read) |
| 20 | `…/build/🏛️sealed/🧪️tests/🚦️trampoline/part-7.test.ts` | 2 | 12-29 08:24 | ? | none found | unknown (not read) |
| 21 | `…/build/🌐️remote-execution/🧪️tests/🧮️need-placement/🟦️.ts` | 2 | 12-29 08:44 | 12-29 13:18 | tests-know-the-floor-stage (LIVE) | unknown (not read) |
| 22 | `…/build/🌐️remote-execution/🧪️tests/🎟️lease/🟦️.ts` | 2 | 12-29 08:44 | 12-30 17:51 | live-reds-remote-stage (not live), load-report-room-stage (not live), placement-reads-the-lease-stage (not live) | unknown (not read) |
| 23 | `…/build/🌐️remote-execution/🧪️tests/🧿️refusal-facts/🟦️.ts` | 2 | 12-29 08:44 | 12-29 13:18 | tests-know-the-floor-stage (LIVE) | unknown (not read) |
| 24 | `…/build/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts` | 2 | 12-29 09:45 | 12-20 08:31 | m08-bring-repo-library-stage (not live), queue-waits-for-a-living-capture-stage (not live) | unknown (not read) |
| 25 | `…/build/🔬️test-file/🧪️tests/🕳️nothing-ran/📮️answers.test.ts` | 2 | 12-30 09:34 | 12-30 12:49 | none found | unknown (not read) |
| 26 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧲️adopt/🧪️tests/🟦️.ts` | 2 | 12-30 12:55 | 12-21 20:39 | tests-off-git-stage (not live) | unknown (not read) |
| 27 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer/📦️complete/🟦️.ts` | 2 | 12-30 15:37 | 12-20 13:18 | none found | unknown (not read) |
| 28 | `…/build/🌐️remote-execution/🧪️tests/🏷️refusal-cause/🗣️sentence.test.ts` | 2 | 12-30 15:44 | 12-30 17:09 | refusal-names-its-cause-stage (LIVE) | unknown (not read) |
| 29 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🧪️tests/🟦️.ts` | 2 | 12-30 15:44 | 12-30 18:25 | producer-knows-the-fence-stage (LIVE) | unknown (not read) |
| 30 | `…/build/🚉️land/🪟️overlay/🧪️tests/🔁️kept-binding/🟦️.ts` | 1 | 12-29 00:05 | ? | overlay-refresh-by-change-stage (not live) | unknown (not read) |
| 31 | `…/build/🚉️land/🎭️stage-run/🎰️pool/🧪️tests/🟦️.ts` | 1 | 12-29 00:05 | 12-27 11:19 | image-need-control-stage (LIVE), overlay-record-stage (LIVE), ready-true-cause-lower-stage (LIVE) | unknown (not read) |
| 32 | `…/build/⚙️operations/🧪️tests/🗜️runtime/🟦️.ts` | 1 | 12-29 01:18 | 12-24 04:37 | none found | unknown (not read) |
| 33 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts` | 1 | 12-29 01:26 | 12-29 01:23 | kernel-guard-stage (LIVE), mesh-41-2-stage (not live), mesh-41-joined-stage (not live) | unknown (not read) |
| 34 | `…/build/🌡️host-capacity/🧪️tests/🪆️nested/🟦️.ts` | 1 | 12-29 03:41 | 12-29 13:18 | capacity-neighbour-tests-stage (LIVE) | unknown (not read) |
| 35 | `…/build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts` | 1 | 12-29 03:41 | 12-29 13:18 | capacity-neighbour-tests-stage (LIVE) | unknown (not read) |
| 36 | `…/build/🌡️host-capacity/🧪️tests/🛑️cancellation/🟦️.ts` | 1 | 12-29 03:41 | 12-29 13:18 | none found | unknown (not read) |
| 37 | `…/build/🏡️resident/🧪️tests/🛡️consent-service/🟦️.ts` | 1 | 12-29 04:22 | 12-20 13:28 | resident-tests-own-environment-stage (not live) | unknown (not read) |
| 38 | `…/build/🏛️sealed/🧪️tests/🗂️store/🟦️.ts` | 1 | 12-29 06:25 | 12-22 05:45 | lost-work-repo-stage (not live), m01-bring-repo-library-stage (not live) | unknown (not read) |
| 39 | `…/build/🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts` | 1 | 12-29 06:43 | 12-29 06:41 | cache-guards-ten-stage (not live), implementation-digest-1-stage (not live), m08-bring-repo-library-stage (not live) | unknown (not read) |
| 40 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🟦️.ts` | 1 | 12-29 07:25 | 12-20 13:46 | none found | unknown (not read) |
| 41 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/📖️registry/🟦️.ts` | 1 | 12-29 07:25 | 12-20 13:03 | contract-facts-stage (not live) | unknown (not read) |
| 42 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts` | 1 | 12-29 07:25 | 12-20 13:03 | m02-bring-framework-stage (not live) | unknown (not read) |
| 43 | `…/build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts` | 1 | 12-29 07:25 | 12-28 22:21 | gate-submitted-stage (LIVE), landings-day-stage (LIVE), stopped-runs-teach-their-peak-stage (not live) | unknown (not read) |
| 44 | `…/build/📸️snapshot/⏳️queue-wait/🧪️tests/🟦️.ts` | 1 | 12-29 08:48 | ? | queue-waits-for-a-living-capture-stage (not live) | unknown (not read) |
| 45 | `…/build/📸️snapshot/🧾️resume/🧪️tests/🟦️.ts` | 1 | 12-29 09:13 | ? | capture-survives-a-kill-stage (not live) | unknown (not read) |
| 46 | `…/build/📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 08:31 | none found | unknown (not read) |
| 47 | `…/build/📸️snapshot/🚫️stale-verdict/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 08:31 | none found | unknown (not read) |
| 48 | `…/build/📸️snapshot/🎯️source/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 08:31 | queue-waits-for-a-living-capture-stage (not live) | unknown (not read) |
| 49 | `…/build/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 08:31 | none found | unknown (not read) |
| 50 | `…/build/📸️snapshot/🧪️tests/🌐️remote-door.test.ts` | 1 | 12-29 11:47 | 12-20 12:36 | none found | unknown (not read) |
| 51 | `…/build/📸️snapshot/📌️read/🔗️bound-generation/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 07:52 | none found | unknown (not read) |
| 52 | `…/build/📸️snapshot/🕸️graph-identity/🧪️tests/🟦️.ts` | 1 | 12-29 11:47 | 12-20 08:31 | none found | unknown (not read) |
| 53 | `…/build/📸️snapshot/⏩️advance/🧪️tests/batch-acquire.test.ts` | 1 | 12-29 11:47 | 12-20 08:31 | none found | unknown (not read) |
| 54 | `…/build/📸️snapshot/📡️feed/🧪️tests/🟦️.test.ts` | 1 | 12-29 11:47 | 12-21 20:39 | none found | unknown (not read) |
| 55 | `…/build/🏡️resident/🧪️tests/📉️event-loss/🟦️.ts` | 1 | 12-29 13:15 | ? | none found | unknown (not read) |
| 56 | `…/build/🌐️remote-execution/🧪️tests/📮️withheld/📣️optional.test.ts` | 1 | 12-30 06:10 | 12-30 17:51 | workers-name-what-withholds-stage (LIVE) | unknown (not read) |
| 57 | `…/build/🚉️land/🏷️checkout/🧪️tests/🟦️.ts` | 1 | 12-30 08:11 | 12-20 08:16 | land-overlays-one-by-one-stage (not live) | unknown (not read) |
| 58 | `…/build/🌡️host-capacity/🧪️tests/🛡️warden-hold/🟦️.ts` | 1 | 12-30 11:02 | ? | none found | unknown (not read) |
| 59 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🌿️git/🧪️tests/🔕️silent-monitor/🟦️.ts` | 1 | 12-30 11:43 | 12-30 12:48 | git-asks-no-monitor-stage (LIVE) | unknown (not read) |
| 60 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔀️merge/🧪️tests/🟦️.ts` | 1 | 12-30 12:55 | 12-21 20:39 | tests-off-git-stage (not live) | unknown (not read) |
| 61 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🌿️git.ts` | 1 | 12-30 12:55 | 12-21 20:39 | tests-off-git-stage (not live) | unknown (not read) |
| 62 | `…/build/🧹️cache-gc/🛌️idle/🧪️tests/🗜️images.test.ts` | 1 | 12-30 14:11 | 12-30 05:08 | m03-bring-repo-library-stage (LIVE), old-images-test-goes-stage | unknown (not read) |
| 63 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer/📋️ready/🟦️.ts` | 1 | 12-30 15:37 | 12-20 13:18 | none found | unknown (not read) |
| 64 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🟦️.ts` | 1 | 12-30 16:33 | 12-20 13:17 | none found | unknown (not read) |
| 65 | `…/build/🏛️sealed/🧪️tests/🚪️sealed-door/🟦️.ts` | 1 | 12-30 16:33 | ? | start-door-test-in-seven-stage (not live) | unknown (not read) |
| 66 | `…/build/🏛️sealed/🧪️tests/⏳️busy-install/🟦️.ts` | 1 | 12-30 16:33 | ? | start-door-test-in-seven-stage (not live) | unknown (not read) |
| 67 | `…/build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts` | 1 | 12-30 16:33 | 12-30 11:45 | explicit-renewal-is-exact-stage (LIVE), m01-bring-repo-library-stage (not live), publishing-holds-a-broken-file-stage (not live) | unknown (not read) |
| 68 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/instance-node-props.test.ts` | 1 | 12-30 18:03 | 12-20 07:54 | none found | unknown (not read) |
| 69 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🌲️raycast/🟦️.test.ts` | 1 | 12-30 18:03 | 12-30 08:12 | none found | unknown (not read) |
| 70 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🎨️gltf-material/🟦️.test.ts` | 1 | 12-30 18:03 | 12-30 09:20 | none found | unknown (not read) |
| 71 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/🎭️stage/morph-strokes.test.ts` | 1 | 12-30 18:03 | 12-30 10:34 | m10-code-10-stage (LIVE) | unknown (not read) |


## Added 31 December, 00:25: to the front of the landing of old reds

| Test | Red | Seen | What is known |
|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/overlay-mount-safety.test.ts` | 2 of 6, on live and on a stage alike | 31 Dec 00:12 to 00:20, light copy, load 40 to 70 | lines 82 and 121: the dry run of `fleet collect` overlays returns nothing instead of the aged folders; the first case ends after 2,000 ms, which looks like a time limit, not proven. It guards against removing mounted or used overlays, so it goes first (main session). |
| `…/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/🟦️.ts` | 1 of 7 in a light copy | same run | the copy's path has 53 characters, 36 are allowed; environment, not a red of live |
| `…/🏗️build/🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts` | whole file | 30 Dec, worker-readiness | imports `hostsSummaryLineV1`, which does not exist |
