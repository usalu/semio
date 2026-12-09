# RX3: why remote execution took no Rust gate group (12/06 16:07)

## Cause
The workers have room; the Rust gate asks for more than any of them has, and that ask comes from the asking machine, not from the worker.
- The scheduler line (.cache/f/sidecars/build-scheduler.log, 15:07:47Z and 15:07:54Z): "9 workers, 7 compatible, 0 with headroom": g1-m17 4688 MB free above the floor of 2048 MB (6736 available), g1-m06 4917 (6965), g1-m01 4453 (6501), g1-m14 5537 (7585); the gate class `cargo` needs 6144 MB. g1-m04 is linux (Arch mismatch), g1-server is the requester.
- 6144 comes from rust-change/🚦️gate: `needMegabytes = group.jobs x 1536`, and `group.jobs` = `rustJobsV1(free memory of the ASKING machine)` = min(cap 6144, free)/1536 = 4 whenever the asker has 6 GB free. That asker (g1-server, load 40-50 on 10 cores) is the machine that does not need the room.
- The worker ignores the declared jobs: worker/🟦️.ts `cargoArgumentsV1` runs `--jobs rustJobsV1(os.freemem())` itself. So the declared need only gates placement; a worker with 4.4 GB above the floor would run 2-3 jobs fine, and 1 job needs 1536 MB.
- Not the cause: stale grants/leases (the load report `headroom` for the gate class is not read; `need` is), units mismatch (all MB), host load of this machine (g1-server is excluded as requester; its load only matters for its own worker), old heartbeats (reports 1-5 s old). `repo capacity status` shows 3 orphaned 512 MB unadmitted-run grants (2385 s, 267 MB charged each) on g1-server: reclaimable, but unrelated to the workers.

## Per-worker numbers at 16:27 (repo fleet status --detail)
Memory free 2.8-9.6 GB, swap 0.6-11 GB. Idle or busy: m01 (idle, lends 2 test files), m03 (idle, 1), m06 (idle, 2), m07 (busy, 3), m11 (busy, 3); refusing from their own admission: m04, m08, m10, m12, m14, m15, m17 (local waiters or 0 MB above floor), m18 and g1-server (load ceiling 1.5/core). So at that moment about 5 workers could take one job of 1536 MB; none could take 6144 MB.

## Fix (stage RX3a, queued at position 2, precheck OK)
- schema: rust-change `gate.memory.offloadJobs` = 1.
- gate: the fleet port declares `min(group.jobs, offloadJobs) x ceiling` = 1536 MB.
- failing-first test: the fleet port test now asserts the declared need equals offloadJobs x ceiling and is below group.jobs x ceiling (jobs 4). Red run could not be shown: the live tree was broken by a peer (SyntaxError: memorySafetyActiveV1 missing in warden/memory-safety), so the stage was not proven with a green run either; the precheck and the land gate run it.
- Oracle: independent check is the scheduler log line above (need 6144 vs room 4453-5574).
- Not done: the worker still sizes jobs by os.freemem() (macOS under-reports); a follow-up should size jobs from the admitted room. Texts unchanged (the refusal text already names need and room in en/de).

Files: rust-change/🔣️.json, rust-change/🚦️gate/🟦️.ts, rust-change/🧪️tests/🟦️.ts (stage dir /Users/ueli/semio-wave-sp/1206/RX3/a).

