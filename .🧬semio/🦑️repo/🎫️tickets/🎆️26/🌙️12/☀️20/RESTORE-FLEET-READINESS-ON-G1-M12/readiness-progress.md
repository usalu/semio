# Fleet Readiness Progress

At 2026-12-20 17:50 UTC, g1-m12 remains in repo-mcp stage 2/6. Run 20261220T172627923Z-78343-vflx2u is alive and continues emitting compiler artifacts from snapshot 2aba05853cf2. Its previous attempt failed a compiler-captured Source boundary check; the current attempt has passed the earlier unstable snapshot rejection but has not finished. Do not interrupt a progressing build or report the worker ready before the fleet readiness command confirms scheduler registration.

The full trampoline suite run 20261220T174035074Z-35093-58gzmb ended without a final test summary; all cases reported before its termination passed. The following named fleet launch case was not reported, so the complete suite remains unverified. A separate diagnostic invocation was cancelled while waiting for capacity to avoid competing with readiness. Targeted retry and exact-source results are recorded in the associated reports.

Fleet status still reports the duplicate OS hostname; hostname apply found the macOS LocalHostName already correct. The shared fleet host advertisement change needs verification after fresh registration. Preservation audit and outstanding replica and source boundary concerns are documented in the associated reports.

At 18:04 UTC the same build is still running and has emitted nearly 400 compiler artifact records. The readiness watchdog uses progress and stall tracking, with an absolute ceiling; previous stall stops alone do not prove this active run is stalled. No watchdog configuration was changed. The macOS hostname command checks and sets LocalHostName, while the duplicate warning refers to an OS hostname label; verify the latter after the status service registers with updated shared code.

At 18:41 UTC the same readiness attempt remains running. The check build produced 615 compiler-artifact records and compiled the replica daemon without an error, then started the CLI release build, whose compiler activity counter continues to advance. No scheduler-ready result or full trampoline-suite verdict exists yet.

At 18:50 UTC the same setup PID remains live in CLI release compilation. The warden reported normal memory pressure and about 6.8 GiB available; the detailed memory reader timed out, so its empty run totals are incomplete. Fleet host telemetry reported CPU around 48% and nominal thermals. Other jobs remain active and were not interrupted. The latest why-not-ready result still reports repo-mcp stage 2/6 and cites the previous attempt’s Source-boundary failure, not a result of the current attempt.

At 18:54 UTC an isolated Bun test diagnostic through the registered repo tool again required a 2048 MB snapshot promotion and waited for memory behind active builds. It was cancelled before test execution to preserve capacity for those builds; this is not a test result. The same setup PID remains live.

At 18:57 UTC the capacity report showed normal memory pressure, no suspended managed jobs, no deadlocks, and an active repo-mcp:install reservation. Other admitted jobs and queued requests remain present. This read-only report does not establish why the release compiler is slow, so no unrelated workload was stopped.

At 19:01 UTC, inspection of the native-build diagnostics confirmed that cargo:release-compiler:N counts newly built compiler-artifact records with output files, excluding fresh cache hits. Its rise to 449 is direct evidence of release compilation progress, not an elapsed-time heartbeat. The active setup PID remains live; the denominator and final result are not yet known.

At 19:35 UTC, the release Cargo child exited and its parent progressed through artifact capture to repo:release-source. The root setup process was still alive; no terminal installation result or scheduler readiness was observed. A read-only native process-tree inspection identified the final cargo rustc wrapper before it exited; no process was stopped or altered.

At 19:38 UTC, run 20261220T172627923Z-78343-vflx2u finished with exit code 0 after building and installing the current repo-mcp stage. Immediately afterwards why-not-ready still showed stage 2/6 and the prior attempt failure; wait for the readiness service to consume the result and verify later stages and scheduler registration.

At 19:40 UTC the readiness loop was observed running a new repo-mcp stage (root PID 84718, run 20261220T193920483Z-86361-uje31w). Its source-settle gate passed and its current-tree snapshot promotion is waiting to grow a 263 MB reservation to 2048 MB. The prior successful 17:26 run did not update the readiness record; do not infer stage completion from that success.

At 19:42 UTC the active readiness attempt had waited over 200 seconds for promotion memory while other managed jobs held capacity. It remains alive. Blocker g1-m12-1068 records this delay; no evidence yet proves unfair scheduling or a permanent deadlock.

