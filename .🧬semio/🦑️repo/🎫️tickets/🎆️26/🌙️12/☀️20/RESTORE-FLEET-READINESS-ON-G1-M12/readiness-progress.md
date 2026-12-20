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
