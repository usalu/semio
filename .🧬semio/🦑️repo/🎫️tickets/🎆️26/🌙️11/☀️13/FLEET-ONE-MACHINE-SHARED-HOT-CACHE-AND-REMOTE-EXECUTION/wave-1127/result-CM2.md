ready to land: CM2a2, CM2b, CM2f, CM2g, CM2h, CM2i, CM2j, CM2k, CM2l, CM2m, CM2n queued (CM2e waits for RC1b); CM2i Rust half unverified (no machine has managed tool rust)

# CM2 (wave 15): one status view, first slice = owner-aware waits

## Dedupe (first)
- Already queued and not duplicated: A1Rf/A1m backfill, yield, queue and forecast lines (earliest admission of the head); MM1b6 wait-facts; MM1h* native status parity; CM1a-e learned peak and width; DG1a/DG2b/DG2f disk caps and yield; WD1/WD2 stall cancellation; live warden already suspends (pause) before it cancels, live `critical` marks the critical path in the request.
- Not covered anywhere: which agent owns what a waiting request stands behind. Live waits say "behind hub:build (running, 8 job(s), 3649 MB)" but not whose it is, so nobody knows whom to ask to yield.
- Status text is printed by a TS and a native twin whose parity tests are queued (MM1h2e/MM1h3d). Any change of `repo capacity status` text must be made in both, so this slice touches only the TS-only wait loop.

## CM2a (stage, after MM1g-a8: tip of both decision and gate files)
- New leaf `host-capacity/👤️owners` (schema en/de, pure text `ownedHostBlockerTextV1`, registry resolver `hostBlockerOwnersV1` from agent-sessions, once per worktree per line).
- decision: `HostBlockerV1.session` (from grant/waiter record only when present); `describeHostBlockersV1(language, blockers, owners?)`.
- gate: wait line (behind), deadline holders and the never-fits error holders pass the resolver.
- Before: `; behind hub:build (running, 8 job(s), 3649 MB), gis:build (running, 8 job(s), 2861 MB)`.
- After: `; behind hub:build of agent claude-a (running, 8 job(s), 3649 MB), gis:build of agent codex-b (running, 8 job(s), 2861 MB)` (German: `von Agent`). Records without a session or unknown sessions keep the old text exactly.
- Tests: fixture vectors + independent Python oracle (reads the two message tables), blockers carry session, registry resolver, end-to-end gate line in en/de.
- Proof: `repo stage test` of an equivalent stage on live (same edits on live bytes): 4 pass, 0 fail, 21 expects (overlay first build 45 min at load 110). Not proven: the chain version itself (no `stage chain` command live; MM1g-a7 had `no-base:decision` and HR2b4d `chain-conflict:decision` in the first precheck). tsc not run.

## Numbered follow-ups
1. One schema-driven model object (memory ladder floor/guard/danger/resume/headroom, disk soft/hard, service vs compile slots, format-3 rows, host vs image writes, 6 GB slice prior) consumed by admission, warden and disk check; measured today: floor 4096 MB, warden guard 3276 / danger 1638, headroom guard 6881 / danger 4096, disk soft 9.75 / hard 4.75 GiB, all authored separately.
2. Cross-platform footprint probe in that model (macOS phys_footprint via proc_pid_rusage RUSAGE_INFO_V4 or batched `footprint`, Windows private working set, Linux PSS from smaps_rollup) used by admission, warden and status; today the warden falls back to RSS on darwin (5.9 GB vs 4.7 GB, 11 GB vs 1.5 GB).
3. Liveness reclamation of grants and tickets whose holder is orphaned (ppid 1), dead (pid or start time) or idle against its reservation.
4. Release the scheduler slot during non-compile phases (planning, link waits, test execution).
5. Fair queueing with aging, one queue position per agent lane, dedupe of identical or subsumed cargo invocations.
6. `repo queue` command and MCP resource: owner, age, phase, CPU, memory, binding constraint per job (needs the TS and native twins and the operations catalogue and help fixtures).
7. Owner text in `repo capacity status` (grant and waiter lines) in TS and native together, after MM1h2e/MM1h3d land.
8. Same owner text in the upgrade wait lines (`🔼️upgrade`, two call sites).
9. Critical-path reservation before test backfill; pause (suspend) before cancel for trees above the suspend footprint limit.