At 19:44 UTC the capacity queue implementation was inspected read-only: growth and upgrade waiters are excluded from the head-of-line predicate, and a growing waiter does not set the generic barrier; class-specific holds-back and growth-deadline logic also apply. This explains why a displayed zero-ahead growth wait alone does not prove a deadlock or identify a safe scheduling change. No capacity policy or other owner’s grant was altered.

At 19:46 UTC the first door publication reached its configured 300-second 2048 MB deadline and logged SEMIO_PUBLICATION_DEFERRED, then attempted the last sealed snapshot and began promoting a preflight kernel. The readiness policy has explicit deferred-publication recognition for an exit-75 stage and a later retry; the current stage has not yet exited, so its final disposition remains unproven.

At 19:49 UTC the same readiness attempt reported that several kernel promotions reached their 300-second 2048 MB deadline. It then entered the install fallback and was waiting for a 2048 MB run grant. The root process remains alive; the attempt has not yet returned a status and has not established readiness. No capacity thresholds or other jobs were changed.

At 19:54 UTC the fallback remained queued in the generic run capacity gate. Source inspection confirms the adoption-only path stages and verifies a green payload and `requireGreenAdoptionV1` refuses rather than compiling when no candidate works, but this inspection does not measure its peak memory. Do not lower the run reservation without a separately validated admission profile and end-to-end test.

At 19:58 UTC, why-not-ready reported lease-held. The local readiness lease named live owner PID 90279; another live ready-loop PID 10458 published the observing/refusal record, while stage wrapper PID 84718 remained live. The original supervisor PID 75571 had exited, but the live lease holder was watching the stage. This is not a stale lease to delete. Blocker g1-m12-1069 records the competing status publication; lease-owner-scoped publication and handoff need a tested fix.

At 20:01 UTC, inspection of the status writer showed that ready.json updates are queued asynchronously and may publish after the caller returns. The existing two-runner test checks non-overlap but permits the observing runner’s lease-held update, and does not assert which runner owns the shared status. A correct fix must cover queued writes and ownership transitions, not only suppress one synchronous update. No live lease or process was modified.

At 20:17 UTC the 19:39 repo-mcp install run finished successfully with exit 0 after adopting green generation 88211c227b2c. A new stage began at 20:18 with launch digest 151ad5c39068, different from the earlier launch digest 3e9efbbe2e40; therefore the install success alone does not establish completion for the later input. The new stage promoted its door and is awaiting a run grant. Its recorded launcher PID 39277 and a subsequently recorded lease PID 3862 were absent at 20:19, while wrapper PID 3735 was live. Ownership and a final stage result must be observed before changing the lease or declaring success.

At 20:22 UTC the second repo-mcp install run (20261220T201810702Z-3982-dr8fe4) had exited 0, but its wrapper and recorded readiness agent were no longer alive and no completion had been recorded. The daemon remained running, with synchronization off and build-agent waiting for a healthy daemon. The mesh gate audit identifies the cause of the sync switch: peer g1-server successfully invoked sync-off at 20:17:15 UTC; .cache/f/sync.json records enabled=false and intent=deliberate. Preserve this externally requested pause and the queued changes until its purpose is resolved (g1-m12-1071). The daemon also refused its boot update because source and installed programs are both version 56 but differ in relativeImportsV1; g1-m12-1070 tracks validation and versioning. The evidence does not establish that the boot refusal caused the health failure.

At 20:24 UTC the entry last-good test was started as run 20261220T202413428Z-19582-grxvsz and waited for capacity. Inspection of its language-agnostic import fixture found that it covers spaced imports and re-exports, but not the no-space export/import syntax changed in live boot version 56; a pass alone cannot validate that particular change. The server-requested sync-off remains deliberate, so no shared source was modified while disconnected.

At 20:24:32 UTC the server issued sync-on; at 20:25 replica status reported synchronization on and build-agent PID 21355 running. The 834 incoming items reported at that observation still need to drain; the earlier convergence checkpoint predates catch-up. The agent adopted the already-ended stage and then observed its own inputs change. The boot test was cancelled before execution to release capacity for readiness (exit 130, no test result). Blocker g1-m12-1071 was resolved only for the server pause, not for overall readiness.

