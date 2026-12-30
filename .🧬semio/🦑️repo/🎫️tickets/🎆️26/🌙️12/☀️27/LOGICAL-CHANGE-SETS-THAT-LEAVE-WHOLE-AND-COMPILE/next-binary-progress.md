# 🧭️ Next replica daemon binary: progress

Stage: `~/.local/share/semio/next-binary-stage` (from `held-base-stage`, 20 bases, none moved on 28 December 19:50). Candidate folder: `~/.local/share/semio/candidate-2/`.

| Item | State | Command | Exit |
|---|---|---|---|
| 0 build path: held-base-stage compiles; scenarios 263 passed 1 failed 11 ignored, throughput 1 failed (329 events/s), daemon 73 passed; control pending | done | `next-binary-item0.sh` | 101 |
| 1 content rule within the grace (puts without a base were already in held-base) | written, not compiled; Python oracle 434 vectors 0 mismatches (incl. item 2 vectors) | `python3 -I 🎣️tiers/🧪️tests/🐍️.py` | 0 |
| 2 starvation by order | written, not compiled | | |
| 3 read before send (receive first, 2 s slices, follow between, files sent count as progress) | written, not compiled | | |
| 4 journal index kept between passes, tail only, bound 2,000,000 events, `index`/`judge` ms in `activity.json` stages | written, not compiled | | |

Note 20:2x: items 1 to 4 written in `next-binary-stage`; the build check of `held-base-stage` (job `next-binary-item0.sh`) waits for a hub slot since 19:55.

Coordinator, during item0: frozen until the user decides: `🧯️delete-breaker/🗑️ledger` and `🗜️compaction`; no `._*` file is deleted. Nothing of them is in the stage.

## To add from another session, only after its "green"

`native-readers-yield-stage` (remote-cache-exec): `repo remote-cache status` and the sections `cas` and `fleet` of `repo fleet status` survive the next schema change. Any build from today's live text already cures the present failure. Not taken yet: its Cargo check was still running on 28 December, 20:40. Join it last, as its own step, and run its tests again on the joined text.

21:30: the run of `next-binary-stage` (`next-binary-test.sh`: Rust, then TypeScript vectors, then type check) waits in the hub queue since 20:40; no compile result for items 1 to 4 yet. The control run of the failing engine tests is not queued.

Disk booking in native `repo cargo` (lean-builds, 28 December, 22:00): asked to write the Rust part themselves as a stage of its own. Depends on `local-builds-book-disk-stage` (TypeScript, aimed at 06:30), whose schema and cases must be live before the build. Join order: file sync items, `native-readers-yield-stage`, disk booking. If it breaks the join it goes into the binary after this one.

For the user's page, from lean-builds: while the disk rule only warns, no build is refused by it. What differs: (1) a build waits up to 30 minutes for the builds before it, only when their booked space and its own do not fit together; it says so and can be cancelled. (2) When space looks short it prints a warning; finding out what can be freed takes up to 5 s, only then. (3) While running it measures the free space every 5 s and keeps a small file in the capacity folder. Today's refusals stay as they are.
22:2x: first run of `next-binary-stage` ended 101 on one compile error in a new test of engine-history (`to_value` for `to_line`), fixed. Second run queued; it compiles first and waits in its slot for a fix.

Receiver order (worker-readiness, 28 December, 22:32): on g1-m08 the 22:20 window was written in the wrong order: `🦀️rust-change/🧭️ownership/🟦️.ts` (published 22:21:24) before `⏯️steps/🟦️.ts` (22:21:15), which it imports; its readiness loop crashes on that, 562 files were waiting. For item 3 or the next binary: what waits is applied in the order of publication, new files before files that existed, and a marked set only as a whole. Check what live's source does with a backlog of this size.
23:08, coordinator's finer `no-base` rule (similarity to head and up to 25 journal versions, limit `nearBasisPoints` 8000): written, not compiled, Python oracle 455 vectors 0 mismatches. Runs on the loop's thread (the verdict orders the fold); cost per put not measured yet (a timing test prints it). The TypeScript twin sees only the 6 versions of its history. OPEN DECISION: by this rule the `flow-grant` put of 22:30 is TAKEN (similarity 0.90 to the head, 29 of 103 head lines lost); `nearBasisPoints` 10001 holds it.
Limit for the user's page: a put that names the head as its base but carries older text is applied by every base rule (the two `flow-grant` test files of 22:31 and 22:33).

`Fleet::tick` blocking (read only): `Replica::missing_shared_rows` does one `BTreeMap` lookup in `files` per manifest row; keys are long paths with long common prefixes, so memcmp dominates. Not a linear search. `ManifestDigest::of` calls it right after it has put every live file into its `HashMap` `terms`: asking that map first and `files` only for the rows it lacks leaves one hash and one compare per row. About 10 lines in `⚙️engine` and `🩺️report` plus a test; nothing to keep between rounds. No item of the candidate touches it. Not built.
23:2x, the coordinator's FINAL rule for item 1 replaces the above: written, not compiled. Vectors 455, 0 mismatches in Python. Over the 607 comparable rows of the week Python and the reference script give the same verdict on every row (393 take, 214 hold), `flow-grant` held (`edits-missing`); 3 takes with no line edits are decided as `only-version` instead of `has-edits`, as intended. Python cost per put: median 4 ms, p95 1.1 s, max 11 s; Rust not measured. Runs on the loop's thread. A temporary ignored test in the tiers tests compares Rust with the rows in the hub step: remove before final.