# Update (coordinator asked for follow-ups 1-2; CM4 takes 3-6; the coordinator queues CM2a)

## Follow-up 2 (footprint probe) is already live, nothing to stage
- One probe exists and is used by admission and warden: `observeTreeMegabytesV1` (`📡️sampling`): macOS `proc_pid_rusage` phys_footprint through the native `🍏️native-footprint` port, then the batched `footprint` tool, then RSS; Linux PSS plus swapped PSS from `smaps_rollup`; Windows private working set. The warden charges its process table rows through the same port (`chargeWardenRowsV1`: macOS port, Linux `readLinuxChargesV1`) and its loop default port calls `observeTreeMegabytesV1`; status shows grant `observedMegabytes`, which the heartbeat takes from the same probe.
- The A42 line ("Command failed: footprint ... -p 28195") is the third-level fallback after the native port: it fires once per platform (`noticeOnceV1 footprintFallback`) when a pid vanished between table and probe; I ran `footprint -f bytes --noCategories -p <pid>` on a live pid and it answers. So RSS is not the standing measure; no fix staged. If the cache server's 5.9 vs 4.7 GB difference persists, the cause is a process the warden does not own (it is listed under "largest consumers it does not own" with RSS from `ps`), a follow-up: charge unowned consumers through the same probe (CM2d).

## CM2b (8 -> 3 files, /Users/ueli/semio-wave-sp/1206/CM2/b, new files only, no `after`): the ladder law
- Schema `📶️ladder` (host sizes 2 GB..1 TB, the four laws en/de), TS test that asks the PRODUCTION code (`evaluateHostCapacityV1` floor, `decideHostWardenV1` danger/guard/resume) and compares every rung with an independent Python model that recomputes them from the authored policies.
- Measured on the shipped policies: danger <= guard <= admission floor <= ... holds at every size; guard <= resume holds. **Finding: the warden resumes below the admission floor on hosts of 8 GB and less** (2/4/6/8 GB: resume 1024/1024/1024/1228 MB against floor 1536 MB), so it unfreezes work that admission would still not admit. Pinned in the test as the open law `floor-below-resume`; fixing it (resume = max(guard, floor, 15 %)) is a warden policy change in files held by queued stages (H445A0p, HR1c, HR2b2h, CM1d, WD2a), numbered follow-up 10 below. This host (32 GB) is unaffected.
- Proof: NOT RUN. `repo stage test` was started through proof-slot.sh at 04:20 and was still waiting for a slot (35 waiters) when I stopped; the model arithmetic was cross-checked by hand in Python (rows above). Precheck of CM2b not run (new files only, no bases).
- Not queued: the proof has not run, and CM2a's precheck is the coordinator's now.

## Added follow-ups
10. Warden `resume` line takes the admission floor as a minimum (one formula from one authored place), then flip `floor-below-resume` to `holds: true` in the ladder schema.
11. The single ledger object (floor, guard, danger, resume, headroom, disk soft/hard, slot classes, format-3 rows, 6 GB slice prior) read by admission, warden, disk check and scheduler, with TS and native twins together: not started; it must stack on MM1g-a8 (decision/gate tips), HR2b2i and the warden chain, and the ladder test above is its acceptance test.
12. Charge consumers the warden does not own through the footprint probe (CM2d).

# Update 2 (coordinator: keep CM2b proof, follow-up 1, CM2d, follow-up 10)

## CM2b proof: still not run
`repo stage test` for CM2b sits in `proof-slot.sh` since 04:20 (about 1 h): slots 1 and 2 are held by other lanes, slots 3-6 are free, yet the waiter does not take them (the script now has load/fleet rules I did not trace). Not precheck-able or queueable until it passes; the log is `T/🗑️generated/CM2/proof2.log`. Whoever has a free slot can run: `T/🧰️scripts/proof-slot.sh CM2 env SEMIO_TEST_PYTHON_BINARY=<pinned 3.14> BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 repo stage test /Users/ueli/semio-wave-sp/1206/CM2/b -- <host-capacity>/📶️ladder/🧪️tests/🟦️.ts`. CM2b has only new files, so its precheck needs no chain.