At 20:27 UTC the new repo-mcp stage wrapper PID 25667 and ready loop PID 21706 were alive; the run had promoted runtime and current kernels and was promoting utility. Replica status showed synchronization on, incoming queue 815 (down from 834 at 20:25), and a newer convergence checkpoint, but no verified source sweep yet. The conflict ledger still contained 13,687 rows with no local-origin winner or loser recorded after the server resumed synchronization.

At 20:29 UTC the server retained the same import fixture as the local file (SHA-256 86ec75dc9cd7da18d1b03e2816d66f7b0b1070bce92dd014f4f39e6f2dd45122). Its Python oracle uses the former whitespace-requiring regular expression and would also need correction for no-space syntax; it uses only the standard library, so it is not the required third-party implementation comparison. A new fixture and a genuinely independent parser oracle are needed before releasing the changed boot program.

At 20:50 UTC the capacity report showed the readiness install queued for 2,048 MB, the project test queued behind it, and the background promotion PID 42281 queued behind both with no grant. Eight other grants were live, including interactive services and an MCP staging build; the scheduler reported no deadlocks. Its release estimate is predictive, not a completion guarantee. No other session or reservation was stopped.

At 21:14 UTC run 20261220T202623902Z-25821-9vtple completed the repo-mcp install with exit 0 after receiving capacity and adopting a green generation. The readiness service immediately began another repo-mcp attempt, wrapper PID 20157 / run 20261220T211513661Z-20439-8f0oda, with launch digest 78ac23c20f6e; it is alive and waiting for promotion capacity. The prior successful command has not yet been recorded as completion for the newer inputs.

At 21:16 UTC the readiness promotion reported holder PID 11471. A read-only native process ancestry check identified it as a descendant of our own boot test run 20261220T203242755Z-45324-8zwmnb, waiting to grow its reservation. That diagnostic was cancelled through its own session before test execution (exit 130); the holder and test parent exited. The live readiness run then acquired its 2,048 MB reservation and started promoting kernels. The boot test still requires a later run; no other process or session was stopped.

At 21:18 UTC the current repo-mcp attempt found no compatible green generation and waited for g1-m16’s green-heal claim 2. g1-m16 reports setup ready, but its log shows an earlier heal build waiting over 650 seconds for the repo install, a stalled stage stopped at 21:13, and claim 2 again waiting for the repo install. A fleet leases-status request to g1-m16 itself timed out in its execution queue. The install-lock holder is not yet identified; do not kill or remove it on inference. Blocker g1-m12-1076 tracks the coordination issue.


## 21:28 UTC follow-up

The active repo-mcp stage wrapper PID 20157 and readiness lease owner PID 51198 are alive. The stage is still waiting in its neutral build after 620 seconds. The most recent `repo fleet why-not-ready g1-m12` reported stage repo-mcp 2/6 and included an earlier source-boundary error; it did not report readiness. The g1-m16 green-heal claim remained building, attempt 2, and its latest line reported waiting 540 seconds for the repo install; the identity of that remote lock holder has not been established. g1-m16 itself still reported ready.

The replica lock Rust test run `20261220T205835145Z-38293-x9hqrq` successfully promoted its source snapshots and then waited for the Rust managed-tool query. Capacity status showed that query waiting for 512 MB, with the host below its memory floor and other users’ jobs active. The test has not completed and is not a pass. A diagnostic mesh-log call that was itself waiting to promote was cancelled, releasing its resources; no other user process was stopped.


At 21:30 UTC g1-m12 stage wrapper PID 20157 was still alive, and the neutral build reported 740 seconds elapsed. The g1-m16 published readiness record separately showed its refreshing repo-mcp stage waiting 290 seconds for the repo install, while its green-heal attempt 2 reported waiting 740 seconds for the same machine-wide install. These are two observed waiters; neither identifies the lock holder. Current green-heal decision code explicitly avoids waiting on a claim from its own origin, so a same-host cycle is not established by these observations. The Rust test run remained live with no result.


The g1-m16 published containment log from 21:25 UTC listed two other processes with cache leases (PIDs 62765 and 68893), but did not identify either as the repo-install lock holder. An earlier stage wait was cancelled by that worker’s own stall watchdog at 21:13 after 610 seconds. The older `ready-wedge.json` was timestamped earlier and is not evidence that the present loop is wedged.