23:3x, coordinator:
- **Receiver order, second case (worker-readiness):** g1-m07, `🏗️build/⏯️steps/🟦️.ts` published 22:21, its importers written there at 23:03, the file itself at 23:18:12. Rounds of 169 to 233 s between 22:46 and 23:13, `publish` 134 to 221 s of that; 1,489 files waiting at 23:14:01. With g1-m08 these are the two test cases: write in the order of publication, new files before files that existed.
- **Disk booking, corrected by lean-builds:** in its first form a build does not wait for the builds before it. It says "this build would have waited", starts at once and writes that down. Their Rust half is `native-cargo-books-disk-stage` (six files, no new crate, no lock change): not compiled, not tested, NOT to be taken before their word "green" with exit codes.

29 December, 00:55, decisions of the coordinator: the hub step of `next-binary-stage` may hold its slot until 01:30, once. Receiver order is OUT of this program (next binary). Its findings: live applies a backlog by (apply class, NEWEST manifest time first, path), `apply_key` in `🛬️engine-follow/🦀️.rs`, so later written importers land before what they import (g1-m08, g1-m07). Change: key (class, new-here first, oldest first, path) in `apply_key`, its borrowed twin, the plan cursor in `select_behind`, the TypeScript `applyOrderV1`, the `orders` vectors of `🏷️apply-class.json`; about 30 lines plus vectors; marked sets already go whole. To cover then: new-here judged against the receiver's tree at plan time (deleted and back counts as new; a new file may name what a changed file brings later, as a vector), no starvation together with item 2 and no skipped or repeated path at the cursor, the wait of the newest change with 1,500 waiting files before and after, vectors g1-m08 and g1-m07 with real paths and times.
Remaining order, each its own step with its own trial: compile, base repairs, "a stored copy is not published", the seal group with the first sending (all three or none).

29 December, 01:30, state after the hub step (ended by my timer at the granted limit):
| What | Result |
|---|---|
| compile with tests (`cargo test --locked --no-run`, nine replica packages) | exit 0 at 01:02, run `20261228T234528866Z-84469-c03kvl` |
| daemon tests | 75 passed, 0 failed |
| engine unit test | 1 passed |
| engine scenarios | NOT finished: about 169 ok, 1 failed (`a_put_written_without_seeing_the_applied_version...`: expected the old rule; test adjusted afterwards, not run), the rest not reached |
| tiers, engine-ring, engine-drift, engine-refresh, engine-history, journal, git tests; TypeScript vectors; type check; rows comparison and cost per put (release) | NOT run |

Items in the stage: 1 (held-base, content rule within the grace, final no-base rule), 2, 3, 4, `missing_shared_rows`. Not built: base repairs, "a stored copy is not published", the seal group with first sending. Open before a candidate is final: run the rest, remove the TEMPORARY ignored test at the end of the tiers tests, rebase `⌨️command/🟦️.ts` (live moved it). No program file was built; `candidate-2` is empty.
Next step command: `hub-slot.py change-sets zsh <ticket>/next-binary-test.sh next-binary-stage <log>`; it chains several commands in one slot, split it to stay under 45 minutes.