## CM2d: attribution of the cache server's gap (measured now, 12/06 ~04:50)
- Process: the cache listener is `bun` pid 52804, child of the `remote-execution serve` parent pid 42105 (parent footprint 18 MB). 52804: RSS 8,689 MB, `phys_footprint` 5,840 MB.
- The warden's own number for that tree (state.json `others`, pid 42105): 5,709 MB, within 2 % of the footprint; the earlier status line said 4,848 MB. So the warden attributes the tree to the right process with the footprint; RSS is the figure that is wrong here (it OVERSTATES by 2.8 GB this time, understated 4.7 vs 5.9 GB in the A42 sample). Neither RSS direction is trustworthy; no warden fix is needed for attribution.
- The real gap is the server's own governor: it logged "cache memory 3.84 GiB is above its hard bound" while the process footprint is 5.8 GB, i.e. the governor counts its cache entries, not the process footprint. I could not find the governor's code by grep of `🌐️remote-execution` (no literal "hard bound" text there); it needs the owner of the cache server to read `observeTreeMegabytesV1(process.pid)` (the shared probe) as the governor's measure. Numbered follow-up 13.

## Follow-up 10 (warden resume at or above the admission floor): designed, NOT staged
- Design: `decideHostWardenV1` takes the admission floor as an optional fact (`resume = max(guard, floor, 15 %)`), the loop sample passes `hostFloorMegabytesV1(hostPolicy, total)`, the Host schema (closed) gets `floorMegabytes`, and the ladder schema flips `floor-below-resume` to holds=true (the CM2b test then asserts the new rung).
- Why not staged: (1) `hostFloorMegabytesV1` moves to `📏️decision/🏠️host` in MM1g-a8, so an import written against live breaks when MM1g lands and one written against the chain cannot be proven on live; (2) the loop's decide call line is edited differently by two unrelated queued tips (CM1d and WD2a), so any base I take conflicts with the other. Land MM1g-a8 and settle CM1d/WD2a first, then stage it with `after` = those ids (3 files + ladder schema/test).

## Follow-up 1 (one unified ledger): not started
The ladder test (CM2b) is its acceptance test. CM4's fields (land priority class, remote jobs reserving only their client footprint) belong in the same ledger; `result-CM4.md` did not exist yet when I looked, so the field names are not coordinated. Next lane should read it first.

13. The cache server governor reads the shared footprint probe instead of its entry count.

## Update 3 (ledger names, CM2e, CM2f, CM2g)

Ledger field names (schema `host-capacity/📒️ledger/🧬️schema/🔣️.json`, stage CM2f; identical to CM4b `🛂️classes`, which owns `PriorityClass` and `Placement`; CM2f must reuse those definitions via the same enums and not redefine them):
- `priorityClass`: `land|agent|background`; `placement`: `local|remote`.
- `slotClass`: `service|compile`; `measure`: `footprint|resident`; `writeTarget`: `host|image`.
- Row: `id, agent, priorityClass, placement, slotClass, reservedMegabytes` required; `clientFootprintMegabytes, observedMegabytes, measure, writeTarget` optional.
- Charge law: `local` charges `reservedMegabytes`; `remote` charges `clientFootprintMegabytes` (CM4b floors it at `clientFootprintFloorMegabytes`, 64).
- Rungs: `floorMegabytes, guardMegabytes, dangerMegabytes, resumeMegabytes` (+ optional `diskSoftBytes, diskHardBytes`).

Staged: CM2e (cache governor reads the shared footprint probe, after RC1b, unproven), CM2f (ledger schema, TS, test, oracle, unproven, no consumers yet), CM2g (warden resume at or above the admission floor; after MM1g-a8,CM1d,WD2a,CM2b,H445A0q,HR1d; flips ladder law `floor-below-resume` to holds; unproven, not prechecked, waits for CM2b).

## Update 4 (single source for the ledger classes, warden wiring)

- CM2f no longer defines `PriorityClass` or `Placement`: its schema `$ref`s the definitions of CM4b (`🛂️classes`), the TS validator takes them from that schema, the Python oracle reads the rank order from its enum, and `after` is `CM4b`. Also exports `ledgerPriorityRankV1`; `ledgerChargeMegabytesV1` takes the three fields it needs.
- CM2h (after CM2g, CM2f, CM4b): the warden books every grant through `ledgerChargeMegabytesV1` (a remote placed grant only its client footprint), carries the priority class of the grants of a process onto its subject (schema `Subject.priorityClass`), and the danger cancel takes background before agent before land victims (subjects without a class count as agent). Test with Python oracle: `🛡️warden/🧪️tests/🪪️ledger-class`.
- Ownership split: CM4 owns the admission request path (`HostGrantV1` gaining `placement`, `priorityClass`, `clientFootprintMegabytes`). CM2 owns the ledger, the warden and the governor. Follow-up for after CM4c lands: the warden loop maps those three grant fields into `HostWardenGrantV1` (names are already identical).

