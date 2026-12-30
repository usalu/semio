# Closure Regression Test Status

Added closure-vectors.json and closure-regression.test.ts in this ticket. The cases compare the closure result with a Babel parser oracle for an import and a runtime URL asset, using disposable files below the ticket generated folder. No production source was changed.

The repository MCP test-file call timed out after 300 seconds while tooling waited for capacity; its capacity grant and test process were no longer present when checked. A subsequent repo test-file call exited before running the test because the live checkout could not import leaseTimeoutHolderOfV1 from the leases/order module. This is not a test result. Retry through the repository test interface once the replica has completed applying its backlog and the live tool imports. The test should initially fail on the runtime URL case, then pass after the closure fix.

The test now creates a unique temporary directory inside the ticket generated folder and removes only that directory. At 15:52 the readiness beat refreshed briefly, but the sidecar log shows repeated startup failures on the missing leaseTimeoutHolderOfV1 export; a fresh beat alone is not readiness. The fleet still reports the old readiness record. The replica remained live and its most recent status reported 127,994 incoming paths, down from 132,091.

At 15:56 the fleet readiness result changed to replica-catching-up. The replica process and readiness process were both alive with fresh local heartbeats, and the incoming queue was 125,732. The earlier stale readiness record therefore no longer describes the first reported blocker, but setup and scheduler registration are not yet proven. The local leases/order file still lacked the export that prevented the test runner from loading.

At 16:04 readiness reported supervisor-code-stale. The agent log showed that its changed live closure could not yet load growJavascriptDependencyImageV1, so it kept its previous code and scheduled another check after changes. Replica PID 46555 remained alive with a fresh health record; the incoming queue was 121,909. No additional restart was issued while catch-up remained active.

At 16:12 the previously observed replica PID 46555 no longer existed. The installed launcher had already started a replacement, PID 9711; its health record was fresh and showed follow verification. This is evidence of an automatic restart, not yet proof that the restart cause is fixed or that catch-up completed. The read-only conflict audit remained queued behind managed capacity.

At 16:17 the fleet result advanced to native stage 1/6. The displayed failure text is from an older attempt; the local running record identifies a new native attempt, PID 24791, supervised by PID 13245, both confirmed alive. Its current log says it is installing the native repository command. The attempt has not yet finished or established readiness.

At 16:19 the same native attempt PID 24791 was alive. Its child PID 25009 was reported by repo doctor as waiting for capacity; the capacity record showed it requesting grant growth to 2,048 MiB. Another repo-mcp install was actively using CPU. No stage failure was inferred from the quiet log and no process was interrupted.

At 16:19 the live native log resumed: one promotion reported that the local leases/order module lacks leaseTimeoutHolderOfV1 and no sealed snapshot was available for that entry (exit 75), then a dependencies promotion requested memory growth from 276 to 2,048 MiB. The native stage process remained alive. This is progress output, not yet the terminal stage result.

At 16:20 native attempt PID 24791 was still alive and its log was advancing through parser-source listing and metadata inspection, after the earlier grant wait. It had not produced a terminal result. The separate conflict audit remained in the managed capacity queue.

At 16:20 native attempt PID 24791 remained alive and advanced through dependency frontier planning to source admission. Its log continued to update. The separate conflict audit remained queued for memory.

At 16:21 native attempt PID 24791 was alive. Its log showed the Python dependency sync resolved 114 packages, checked 111, and the nested repository command exited 0; the overall native stage had not yet reported a terminal result.

At 16:22 the native attempt was waiting for a repository install, with periodic progress notices. Repo doctor showed a repo-mcp install process waiting for capacity. The stage and the separately queued audit were left in place.

## Native Attempt Stopped at 16:33

The readiness supervisor stopped native PID 24791 with SIGTERM for its 600-second stall policy. The native log was still printing repo-install waiting messages every ten seconds through 730 seconds; the final line says the install was cancelled. The timing record classifies attempt 2704 as stalled. Readiness subsequently reported replica-catching-up. Investigate whether these waiting messages count as watchdog progress and whether capacity-queued children are distinguished from a genuine stall before changing the supervisor.