At 21:33 UTC the g1-m16 green-heal claim 2 ended cancelled because its role stopped. The g1-m12 repo-mcp stage remained alive and advanced: its log showed snapshot copy progress through 189,653 files and a 1,812 MiB snapshot seal, then Cargo activity. The readiness check reported the memory guard holding readiness; this is not yet a completed build or scheduler registration. The queued Rust test remained live without a result.


At 21:35 UTC, the same live stage advanced beyond snapshot capture and source configuration into Cargo compilation, with compiler artifacts appearing in its log. It has not yet exited; the Rust lock test remains live and has not produced a result.


At 21:42 UTC `ready-publication-race.mjs` reproduced, in a ticket-generated synthetic directory, a delayed rename by an old owner overwriting a newer owner’s publication after ownership changed. It demonstrates why checking ownership before an asynchronous write does not by itself fence publications; it does not reproduce or prove the live service’s exact interleaving. The production writer queues and asynchronously renames per process, so a complete fix must cover cross-process ordering and queued writes, not just suppress the observer branch.


At 21:42 UTC a readiness query reported lease-held. The shared receipt was written by live observer PID 36034 while the local lease named live owner PID 25761, confirming the multi-runner publication issue remains active. Its message contained a blank process identifier. The generic observe decision branch formats lease-held without the schema holder field; the separate acquire-race branch supplies it. Supplying the field alone would not fix the cross-process publication race.


At 21:47 UTC g1-m02 reported ready and registered, but a named remote test request first tried to promote a local command snapshot, reserved 421 MB, and waited to grow to 2048 MB on this memory-constrained host. The request was cancelled before dispatch to avoid competing with readiness; no remote test was run and no test result is implied.

At 22:32 UTC the lock test run 20261220T205835145Z-38293-x9hqrq was canceled after waiting over 90 minutes for the managed Rust tool check; it produced no test result and was bound to snapshot 97fd81db450a. This releases its reservation for the live readiness build. The native status reports sync enabled and converged, with the daemon running and a verified trust timestamp. At the same time why-not-ready still reports repo-mcp stage 2/6 and the prior undeclared source-read error. These do not prove scheduler registration or conflict integration.

At 22:40 UTC fleet status reported that g1-m13 had restarted after two errors building green-generation. The current local source was bundled with Bun 187 modules and no errors in run 20261220T224054412Z-9296-y1m3lg. This does not identify the peer error, prove its source snapshot matched, or verify its runtime. Fleet status also reported an older g1-m04 missing Rust diagnostics module; the current local path attribute and target file are present. No peer was altered.

## 23:33 UTC

`repo fleet why-not-ready g1-m12` reported the loop working in repo-mcp stage 2/6 and cited the prior outside-source failure; it did not report scheduler registration. The active install run 20261220T211513661Z-20439-8f0oda still reports running and progresses through release compiler activity. The source snapshot predates subsequent repairs, so its completion alone cannot validate the current tree. `repo replica status --json` reported sync enabled, daemon running and converge status `converged`; this is not evidence that all retained historical conflicts have been semantically integrated. No other process was stopped.

A read-only attempt to inspect retained files on g1-server required promoting a fresh command kernel and waited for 2 GiB while the active install held capacity. The request was cancelled before it reached the peer (run 20261220T233454550Z-32184-u506gl, exit 130) so it did not compete with readiness. The nine historical unavailable remote versions remain unresolved.

## 23:49 UTC

The install process 20439 and Cargo child 82722 were live. A read-only native process-tree and CPU sample showed Cargo mostly idle with a changing Bun rustc-wrapper child. Its crate argument changed from `semio_framework_diagnostic` at 23:49:06 to `semio_framework_repo_workspace` at 23:49:34, evidence that the build is advancing through distinct units despite a long quiet interval in Cargo output; it is not proof of success. Capacity reported normal pressure and an active install grant. The Cargo descriptors include a jobserver FIFO and numerous build lock descriptors, which alone do not identify a deadlock or an abandoned lock. No process, token or lock was altered. Scripts for these read-only observations are retained in this ticket.


At 2026-12-21 00:43 UTC, one readiness query could not read the fleet store; a direct read of the g1-m12 readiness record succeeded and the next query reported repo-mcp stage 2/6 still working, with the previous source-boundary failure. The installation process remained alive and its log continued advancing through release compiler units. The local sync switch was absent (enabled); health reported store ok and verification in progress. This does not establish readiness or a successful current-tree build.