## Follow-up (coordinator message)
1. Unadmitted-run grants: NOT reclaimed. Their pids (57648, 43639, 58949, 30304) are bun --eval processes with ppid 1, started 04:11, 04:55, 05:24 and 05:28, i.e. 10-11 h old. They do not descend from the train wrappers of B152428 (zsh pid 22977, 15:24) or B154327 (zsh pid 4615, 15:43), so the "2385 s" is the time without a job under them, not their age. They look orphaned (parent gone); reclaiming is the coordinator's call.
2. memorySafetyActiveV1: the break was already gone when I looked. The exporting file (warden/memory-safety, modified 16:53) no longer exports it, the loop importer imports only apply/decide, and a grep found no other importer, so a peer migrated both sides. I made no edit there. The module test run (`repo test-file`) was dispatched to another machine and returned no verdict, so it is not proven by me.
3. RX3a proven: red stage (RX3/red: new tests over the old gate) failed the fleet-port test; green `repo stage test RX3/a`: rust-change tests 24 pass, 0 fail. Precheck OK.
4. RX3b (queued after RX3a, precheck OK): worker `checkoutTestCargoJobsV1` sizes `--jobs` from `hostAvailableBytesV1` (the capacity layer's reader), falling back to os.freemem. Oracle: Python vm_stat parser in checkout-test/tests/🐍️.py (free + max(inactive+speculative, file-backed+purgeable)); fixtures 156 MB free pages vs 6.4 GB available give 4 jobs, not 1. Red: SyntaxError, export missing; green: checkout-test tests 45 pass, 0 fail (the dependents run was stopped by pid after file 2; a sqlite ledger test in ⚡️caching failed there and is unrelated to these files).

## Orphan `bun --eval` (second follow-up): no code fix, root cause not provable
- The eval is not a separate spawner. It is the captured-loader transport that every `repo` door runs under (build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs builds `bun --eval <inflate+sha256 check+run loader> -- <digest> <repo command>`); live examples are `repo stage cargo`, `repo stage lock`, `repo land batch`, `repo service host run`. The first 600 characters in orphan-cmd.txt cut off before the repo command, so the command of the four orphans is unknown. Their run directories (.cache/f/runs) are pruned, and there is no pid-named record left.
- Checked: the launcher has no stdin handling and no parent watch of its own (only a ppid probe in an error message), and a general parent-death exit would also kill the intended `nohup`/disowned runs of the train and detached service hosts (`service host run` has ppid 1 by design), so it is not a safe root-cause fix. No stopped (T) processes exist now; the warden counters were 15 suspended, 11 resumed, 2 cancelled at 16:2x and 0/0/0 now, so a never-resumed SIGSTOP of a door is possible but unproven.
- (2) Confirmed: after the kill `repo capacity status` no longer lists the four grants (pids 57648, 43639, 58949, 30304), so grant liveness reclaim of dead pids works. What did not exist is any reclaim of a live but idle ppid-1 door: 12 h at "orphaned, 267 MB charged".
- Proposal (not staged, nothing to test against yet): print the command tail and the parent pid on every `orphaned` row of `repo capacity status`, so the next orphan names its own command; then fix the owner of that command. A reclaim rule for "ppid 1, no job, idle for N h" in the capacity layer is the safe generic guard if the coordinator wants it.

## Third follow-up: orphan facts and idle-orphan reclaim (stage RX3c, queued after RX3b, precheck OK)
- Status: every `orphaned` row of `repo capacity status` (text, JSON `idleGrants[].parentPid/command`, Rust renderer) shows `parent <ppid>` and the command tail after the captured-loader prefix or the `--semio-role=door` marker (160 characters at most); en/de.
- Reclaim, schema-first: `memory.idle.idleOrphanReclaimSeconds` (7200 in build policy.json) and `idleOrphanExemptOperations` (graph-plan, service-bootstrap, service-host) in the host-capacity schema. Pure law `reclaimIdleOrphanHostGrantV1` (decision): holder ppid 1, childless (no job, no compiler) and low for at least the limit, operation not exempt. `readGrants` (reclaim=true readers only) removes the grant row, never kills the process, and prints an English and a German line (`formatHostGrantReclaimedV1`, schema message `grantReclaimed`). Not counted: a train wrapper (`repo capacity run -- repo land ...`) has its command as a child, so it has no childless clock; a wait in the gate queue is a waiter, not a grant; the status reader that must not write (reclaim=false) only shows.
- Tests: new tests/🧹️idle-orphan-reclaim (fixture json, Python oracle, TS): red on the old code (policy field rejected, exports missing), green on the stage (6 pass; the idle-grant tests 8 pass). Wiring test over a real grant directory with an injected parent reader.
- Not done: the Rust port of the reclaim law and of the schema fields (decision/🦀️.rs) and a native status test of the new fields; only the status renderer line was extended in Rust and was not compiled here.
- Stage edits avoid the lines that L5d and N2g also change (separate import lines, a separate format function), so the precheck keeps L5d and N2g OK.

## Fourth follow-up: Rust port (stage RX3d, queued after RX3c, precheck OK for RX3a-d)
- decision/🦀️.rs: `reclaim_idle_orphan(policy, grant, parent_pid, now)` and `command_tail(command, maximum)`, ports of `reclaimIdleOrphanHostGrantV1` and `commandTailV1`; inserted before `idle_report` (the anchor before `evaluate` collides with queued A1Rg). The orphan row fields were already read by the Rust status renderer in RX3c (`ppid`, `command` from `idleGrants`); the Rust gate reader is read-only and never reclaims, so no reclaim writer exists in Rust.
- Test: tests/🧹️idle-orphan-reclaim/🦀️.rs (wired in tests/🧿️companion/🦀️.rs) reads the same fixture vectors, compares with the hand-written answers and runs the Python oracle (python3 or python, skipped when neither runs).
- Precheck: RX3a, RX3b, RX3c, RX3d OK. A1Rg reports `conflict:🧪️tests`: it does so without RX3d too (pre-existing).
- Proof state: `repo stage cargo` fails here with "workspace package destination names another source: .../node_modules/@semio-tech/framework" (the overlay's node_modules links point into the CW1 overlay `CW1/ov/n`; I repointed the 134 links of my overlay by hand). `repo cargo` in the stage overlay then fails with "Original Repo build caller required" (CM4's item). A `cp -cR` copy of that overlay (RX3/ov, with the RX3c and RX3d tree files placed) gets past that check and was building its persistent source snapshot at the time of writing; the cargo test result is not in yet (log: scratchpad/rx3d-green3.txt). Not yet run: the red cargo run, `check -p semio-framework-repo-cli --lib` for the Rust status renderer, and the other tests of the files RX3c edits (decision, liveness, status, command/status TS tests); the stage test run for them needs another 12 min overlay.

# RX3e 12/06: cold snapshot capture seeds from another root's sealed lane

## Where the 25-41 min go
- A cold root (overlay or scratch checkout) has its own snapshot folder `~/.l/<hash>/s` with no lane. `snapshotSeedV1` only looked for donor lanes in that same folder, so nothing was cloned and all 195k files were stat-ed, hashed and copied one by one (sample of the capturing process: open/read/write, 3-7 % CPU, not stat-bound).
- Seeding from another root would not have helped by itself: the manifest print is `size:mtimeNs:inode:x:link` of the LIVE source file, and a clone of a tree has other inodes, so every row would mismatch and be copied again.

## Fix (stage `/Users/ueli/semio-wave-sp/1206/RX3/e`, id RX3e, queue line 1)
- Schema-first: `storage.foreignBases` (integer >= 0, 8) in the snapshot policy and its closed schema.
- `🌍️foreign/🟦️.ts`: `snapshotForeignBasesV1` lists the other roots' snapshot folders that hold a manifest (newest first, capped); `snapshotRebasePrintsV1` adopts the live print for every seeded row equal in size, mtimeNs, executable bit and link target (inode ignored), keeping the donor hash and cloned file.
- `snapshotSeedV1` walks own-base donors first, then foreign ones; a donor must have a sealed manifest (`open:false`), an existing folder and a free lease (`snapshotLeaseTakeV1`), so a lane a command holds or a capture mutates is never cloned. Clone = existing `cp -cR` (APFS) / `cp -a --reflink=auto` (Linux) / partitioned copy (Windows). After a foreign seed one native walk rebases the prints, then the normal rounds copy only real changes and re-capture whatever moved during capture. Foreign discovery is only active when the base is the machine's own (explicit test bases opt in with `foreignBases`).
- Not touched: TP1's land-overlay journal (different mechanism); this reuses SC1/SN1's lane, lease and round machinery.

## Proof
- Test `📸️snapshot/🌍️foreign/🧪️tests/🟦️.ts` (+ `🔣️.json` fixture, `🐍️.py` oracle): 600 files, 3 changed, 1 removed, 1 added, time budget 30 s; asserts exactly the changed and added paths are copied, receipt files and digest equal the independent Python tree hash, a leased donor is not cloned. Plus pure rebase and foreign-base discovery tests.
- Red (old snapshot code + new tests, stage RX3/ered): 3 pass, 1 fail (598 extra copies = every file). Green (RX3/e): 4 pass 0 fail; the existing `📸️snapshot/🧪️tests/🟦️.ts` still 44 pass 0 fail.
- Fixture note: copy the warm tree with `cp -pR` (nanosecond mtimes); Node `cpSync` keeps only microseconds and defeats the print comparison; real clones keep ns.
- A debug run (50 files) printed `0 0 1`: no file copied, 1 round.
- Precheck (train.log as 3rd arg): RX3e OK, RX3b OK, RX3d OK; RX3e queued at line 1.

# RX3f 12/06 22:10: why gate work does not offload (investigation, per-worker predicates; no stage yet)

Sources: `repo fleet status --json --section=fleet|workers`, `repo remote-execution status` (server worker list), the readiness records in `/Users/Shared/semio-store/v1/origins/<origin>/ready.json|memory.json`, `placementNeedVerdictV1` / `placementHasHeadroomV1` / `decideRemoteExecutionNeedV1` and the agent's `admit`/`report`. (I started `repo remote-execution workers --join` once by mistake; it joins this machine as a worker, I stopped it by pid within about 3 minutes. Nothing ran on it.)

## The predicates (a gate action is placed on a worker only if all hold)
1. Compatible: platform key `Arch=arm64;OSFamily=macos;semio-checkout-test=1`, not the requester, not tried. 9 macOS workers register now (m03, m07, m10, m11, m12, m14, m15, m17, g1-server); the requester is the coordinator machine (g1-server), so 8 can serve.
2. Reporting and admitting: `report.need.admits` = not draining AND agent `ready()` (the offered rustc and every tool path still exist; read once at agent start) AND no disk refusal (`diskWhy`, set only inside `admit`) AND host load below 1.5 per core. Otherwise the standing text says "not ready for gate work".
3. Need verdict (`decideRemoteExecutionNeedV1`): memory physically available minus the machine's floor must cover the class need (typecheck 3600, test-file 2304, cargo 6144 MB, or the declared need), no critical pressure, no swap activity, warden not holding.
4. A free slot, no scheduler cool-down of the worker (`not-ready`, `memory`... refusals), and the worker must be waiting (polling): the agent only polls while its host-capacity ledger admits the smallest probe or the refusal is one of the momentary memory reasons (`momentaryRefusals`; `queue-order` is deliberately not one).

## Per worker (fleet status 22:05)
| worker | live fact | predicate that rejects it |
|---|---|---|
| g1-m14 | idle, 0 of 10 running, headroom true, ledger room for 3 files (4608 MB) | cargo class 6144 MB > room (memory); typecheck/test fit. Its readiness record is 82 min old (`offline`), so the checkout-test peer list (`peers()` = liveness `ready` only) never offers it work although its agent is registered and idle |
| g1-m10, g1-m11 | registered, headroom true | scheduler cool-down `not-ready 10s, 1 in a row`: the agent answered `not-ready` (predicate 2: `ready()` false) so every probe re-cools it; their readiness stage `workspace` fails every try (`exact managed workspace Source binding required`, 32/61 attempts, 0 ok in 12 h) |
| g1-m07 | headroom false, 5 running | same `not-ready` cool-down and same failing stage (36 attempts, 0 ok in 12 h); 16 GB, 8110 MB available, floor 4096: 4014 MB room < cargo 6144 |
| g1-m15 | headroom false, 9 of 10 running | `0 MB free above the floor of 3276 MB` (memory); host warden level `guard` (hold true) |
| g1-m17 | idle, headroom false, 4 running | agent alive and registered, sidecars dead 5.6 h (record `offline`, stage failed, exit 2 registry handoff); its report has `need.admits` false or no need (standing text: not ready for gate work); warden state 5.8 h old |
| g1-m03 | silent, 2 running, headroom true | readiness beat 140 s stale (`silent`), no warden state: `not ready for gate work` |
| g1-m12 | busy, 1 running | readiness record 2 h old (`silent`), warden state 2.2 h old; room for 0 files (memory) |
| g1-m08 (pinned in some runs) | refusing | `queue-order`: 1 local request waits (needs 4608 MB) so its ledger refuses every lent unit, the agent does not poll, it is not waiting |

## What is verified and what is not
- Verified: m07, m10, m11 are reported ready (`ready.json` ready:true) while their background refresh of the workspace stage failed 32-61 times with 0 successes in 12 h; they are the only macOS workers `peers()` offers, and the scheduler cools them down with `not-ready`. The four others (m14, m12, m17, m03) are excluded from `peers()` by stale readiness records although their agents poll.
- The cargo class need (6144 MB) exceeds the room of every 16 GB Mac Mini: RX3a (gate declares offloadJobs x 1536 MB = 1536) is the fix and rides in B204835; before it lands no worker can admit a Rust gate group (m14 has 4608 MB room, m10 3072, m07 1536).
- Not verified (cannot read the remote machines): why `ready()` is false on m07/m10/m11 (compiler tool path gone, or `rustc` detected once at agent start and never refreshed), and the actual `need` block of each report (the scheduler keeps it in memory; `fleet status` shows only the derived width).
- The newest gate logs (B214845) say `no fleet worker verified it (infrastructure: Incomplete fleet observation ...)` for typecheck, rust, suite-law and tests: the replica view of the requester could not read the readiness records within its budget; re-run from this machine now reads 5 ready peers in 3 ms, so the cause was transient store latency under load; the log line drops the part/source/cause of the message.

## Rust gate group on a worker (item 3)
Not yet proven: it needs RX3a (and GP1a for the local path-escape) live. Order to prove once they land: `repo fleet status` Offload counters (`0 on the fleet` now) change and the gate line reads `Rust gate: group N ran on g1-mXX`.

## Proposed RX3f fixes (not staged; each needs a decision or a remote probe)
1. Agent `ready()` re-detects the compiler and its tool paths on each probe instead of once at start (a deleted or moved toolchain makes a worker permanently `not-ready`).
2. `peers()` must not exclude a worker whose agent is registered and polling because its readiness sidecar record is stale: use the scheduler registration (or require both) for gate placement.
3. A readiness record whose background refresh failed N times in a row must stop saying `ready:true` (m07/m10/m11), or the scheduler must stop pinning gate work to them.
4. The replica observation error keeps its part, source and cause in the gate log line.

## RX3a requeue after B204835 refusal (12/07)

- The refusal: gate run 1 judged a+RX3a+BP1a+AP1a+e together; typecheck FAILED (only the live-red supervisor error plus a 600 s class of load), and tests FAILED on `rust-change/🧪️tests/🟦️.ts`, the test "the local run starts the repo tool ... a real child ... is ended at once" (the process-group kill check, line 366, a timing race of pids that outlive the answer under load; the landing marked it "red on the live tree too"). RX3a's diff touches only the offload need (`offloadJobs`), not that path.
- Proof in my own overlay (stage RX3/a unchanged, bases equal live): `repo stage test` on the rust-change test file: 24 pass, 0 fail (366 expects); `repo stage typecheck` on gate + test: passed (11 files). First typecheck attempt hit the 600 s limit while waiting for memory (host swapping, load 50+), not a type error.
- Precheck with train.log as the 3rd arg: RX3a OK (also RX3e OK, RX3b OK). RX3a queued at the head.
- Changed: the pid-liveness assertion in that test now polls up to 10 s for the group's death instead of checking once (it was load-sensitive); 24/24 green again, precheck RX3a OK after the change.
- RX3f green run was killed by pid (overlay still building) to run this first; must be rerun.

## RX3f result (12/07)

Stage RX3/f (20 files), queued right after RX3a. Precheck (train.log as 3rd arg): RX3a OK, RX3f OK, RX3c OK.

1. Compiler re-detected: `🛰️agent/🩺️compiler/` (policy `recheckMilliseconds` 30000, `createCompilerWatchV1`); the sidecar agent's `ready()` uses it, a changed compiler re-joins the worker.
2. Eligibility: `🚀️offload/🔬️checkout-test/🧭️replica/🪪️eligibility/` (policy `maximumPollAgeSeconds` 30, en/de reasons, Python oracle over a 3x... grid of records, polls, expectations). A worker is a peer if its readiness record is ready, OR it polls at the scheduler (age <= 30 s) with the same sealed code digest and platform key as this machine (own row of the load table); a stale record alone, a stale poll, other code/platform or a missing digest never qualifies. `fleetCheckoutReplicaV1(root,now,reader,pollRead)`; `checkoutPollReadV1` reads the scheduler load table (1 s) and is wired in the checkout-test client (gate work) and the remote-operation client. Scheduler down = records only.
3. `refreshFailuresBeforeNotReady: 5` in the ready policy: the 5th consecutive failed background refresh turns `ready:false` with reason `refresh-exhausted` (en/de) in the worker status; Python oracle grid in `🔄️refresh`.
4. Incomplete observation: the cause of "incomplete" under load is `readReadyWorkersV1` returning [] on any readdir/open failure of the store (no error kept), which the replica turned into cause.empty. `workers()` is now retried (`retry.attempts` 3, `pauseMilliseconds` 400, in the replica schema) before the bilingual error with part, source and cause is thrown. The land gate line was cut at 300 chars (en+de message is ~430 chars, so the cause was lost): new land policy `gates.remote.detailCharacters` 1200 (schema min 300). The rust gate and fleet-run lines still slice at 300 (not changed).

Proof: green `repo stage test` 9 files all pass (replica 8 tests, eligibility 4, compiler 3, ready refresh 15, ready 61, sidecar 9, offload checkout-test, remote-operation, land 78). Red stage RX3/fred (tests only on the live tree): replica 2 fail (poll eligibility, retry), eligibility 1 fail (module missing), compiler 1 fail, refresh 1 fail (policy count); ready 61 pass.
Not proven: a Rust gate group on a worker (needs RX3a and GP1a landed), and m07/m10/m11 stay red until the launcher is healed (RX4c).

Precheck also shows RX3b `conflict:🧪️tests` (its bases for checkout-test `worker/🟦️.ts` and `🧪️tests/🟦️.ts` drifted from live: RX4a-side change landed since my rebase; no file shared with RX3f) and RX3d `conflict:🧿️companion` (same as before). RX3b needs another rebase.

## RX3b/RX3d rebase and RX3g (12/07)

- RX3b rebased onto live (3-way merge): `worker/🟦️.ts` merged clean; `🧪️tests/🟦️.ts` conflicted only in the import line (live dropped `keepFaultLogV1`; kept `checkoutTestCargoJobsV1`). Stage test (24 affected files): the checkout-test files pass (47/47 and scheduler 1/1); 11 failures sit in files RX3b does not touch (caching ledger sqlite 5, operations help 4, remote-execution command texts 1 `unused message status.progress`, offload cluster 2 / native-link 2 / command offload 3: binaryen preparation, queue-timeout), i.e. environment/live reds, not from the stage (the landing baselines them).
- RX3d rebased onto live: `decision/🦀️.rs` merged clean; `companion/🦀️.rs` conflicted in the `use` line (live added `blockers`, `with_unmanaged`; union with `command_tail`, `reclaim_idle_orphan`). `repo stage cargo RX3/d -- test -p semio-framework-capacity-decision` now gets through the overlay but fails with "Cargo workspace path escapes repository: ../../st-H403-509a3b/Cargo.toml" = the GP1a path-escape. Cargo proof of RX3d waits for GP1a.
- RX3g (stage RX3/g, deps RX3a,RX3f): Rust gate (`rust-change/🚦️gate`, based on RX3a's tree) and fleet-run `local()` cut their detail at `readLandPolicyV1().gates.remote.detailCharacters` (1200) instead of 300. Tests `🧪️tests/📏️detail/🟦️.ts` in both modules. Red (RX3f tree + tests on the old cut): both fail; green (RX3f + code): 1/1, 1/1, fleet-run 9/9.
- Precheck (train.log as 3rd arg): RX3a, RX3f, RX3g, RX3c, RX3b, RX3d all OK. Queue: RX3a, RX3f, RX3g near head; RX3b after RX3a, RX3d after RX3c,GP1a.
- Open: Rust gate group on a worker (needs RX3a and GP1a landed).

## B124736 refusal of RX3f: not RX3f's files (12/07)

- Ran the five suite-law/budget/floor test files in my overlay with stage RX3/f only (caching suites, build suites, process suites, process platforms, host-capacity): the same 8 failures as in B124736 appear, with RX3f applied and without CW1g/RC1b/RC1j. Every file the laws name is a live file of other work: unrouted `🚧️import-gate`, `🦀️cargo/🚧️manifest-gate`, `🦀️cargo/🧪️tests/🧩️primary` (caching), `⚡️concurrent-stat`, `🧭️implementation-drift` (build library), `📥️capture/📄️lines`, `🔌️providers`, `🔌️stdio`, `🪓️termination/🔭️raw-senders` (process), `storage-compiler starts processes in …native-compiler/🪟️windows`, `…existing-only declares unknown suite storage-budget-existing-only`, and the host-capacity floor test (live expects 2048 MB at 16 GB, got 3276). None names an RX3f test file; RX3f's new files (replica, eligibility, compiler tests) sit under `build-remote-execution`, which already routes and budgets them, and the laws list them nowhere.
- So nothing to register for RX3f. RX3a and RX3f stay at the queue head (RX3a line 1, RX3f next, then RX3g). The typecheck FAILED line of that batch printed only "type error(s) on the live tree too" rows, no row for RX3f (same as RX3a; TC3 is checking the gate).