## Watchdog and Installation Holder

The readiness process-tree watchdog explicitly treats fresh recognized capacity-wait lines as live, but ignores generic repeating wait messages. The native stage was waiting on the repo reinstall single-flight lock; its caller printed the generic message through 730 seconds and did not print the install-holder queued or stalled diagnostic. The current reinstall flight emits those diagnostics only when its holder classifier reports queued or stalled. Therefore the recorded stall alone does not establish that the holder was idle: the holder and stage may have different process trees. A robust fix must verify holder ownership and actual holder progress or admission state, retain a bound and cancellation, and not treat an unchanging heartbeat as proof of progress. The observed installed binary may differ from the partially replicated source.

## Readiness at 16:42

The fleet readiness query reported `loop-failed`. The readiness heartbeat was fresh, but that alone does not establish a successful loop. A read-only local mesh-log command could not load its entry point because the live ancestry/native module did not export `windowsFileTimeUnixMillisecondsV1`; this is another observed source-closure inconsistency during replication, not proof of the loop failure cause.

At 16:43 the fleet worker detail identified the readiness role exit as the missing `windowsFileTimeUnixMillisecondsV1` export from the local ancestry/native TypeScript module. The local file hash was `446b5940058d7a14d16213af85e4c4d7e35f3ccb63575b35b0207ed150e2ffd0`; no matching path appeared in the bounded local conflict ledger or unpublished-edit log. The daemon was live and reporting follow verification, and the mesh read command itself failed on the same missing export. A current authoritative remote version has not yet been compared, so this does not establish whether the file is a stale replica or an independently inconsistent shared change.

At 16:45 a streaming search for the encoded ancestry/native path in server snapshot `1797726897707-000000-g1-server.json` found no entry. This is a historical snapshot, not proof about the latest journal. At 16:46 replica status showed PID 9711 running, the store reachable and 108,904 incoming paths queued; the previous comparable count was 112,205.

At 16:47 the live ancestry/native module changed to SHA-256 `0bbadf4f3b5925f1accbc2322e4f0ec5dc2d10e4d6d530a254aabb528b0aaacc` and now exports `windowsFileTimeUnixMillisecondsV1`; the prior observed version did not. No agent edit was made to it. Readiness still reported the prior loop failure; its recovery is not yet verified. A new read-only fleet mesh request is live and waiting on a capacity grant.

At 17:13 the replica daemon was alive and synchronization remained disabled with `intent: deliberate`; the mesh schema defines that intent as staying off and not automatically healed. The actor and reason remain unknown. A new native stage PID 29862 was alive, printing periodic install-wait messages, but this does not establish progress of its separate install holder. No sync switch was changed.

## Source of the Synchronization Pause

The local mesh `gate.jsonl` records successful `sync-off` calls from `g1-server`, including 23 in the ten minutes before 17:33:34 UTC and one at 17:33:33.990 UTC. This is an actively repeated remote control action; the log does not state its reason. The local switch was not changed by this investigation. Turning it on without coordinating with the active controller would not resolve the underlying conflict and could expose unverified local and remote versions.

At 17:36 the mesh gate audit recorded, over the previous 30 minutes, 70 successful or attempted server `sync-off` calls alongside 2,704 `read` and 1,516 `listing` calls from g1-server. Sampled read responses covered worktree source and package files. This is evidence of active remote inspection during the deliberate pause; the audit does not identify its objective or establish preservation completion.

## Synchronization Resumed at 17:37

The local gate audit records a successful `sync-on` from g1-server after its repeated `sync-off` and inspection calls. At 17:39–17:40 replica status confirmed synchronization on, daemon PID 9711 alive, and approximately 100,556 incoming paths queued. The local promotion bound and lock-start changes still existed at the first check after resume. Rechecking the 13 previously inventoried local versions found ten still matching live files and three different; the latter were previously found hash-matching in retained local files, but must be rechecked after convergence. The server action does not itself prove a complete preservation audit.