At 00:45 UTC the ticket script `ready-writer-order.mjs` exercised the actual `createReadyStoreWriterV1` with injected storage operations. Holding the first rename beyond its 20 ms deadline, publishing a second value, and then releasing the first produced `{before: new, after: old, renames: 2}` (run 20261221T004508385Z-47449-2rkfzm). This demonstrates stale overwrite within one writer, independently of the already observed competing-process publication issue. The injected storage models a delayed successful rename; it does not prove that exact interleaving occurred live. A complete fix must preserve bounded operation behavior while fencing both delayed same-process writes and cross-process ownership handoffs.


At 00:46 UTC source inspection found a separate potential lease handoff race: `renew` and `release` read the owner and later rename or remove `lease.json`, while takeover removes and recreates that file under a separate takeover directory. A process suspended between the owner check and its mutation could overwrite or remove a successor lease. This is a source-level interleaving, not a confirmed live event; it is tracked as g1-m12-1101. Any status-fencing design must also account for this ownership race. Existing store-writer tests already cover delayed local rename after temporary-file removal; the injected delayed-operation diagnostic models a store operation that has captured its input before removal, not a measured SMB behavior.


At 00:47 UTC `ready-lease-handoff.mjs` exercised the current extracted `createReadyLeaseV1` and actual lease verdict against real files in a ticket-generated directory, injecting a successor takeover at the two critical filesystem calls. In run 20261221T004724194Z-58112-v28bhp the successor acquired `own`, after which the old renew replaced it with `old`; separately the old release removed the successor lease. This proves these forced interleavings in the implementation, not that they occurred on the live machine. A repair must preserve crash recovery without evicting an in-progress live holder, and must cover both mutations and publication.


At 00:48 UTC the existing `preparePersistentPhysicalLockV1` interface was tested on this macOS host. Two handles to a ticket-generated lock gave `{first:true, overlap:false, after:true}` (run 20261221T004832183Z-63431-h4x3b7). In a second run, a separate test child acquired the lock; a contender was refused until that child was killed, then acquired it (20261221T004849151Z-64827-wqlmvf). This is a promising crash-release primitive for serializing lease mutations, not a complete status publication fix or proof for Windows/Linux, and old running processes do not participate. No live fleet process was killed.


At 00:49 UTC the g1-m12 install remained live, the local sync switch was enabled, and why-not-ready still showed repo-mcp stage 2/6. Fleet status returned an incomplete workers section with zero idle workers, so it did not provide an available offload target. The current local green-generation entry point bundled 187 modules successfully (run 20261221T004930499Z-68156-x7fkyq); this does not explain the separate g1-m13 service build error or establish its source version. Its shared readiness record instead currently shows a prior `unrestorable` green-generation failure.


At 00:50 UTC the install PID 20439 and Cargo PID 82722 remained live; a sampled wrapper was handling `semio_framework_capacity_estimates`. A lightweight rustfmt parser check requested through repo was queued for 512 MB behind earlier 4 GiB and 2 GiB requests, with reported spare capacity negative. It was cancelled by this task before obtaining capacity (run 20261221T005015461Z-71524-ggt3ak, exit 130) and produced no parse or test result. One fleet readiness query timed out reading the store; that is not a terminal stage result.


At 00:51 UTC the g1-m12 install remained live and readiness still reported repo-mcp stage 2/6. A direct read of the g1-server origin directory did not finish in about 20 seconds and was cancelled (run 20261221T005103693Z-75199-mnsuvo); it yielded no peer evidence. Local daemon health reported store `ok` but sweep `verifying`, with the old verified timestamp already beyond the freshness window. The live daemon still predates the walk-trust repair; neither this health report nor an earlier converge indication proves fresh verification of the full tree.


At 00:53 UTC the same install PID 20439 and run record were still live. The release-compiler activity advanced from 463 at 00:50 to 481 at 00:53. The readiness check continued to report repo-mcp stage 2/6 and the prior source-boundary error; no final build result is available.


At 00:56 UTC the same install PID and run remained live; release-compiler activity reached 494. Local health still showed store ok and sweep verifying with the old trust timestamp, and the latest readiness query continued to report repo-mcp stage 2/6. No build or test result was obtained.