29 December, ~01:38. Test steps of A queued (`next-binary-step.sh` on the frozen copy `next-binary-tests-stage`, logs in the session scratch folder `logs/a`).
B written, not compiled: kept row sends `kept-base` (PutBaseCase, Rust, TS, Python, SQLite), mark carried over on a second keep; age accepts a put only during a refold; held row carries `headOrigin`, fault text names both machines; writer gets one finding. Merged rows needed nothing (live's source already sends the merged head).
C written, not compiled: published = lineage or a journal put for this path (`path_published`, `recordedContentV1`); `publishedBeforeV1` removed. Remaining blob looks mean "can be read": sets (Rust 30, TS gate 60/61/136), rejudge, drift release, engine-follow staging, `held_by_others` (now always AND journal).
Vectors 463, 0 mismatches (Python).
~01:50: worker attempt 8 (engine package): no worker free (drained or short of memory). Queued on the hub: six test steps on `next-binary-tests-stage`, then `next-binary-step.sh next-binary-stage <log> compile` for B and C. D not started. Read for D: `list_in` in `🛟️supervisor/🔏️code/🦀️.rs` drops every read error, so `sealed()` answers false for an unreadable store; live's `SealRecheck` (daemon, `sealRecheckMilliseconds`) already asks again until the seal is found; the ground is chosen in `publish_ground_verdict` (tiers). base-trial needs a release build of `semio-framework-repo-cli` from the stage (not queued).
~02:10: D written in `next-binary-seal-stage` (copy of `next-binary-stage` with B, C), not compiled: ground `store-unread` (`store_answer`, `seal_answer`, daemon notice, fault text, attest schema), recheck tests (unreadable then sealed; never readable), first sending after a silence (`FirstSendCase`, per file: head of another origin and (silent over 1 h, or edit older than 1 h): base = head send; clean merge -> merged; else conflict held with one finding), engine test with 300 silent edits. Python 471 vectors, 0 mismatches. Not done: a warning in the fleet-status readers (only the daemon finding `publish-blocked`, now shown at once); no TypeScript twin of the first sending beyond the verdict function.
~02:2x: rebaseline silence added to D in `next-binary-seal-stage` (not compiled): the careful first sending also after a rebaseline longer than the policy time (marker `atMs`); a running rebaseline is named in the `publish-blocked` finding (waits: catching-up, compare, no-room, apply; since; counts). No attestation field: the record is closed and older daemons read it as absent with an unknown field or value; the same applies to the new ground value `store-unread` in `publishGround` (decide before install). Vectors 482, 0 mismatches (Python).
Decided by the coordinator: `attest.json` says `unsealed` for both grounds (`attested_ground` in the daemon's fleet part), status and the finding keep `store-unread`. TO SEPARATE once every machine runs the new program.
NOTED FOR THE NEXT PROGRAM (coordinator, small item): the native prune of sealed code (`code::prune_keeping`, used by `share_code`) should keep a copy that a note `.cache/f/k/use/<key>-<pid>.json` of a living process holds (`CodeUse`, `codeUseHoldsV1`, shared vectors `🪧️code-use.json` in `relay-room-and-sealed-code-stage`; unreadable note or process table counts as in use). Not built: schema and vectors are not live yet, and the supervisor crate would need the process-identity dependency (lock change).
02:35, new order (main session): seal group first. Old queued steps removed. Three steps with HUB_SLOT_FIRST=1, each once, behind the `overlay-collector-stage` tests: `seal-step.sh compile|tests|trial` on `next-binary-seal-stage` (logs in the session scratch `logs/seal`). base-trial got case 7 (store unreadable at the start).
02:4x, before step 1 compiled: the seal is read by name first (embedded and installed code digest), then the listing; "no" only when every read answered and the listing ran (`store_answer`, `store_listing`, `known_digests`; vectors `🛟️supervisor/🔏️code/🧪️tests`, Python 11/11). Recheck asks again every 60 s while unsealed, whatever the answer. Not coverable in base-trial without tricks: a listing that leaves the seal out (unit test only).
Step 1 (compile), 02:46 to 03:11: exit 101, one error (`index` does not live long enough, `path_published`), fixed in both stages. The in-slot retry did not happen: my script used zsh's read-only `status` (fixed). 16 of the minutes were overlay preparation (change journal lost events, full walk).

## 29 December, ~04:50, after step 2
- Step 2: 135 crates compile; 11 of 13 chosen tests passed. Both failures were program faults: a held path stayed "planned" in the open-set record (set never complete), and a put read before its base was held "unknown-base" for good.
- Built in `next-binary-seal-stage`: both repairs; a publish turn budget of 60 s (the judged batch is carried to the next turn, see `publish-turn-bound.md`); `judge-round` step; `prune_store` renames first and deletes past errors; vectors `⏳️early-put.json`, `🚿️turns.json` with oracle `🚿️early-put-and-turns.py` (6 hold).
- `seal-step.sh tests` now builds once and runs the test binaries itself, the important ones first (one overlay preparation instead of three).
- Not compiled yet. Waiting for "pile landed".

## 29 December, 05:55: stages and limits
- `next-binary-order-stage` (step 2 running): seal stage plus fault repairs, 60 s turn budget, prune, ordered rebaseline waits for confirmation, two command rows in `root.json`. An earlier report of "built" was wrong until 05:14: an aborted edit script had left out two parts; items are now checked by name.
- `next-binary-old-stage` (not compiled): hold on old unsent work, parked set, attestation faults, chain/git leftovers, history question in a background thread.
- Limit (page): the blob question for names git knows keeps 10 s and 64 per round; where it never ends in time the file stays held visibly; the leftover rule then reaches it only through journals or the kept chain.
- Limit (page): a file edited again between a kill during listing and the next start counts as new work.
- Still owed: removal of the temporary ignored tiers test `the_rows_of_the_week_are_judged_like_the_oracle`; Rust cost per base-less put not measured.

## Short rounds (29 December, from 11:40)

Stage next-binary-rounds-stage, script short-round.sh; make-counter.py builds the counter-proof stage from it (six rules removed).

For the version after:
- A set-aside edit stays a finding until seen.
- Taking the rebaseline marker away while running does not unblock until a restart.
- A half-rebuilt register is not tested.
- A policy schema is parsed on every call (17 functions, 21 places); about 85% of the send time of one file in the history test.
- The blob history question keeps the 10 s / 64 limit.
- A file edited again between a kill during the old-unsent listing and the next start counts as new.
- A stale file edited again after the head arrived cannot be told apart by time.
- A turn's compile waits for the cargo orchestration floor whatever --parallelism says.