Update 5: CM2b passed (2 tests, 15 expects), precheck OK, queued. CM2e cannot be proven on live until RC1b lands (the live governor has no `remoteCacheFootprintMeasureV1`); it is queued only after RC1b with the proof of RC1b's tree. CM2f/CM2g/CM2h are proven together in proof4 (still running).

Update 6: CM2f, CM2g, CM2h proven on the warm overlay (ladder 2, ledger 2, ledger-class 2, existing warden file 83 of 84; the one failure is the job-control shell exit-147 test, unrelated to these edits and not rerun on a clean tree), prechecked OK and queued in chain order.
Numbered follow-ups: (1) CM2e: prove on RC1b's tree or after RC1b lands, then queue. (2) After CM4c: the warden loop maps `placement`, `clientFootprintMegabytes`, `priorityClass` of `HostGrantV1` into `HostWardenGrantV1`. (3) Admission, disk checks and the scheduler read `LedgerRowV1`/`LedgerRungsV1` (TS and Rust twin). (4) Rust parity of the ledger schema, charge law and warden order.

Update 7: CM2e queued (after RC1b; 14 of 15 tests on RC1b's tree, the failing heap-cost timing test also fails with RC1b's own memory file). CM2j queued (the exit-147 test failed on a clean live overlay too: macOS bash 3.2 reports 0; it now probes the installed bash and skips). CM2a restored the re-export lines of HR2b2i that MM1g-a8's decision tree dropped (idleHostGrantReportV1 and every moved name, plus hostReservationEndMillisecondsV1). CM2i queued: the scheduler reserves ledger charges (remote placed job = client footprint) in TS and the Rust twin, request schema gains placement and clientFootprintMegabytes; TS 41 pass, precheck OK, Rust test written but not run (cargo proof waits for a proof slot).
Follow-ups: (5) run `cargo test -p semio-framework-repo-scheduler-tests -- ledger_charge` once a slot is free. (6) Disk checks: the host/image write split of `diskHostRequiredBytesV1` should read ledger `writeTarget`; the disk-watermark file is a hot chain (H445A0q, DG2b), left alone. (7) Warden loop maps grant `placement`/`clientFootprintMegabytes`/`priorityClass` after CM4c.

Update 8: CM2k queued (`awaitDiskWriteV1`: a host write needs hard mark plus its whole need, an image write only its host growth; Python model, 5 cases; a wrapper because the signature line of `awaitDiskWatermarkV1` conflicts with live). CM2l queued (the only call site, the heavy-command wait in `💽️disk`, now calls it and carries `writeTarget` from `BuildDiskPortsV1`; 19 pass incl. existing disk tests; after SP1b,FS2a,FS2e too since SP1b holds the file). Follow-up 6 is closed except for the callers that fill `writeTarget` (the first ledger consumer that knows a write is host-bound: cache writers). CM2i Rust test: `repo stage test` on proof3 still running, result not yet known.


## Update 9 (12/06)
- CM2a2: live importers of `idleHostGrantReportV1` (`lanes/admission`, `tests/🤲️lend`) keep working: the decision tip re-exports it from `⚖️law`; precheck 13 OK for all CM2 stages.
- CM2i Rust test: `repo stage test` on proof3 ended `not verified: no machine has managed tool rust` (1455 s). The Rust edits (`⏱️tick`, `📸️snapshot` charge, new `ledger_charge_matches_shared_cases`) are reviewed by eye only; rerun on a machine with managed rust.
- CM2m (after CM2l): new `📒️ledger-write/🎯️target` classifier `diskWriteTargetV1` (image for cargo/wasm/graph-plan/task-plan operations and Rust/wasm programs, host for any other known command, nothing when nothing is known); the disk module derives it for `waitForHeavyCommandDiskV1` (command line), `admitBuildDiskV1` (new `operation`/`targets` ports) and the snapshot lane (host). Test + fixture + Python oracle; a real `playwright test`/`bun test` command waits on the host hard mark, a cargo build does not. 22 tests pass.
- CM2n (after CM4d, CM2m): the single hot-file edit in `host-capacity/🟦️.ts` that passes `operation` and `targets` into the disk ports; based on CM4d's tree, precheck OK.
- Follow-ups: warden loop mapping of grant fields (after CM4c); Rust twin of the ledger and of the target classifier.