At 01:00 UTC why-not-ready returned lease-held while install PID 20439 remained live and release-compiler activity reached 529. The local lease initially named exited PID 468, while the published status named live observer PID 11825. At 01:00:34 the lease changed to PID 11825, which was alive at the next check: the loop took over without intervention. The shared record still showed the earlier observing state at 01:00:48; this illustrates the already tracked publication problem, not evidence that the new lease is held by a different process. No lease or process was modified.


At 01:01:41 UTC the successor PID 11825 and install PID 20439 were alive; the lease wall time had advanced to 01:01:35 and the local ready beat was fresh. The shared record still contained the observer refusal published at 00:59:14, and why-not-ready returned lease-held. This confirms fresh local lease renewal alongside an outdated fleet-facing record; it does not identify whether the delayed update is a stalled store write, a writer ordering race, or another cause. No process or record was altered.


At 01:03:24 UTC the shared readiness record had caught up: it named current lease holder PID 11825, state `running`, stage `repo-mcp`, with no refusal, and why-not-ready reported the working stage again. The install PID remained alive; a subsequent process sample showed a different compiler wrapper than at 01:02. This recovery does not fix or explain the previously observed publication race and does not establish stage success.


At 01:04 UTC the repo capacity status showed the active repo-mcp install grant and five earlier waiting requests, including other tasks. It estimated insufficient memory for a 1.8 GiB request and showed queue-order waits; estimates are not completion guarantees. The install PID remained alive and compiler activity advanced to 549. No new managed test was started, and no existing task was interrupted.


At 01:06 UTC install PID 20439 remained live and its compiler activity advanced from 559 to 564 during a 45-second observation. The readiness query reported that the fleet store could not be read; it did not establish a terminal result.


At 01:06–01:07 UTC two readiness queries reported store unavailable; a direct no-follow scan of all 23 origin entries and lstat of g1-m12 then completed in 0.50 seconds with no errors (run 20261221T010712628Z-46631-80l6mi). A following readiness query returned the working repo-mcp stage. Current source has a named-origin fast path but falls back to enumerating the roster if that metadata read fails; the installed native binary may differ. These observations do not identify the intermittent failure or establish a network cause.


At 01:09 UTC the same install PID remained live and the compiler counter advanced from 574 to 575 during observation. The readiness check continued to report repo-mcp stage 2/6; daemon health still showed verification in progress with the old trust timestamp. Neither a build result nor fresh full-tree verification was obtained.


At 01:10 UTC read-only process samples of the same active install showed the Cargo wrapper change from `semio_framework_repo_cli_leases_command` to `semio_framework_repo_cli_fleet_command` over roughly 55 seconds. This is progress through separate units, not evidence that the install has succeeded.


At 01:19–01:21 UTC the same install retained live Cargo, wrapper, scheduler and rustc processes for the `repo` unit. Two read-only two-second samples showed rustc consuming roughly 48 ms CPU in each; the compiler counter remained at 613 while the unit ran. This confirms activity but does not explain the low sampled CPU rate or establish a deadlock. No process was interrupted.


At 01:21 UTC the build watchdog reported no output for over two minutes with seven child processes but explicitly had not cancelled them; rustc had shown CPU use in consecutive samples. The capacity status reported normal pressure, about 3.5 GiB swap in use and earlier queued work, with no suspended subjects. These are observations only: they do not establish the reason for the slow unit or predict its completion.


At 01:22 UTC a read-only macOS libproc query reported the current rustc, its build scheduler, wrapper, Cargo and install PIDs in process status 2 (running/runnable), with their expected parent chain. This is not a measurement of useful compiler progress or proof that the unit will finish. The install run was still marked running, and the readiness query still reported stage 2/6.


At 01:23 UTC the same install and rustc were still live. The scheduler executable is the native-build admission crate’s `🚪️standalone.rs`; a source search of that admission subtree found no direct `SIGSTOP`, `SIGCONT`, `setpriority`, `nice`, `suspend` or `throttle` spelling. This narrow negative search does not rule out resource waits, indirect scheduling, or behavior in the installed snapshot, and does not establish a cause for the slow compile.


At 01:23 UTC a read-only macOS thread inspection of rustc PID 95423 reported a runnable thread named `lto cgu.0.rcgu.o`, while its main and control threads were waiting. This identifies link-time optimization activity within the current unit; it does not prove a completion time. A follow-up attempt to derive thread CPU deltas produced a negative counter difference and is not used as evidence.


