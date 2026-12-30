# 🧭️ Brief for the child sessions, 30 December 2026, 05:00

Continues `brief-child-sessions-2026-12-27.md` (areas, owners, rules) and `brief-child-sessions-2026-12-28.md` (same folder). Read both, then the newest report in your own ticket. All their rules hold; this page says what is new.

## Aim

Raise the long-term productivity of the fleet as fast as possible, end to end. The user wants no idling and no questions back: a step that needs the user is written down under "needs the user" and you take the next item.

## Staffing

You are the Opus coordinator of one area. Agent tool: `model: "sonnet"`, `effort: "medium"` for medium and hard work; `model: "haiku"`, `effort: "medium"` for read-only search, audits and simple work. No Opus agents. At most three agents at once per session: the hub is the bottleneck.

## State at 04:55 (measured)

- **Remote execution:** 16 workers, 158 slots, 0 to 3 running, 93 queued. 13 of 16 are draining. Most of that is OUR drain marks (`marks.md` in RAISE-DEMAND…), not a wrong admission rule. A mark goes when its written reason is gone, with evidence; admission is not loosened.
- **Offload fallbacks (all time):** local-slot 57,941 (fleet idle 9,713), cheap 38,564, infrastructure 21,699, not-portable 11,096, deadline 4,447, path-mapped 4,187, unmapped-path 3,854, queue-timeout 2,974.
- **Native stage** fails on nearly every worker, mostly on half-arrived sources: `run-record` module `active`, `cargo-grant` module `peaks`, `readiness::unanswered`, `semio-framework-repo-cache-custody`, scene `lanes/records`. Check whether each is still missing on live before mending.
- **bun.lock** names `🖱️ui/🧱️elements/📍️PointPlot/📦️packages/🦀️rust`, which is no member (m07, m18: stage dependencies).
- **Disk:** m20 4.1 GiB free; m02, m03, m06, m07, m11, m15, m16, m18 below 24 GiB. Hub 27 GiB, below the store's 28 GiB floor.
- **Hub:** load 100 to 157, swap 25 of 26.6 GB, `fseventsd` 9.2 GB resident. Its restart needs the user's password.
- `repo remote-cache status` answers "Invalid remote-cache observation"; the cache itself answers. The notes suspect the installed native `repo`.

## Holds that stay (the user's switches; "act autonomously" does not lift them)

- Nobody publishes, approves, seals or installs a native binary. `holds.json` stays. No new healer and no new sync program.
- No jobs to g1-m14 (question 4 is with the user), g1-m01, m04, m05, m09, m13. Sync on g1-m12 stays off. m19 stays retired.
- No collect, rebaseline, resync or reset of a worker; no unpublished or set-aside file is deleted; held deletions stay held. Docker data on the hub stays.
- No `sudo`. No ending of processes you did not start, unless proven orphans of ours.
- No git command that changes anything. GitKraken's `git add` on the hub is the user's.
- Nothing that weakens a check, a sandbox, authentication or a memory guard.

## Landing

Only the main session lands ("Work fleet productivity optimization"). Send a stage when it is green, by `SendMessage`: name, measured effect, tests with exit codes (red on live, green on the stage), what was not run, order. Small stages.

## Items per area, by expected gain

1. **remote-cache-exec** (ticket RAISE-DEMAND-AND-SPEED-…): for each of our drain marks, read the machine's present state and say whether its reason is gone; run the owed trial jobs of `class.cargo`, `class.typecheck`, `class.test-file`; send me the list to open. Then the fallbacks `local-slot.fleet-idle`, `infrastructure`, `not-portable`, `unmapped-path`. Then the invalid observation: exact field, TypeScript or native.
2. **worker-readiness** (ticket EVERY-WORKER-READY-…): the native-stage causes and the lock above, per worker, so that every worker not held is ready; one blocker per cause; triage of `repo://blockers`.
3. **lean-builds** (ticket FIT-EVERY-BUILD-STEP-…): disk first (rebuildable areas only, through the collectors), m20 first, so that machines can be opened; then steps above 3 GB peak, typecheck of the library, largest compile units.
4. **change-sets** (ticket LOGICAL-CHANGE-SETS-…): a change set leaves a machine only whole and compiling. Why half sets still arrive (new files held back beside their importer); what works without a new native program; the rest prepared for the user's yes.
5. **fast-landings** (ticket FAST-LANDINGS-AND-TESTS): the HIGH points 6, 7, 8 of `after-0030.md` (a test run of zero files must not be green), then landings under 10 minutes off the hub.

## Report

`report-2026-12-30.md` in your ticket: done with numbers before and after, landed, open, needs the user. "Measured" and "inferred" apart; "not run" is a result. End your turn only when your list is empty or everything left needs the user or another session.