## Update 10 (12/06)
- Proof, not precheck: `lend` + `idle-grant` + `head-of-line` tests on the CM2a2 chain (all 59 ancestors copied as real files into a scratch overlay, through proof-slot.sh): CM2a2 as queued FAILED (`decision` no longer exports `idleHostGrantReportV1`, `hostGrowthLabelV1`, `evaluateHostCapacityV1`, `decideHostCapacityV1`, `hostReservationEndMillisecondsV1`, which live `lanes/admission` and tests import). CM2a3 (after CM2a2) re-exports them (the first four from `./🏠️host`, the same bindings the barrel already star-exports, since a re-export from the law is an ambiguous binding there; the last from the law): 26 pass. Precheck OK, queued.
- CM2n test `🧪️tests/🎯️disk-target`: before the one-line edit it fails (journey run does not wait), after it passes (journey run waits on the host hard mark, cargo build does not); proof through proof-slot.sh.
- CM2i Rust test and the Rust twins of the ledger and of the classifier: waiting for MR1 (managed tool rust).

## Update 11 (12/06)
- CM2a3 folded into CM2a2 (RS77/CM2a2 decision tree gained the two re-export lines, same id); CM2a3 removed from the queue. Precheck of CM2a2: chain-conflict@MM1g-a9 (decision, gate), inherited from MM1g-a9 own conflicts with HR2b2j/HR2b4f/JH2b10, introduced after my earlier OK; MM1g-a9 owner must restage.

## Update 12 (12/06): CM2i overlay boot and Rust test
- Missing import found: the CM2i overlay (and the live-based proof3) imports `host-capacity/📒️ledger/🟦️.ts` (CM2f) from `🗓️scheduler/🟦️.ts`; the queued CM2i tree also imports `decision/🏠️host/🟦️.ts` (HR2b2j/HR2b4f). Neither exists in a solo overlay, so `repo tools verify rust` exited 75 after 90 s there (reproduced in proof3 overlay: `Cannot find module .../📒️ledger/🟦️.ts`).
- At land both providers are already in CM2i `after` (CM2f directly, HR2b2j through HR2b4f/JH2b10), so the queued CM2i needs no change; a stage cannot ship another stage file. For the solo proof I built proof6 = proof3 + the ledger and classes files of CM2f (real files, bases null): `repo --help` exits 0 in 1 s in its overlay, the needs check passed (rust found) and cargo test of `🧿️companion/🦀️.rs` (the cargo target that mounts `🧪️tests/⏱️tick/🦀️.rs`; the tick file itself is no test target: "Could not verify a Cargo test target") started.
- The cargo test compiles the whole CLI crate in a cold overlay: after 2660 s it was still compiling; result not in yet. Rerun when MR1a lands or in a warm overlay: `repo stage test /Users/ueli/semio-wave-sp/1206/CM2/proof6 -- <scheduler>/🧪️tests/🧿️companion/🦀️.rs`.

## Update 13 (12/06)
- CM2a2 re-export list extended in place (`chargedHostMegabytesV1`, `committedHostMegabytesV1` from `./🏠️host`; `hostServiceWaiterV1` from the law): chain-overlay tests 29 pass, 1 fail (charge test "admitted before ramp", fails on live too); precheck OK.
- CM2o (Rust twins of ledger charge/rank and write-target classifier, mounted in the host-capacity companion tests, fixtures + Python oracles) staged at `CM2/o`, after CM2f,CM2i,CM2m, precheck OK, NOT queued: the twins cargo test needs the warm overlay of proof6 once the companion test (rust7.log, detached) is done.
- CM2i rebased onto the `--tip CM2i` dump: schema, tick.rs and tests tick.rs merged (both appended tests kept); precheck still `chain-conflict:🗓️scheduler@HR2b4f` although CM2i scheduler base == tip content, with and without the train log. HR2b4f merge is the one that is marked failed for its dependants; HR2b4f owner must restage or the precheck core explain `failed[(p,h)]`.