At 01:25 UTC rustc PID 95423 had exited and the compiler counter advanced to 614. A new Cargo wrapper was handling `repo_dispatch`; the parent install run and PID remained live. This indicates advancement beyond the long optimization unit, but not its isolated exit status or overall installation success. Sync remained enabled.


At 01:27 UTC the install advanced past the Cargo child into `artifact-capture` for the release repo and then `repo:release-source`; the parent run remained active. The most recent local fleet attestation reported its event source `live` with zero misses, about 12 seconds old. These observations do not prove installation success, current-source verification or the changed daemon’s runtime behavior.


At 01:29 UTC the same live run moved from release artifact capture into `build:implementation-source` and a `repo:install` child. The parent still reported running. This is progress into installation, not an exit result or current-source validation.


At 01:29–01:34 UTC readiness and graph roles repeatedly failed to import `host-capacity/🏆️published-grants/🟦️.ts`, which remained absent locally while the live readiness file imported it. Sync was enabled and the long-running install remained live. A related round-11 ticket describes the authored module as part of a coordinated landing, but its scratchpad is not present on this machine. A scan of 237,889,563 bytes of currently retained fleet journal segments found no `published-grants` path (run 20261221T013319042Z-62821-53rn6e); compacted history and peer worktrees were not covered. A g1-server mesh read was cancelled while waiting for capacity before dispatch (20261221T013250050Z-60595-9oau8o). No replacement or import removal was made, to avoid overwriting the concurrent landing or fabricating its behavior. Blocker g1-m12-1105 remains open.


The install run 20261220T211513661Z-20439-8f0oda completed at 01:34:17 UTC with exit 0. Its stage exit receipt independently records exit 0 and the stage supervisor has exited. This was the older captured source and does not validate subsequent changes. At 01:35–01:36 the readiness loop still reported `loop-failed`, and a fresh Bun bundle of the current ready entry failed to resolve the absent `published-grants` module (run 20261221T013549429Z-72803-iutdch). A second g1-server mesh read acquired 421 MB then waited to grow to 2048 MB behind other tasks; it was cancelled before dispatch to release its promotion lock (20261221T013507830Z-70265-j3gx6b). No peer files were changed.


At 01:36–01:38 UTC the missing published-grants module remained absent with sync enabled. The repository MCP mesh read did not return during a bounded wait and was cancelled; a subsequent capacity query showed no remaining task-owned request. A direct invocation of the installed repo binary also waited for command capacity and was cancelled before dispatch (20261221T013800257Z-79896-zshafg). Neither yielded peer contents. The current ready entry’s Bun bundle independently failed on the missing import; the older install and stage exit records both show success.


### 2026-12-21 01:50 UTC: module arrival and stage restart

The previously missing published-grants TypeScript module and its schema, Python implementation, and test arrived through the shared tree. The ready entry bundled successfully (4,108 modules; run `20261221T014522043Z-9563-pfxcb8`), which checks import resolution but is not a managed test. The loop moved from `replica-catching-up` (72 checkout events at 01:45) to a running `repo-mcp` stage by 01:50. Its new stage is waiting to grow its memory reservation from 421 MB to 2,048 MB; the capacity message reported seven running and one ahead. At 01:50 the attestation again reported 97 checkout events while the already-started stage was running. The native status snapshot at 01:46 reported 870 manifest differences under `queue.incoming`, which is a different diagnostic from the attestation checkout queue. Neither establishes complete conflict reconciliation or trustworthy verification of the full tree. The preceding successful install used an older captured source and does not establish that the current stage passes.

At 01:51 UTC a read-only capacity status showed the current stage tooling freshness check waiting for a 2,048 MB reservation, 720 MB short, behind a graph-service request; other active reservations belong to ongoing work. No unrelated process or reservation was stopped. A source inspection confirmed that the busy-promotion retry, its fixture tests, and exact-source receipt checks remain in the shared tree after the latest landing; that inspection is not execution of the current managed suites.


### 2026-12-21 01:58 UTC: readiness supervisor handoff

The original readiness supervisor PID 9734 no longer existed, while the same `repo-mcp` stage PID 23390 remained alive with no exit receipt and its tooling freshness check still queued for memory. A new readiness lease was held by live PID 59882. The published readiness record still named the old supervisor at the observation time; the stage record also still named 9734. The cause of the old process exit and whether the successor completes adoption are not established. No lease, process, stage record, or other work was removed or restarted.

At 03:05 UTC the original stage wrapper PID 33631 had been reparented to launchd after supervisor PID 23363 exited. The live fleet ready record named supervisor PID 37064 and explicitly said it adopted the existing repo-mcp stage without restarting it; PIDs 37064, 33631 and the waiting install PID 81376 were all alive. The stage exit file was absent. The reason for the earlier supervisor exit was not established, and the install remained at the memory gate. No restart was issued.

At 03:03–03:05 UTC the adopted supervisor logged repeated event-loop stalls of 24.6–29.2 seconds. A two-second macOS sample at 03:06 of PID 37064 found the main thread in synchronous `stat`, `openat` and `read` system calls; symbols did not identify the JavaScript function or file path. At 03:07 a separate open-file snapshot showed a `ready.json` temporary file on the shared store. The timings are separate observations, so synchronous shared-store work is only a candidate, not an established cause. The sample is retained in `🗑️generated/ready-sample-0306.txt`; blocker g1-m12-1116 tracks diagnosis.

At 03:08 UTC, current `runReady` source was verified to supply `createReadyStoreWriterV1` to its status publisher, so an open `ready.json` temporary file alone does not establish a synchronous main-thread write. Current readiness ports also read the shared `attest.json` synchronously for backlog and stall checks and synchronously enumerate a shared tree directory. Three independent read-only probes each of ready.json and attest.json took 280–990 ms and 966–1482 ms respectively (run `20261221T030823153Z-60664-bquqyb`), much shorter than the reported 25–29 s stalls but evidence that individual store reads can be slow. The exact sampled call and its path remain unproven. The built-in JS stack profiler requires `SEMIO_STALL_PROFILE=1` at process startup; the live stage was not restarted to enable it.

Current `runReadyV1` source calls the synchronous replica backlog and stall readers only when `ports.inflight()` is null. Since an adopted stage was reported at sample time, those readers alone are not established as the cause of the sampled stall; source and sample may also differ across process generations. The synchronous shared tree listing is another candidate, but its execution at the sampled instant is unproven.

At 03:25 UTC the original repo-mcp stage advanced from `door.capacity` into `source.served` and its build child was running. Its log examined green candidates, waived their differing contract files for fallback, and then rejected candidates 2886ec299c05 and 3669c9c53d83 because their payloads did not satisfy this machine's signing requirement. The stage had not yet reached a terminal result; no signing or admission requirement was changed.

At 03:26 UTC the original repo-mcp command log ended with exit 0 (run 20261221T021516850Z-33781-f2dhqt). Its wrapper and exit record were subsequently removed, but the latest local readiness state did not contain a repo-mcp stage completion and still retained the earlier failure; the timings file did not show a new successful repo-mcp row. The reason attribution was not recorded is not established. The sidecar log reported a code-change restart at 03:28 and logged `stage repo-mcp starts` at 03:30:54, but at 03:31:11 no new running.json or live wrapper had been observed and a child of the live supervisor was defunct. Do not equate the old command exit with current readiness or start a duplicate while the supervisor is alive.

At 03:32 UTC a new `running.json` identified repo-mcp wrapper PID 49784 started at 03:31:27, and both it and supervisor PID 45188 were alive. Its log reported a signing rejection for one green candidate and then `no usable green generation ... compiling the live tree`; the build child was still running. This confirms a new live stage, not its eventual result or that its source capture includes all pending changes.

At 03:33 UTC the active stage logged snapshot `ad07e5bacfa8`, 189,445 files and 1,812 MiB. A read-only comparison at 03:34 found its revision reader, recovery planner and readiness blocker reporter hashes equal to the current live files (run 20261221T033402640Z-54061-xqqsnu). This proves those three files are in that build snapshot, not that every executing sealed component uses them or that the stage succeeded.

At 03:34 UTC the active repo-mcp stage had admitted 595 of 595 source units and started Cargo compilation from snapshot `ad07e5bacfa8`; at 03:37 its process tree was still alive and emitting compiler artifacts. The replica attestation remained enabled but had 51 checkout items at 03:37. The two known filtered partition hashes were not listed among the queued blob digests, which does not rule out other pending versions of those paths. No forced reversion or competing managed test was started.
