# Fleet readiness on g1-m21

The machine is enrolled and its replica daemon and fleet mesh run. The store is reachable. Synchronization is deliberately disabled and rebaseline is pending. Replica status reported 1,516 incoming entries and 5,380 preserved overwritten files in .cache/f/lost. The unpublished-edits ledger contains local changes held against remote winners, and the conflict ledger includes an entry reported unretrievable. The readiness loop is stale.

The unretrievable conflict for keyboard.test.tsx recorded identical local and base hashes; the current file matches the recorded winning hash. This alone does not demonstrate a distinct local edit was lost.

On 2026-12-20 the pending ledger had 94 observations across 70 paths. `audit-pending.py` checks the recorded SHA-256 values against current files, the lost area, and the fleet blob store and saves verified recoverable content in the local generated pending-blobs directory. `pending-inventory.md` records the results. The peer search found one exact copy on g1-m03; g1-m18 timed out. Six distinct historical hashes remained unlocated before further investigation. The ledger is historical, not a list of six proven current edits.

The receive-only rebaseline marker was requested by heal-g1-m22. Its tests describe preserving differing bytes in lost while preventing stale publication. At 21:12 UTC sync-on was requested through the fleet gate, but g1-server repeatedly sent sync-off every roughly 20 seconds, including immediately afterward. Gate logs establish the caller and the replica returned to paused. Do not fight the coordinator's pause: identify and resolve its reason first. The quarantine was not confirmed or released. Replica verify was started read-only and remained running without output at the last observation.

At 21:15 UTC `restart-ready` ended with a typed failure: no new build agent was alive 30 seconds after the previous agent ended. `fleet why-not-ready` still reported a stale readiness loop. The switch remains under the coordinator's active control.

The build-agent log shows that the restart stopped a worker with three jobs in flight, which were reported cancelled. The log does not establish whether the scheduler retried them. Do not retry the restart while the replica is paused. At 21:19 UTC the daemon remained live, rebaseline remained pending, synchronization remained off, and the build-agent sidecar was in back-off.

At 21:21 UTC the coordinator's g1-m12 readiness-progress report independently documented a deliberate g1-server sync-off on that worker and preserved it pending an explanation. This is evidence of a broader recovery hold, not an explanation for it. A g1-m18 ping succeeds, but two multi-file reads timed out and a single-file read remained pending. A local Git history search for the remaining six hashes is running; the replica verification process also remained live without output.

At 21:26 UTC the local Git history search completed without an exact match; all 83 historical file reads succeeded. A read-only search of scratch and build snapshots checked 987,607 directories and found no exact match. The g1-m18 single-file read ended with a gate error and no content. The coordinator continued issuing sync-off. The build-agent, compile-health and fleet-power sidecars were waiting for a healthy daemon, while fleet-host and fleet-mesh were running. Replica verification remained live without output.

At 21:30 UTC g1-m18's gate status reported a filesystem call blocked for at least 25 seconds while reading its replica heartbeat; this is consistent with, but does not establish the cause of, failed file reads. The local verifier PID 21401 was live. A one-second macOS sample put it asleep inside `ask_daemon`; its request existed, and no response file existed. Current CLI source gives that request a one-hour timeout and reposts after daemon changes. The g1-m18 ticket's native-verify-channel research independently found no native daemon handler in current source, while noting that the installed binary was not proven identical and the comparison implementation has separate completeness issues. Therefore the absence of a verification result is not evidence that the tree agrees, and this waiting process is not treated as a completed check.

At 21:32 UTC the store's only g1-m21 head was named with HLC 1797784147020, predating the brief 21:12 sync-on attempt; this is evidence that the attempt did not advance this origin's journal head. `pending-lineage.md` records later observations and conflicts for the six unlocated historical versions. Two of those versions appear as winners in older conflict notices; the record does not prove whether subsequent content retained their changes. The report preserves that uncertainty instead of treating later file timestamps as recovery.

At 21:40 UTC a read-only scan of the current Git object database checked 1,284,766 loose and packed candidate blobs, totalling 33,420,198,924 bytes, and found none of the six hashes. The scan completed with Git exit 0 and no missing objects; blobs over 1 MiB and objects absent from the inventory were outside its scope. The retained store journal search checked 182 readable segments without a match; the store trash directory was empty. A new g1-m18 status again reported a filesystem read blocked for 25 seconds. These negative results narrow the search and do not prove the missing versions are recoverable or unnecessary.

At 21:44 UTC a separate streaming pass checked all 11,107 larger blobs in the same inventory, totalling 48,850,510,173 bytes, with Git exit 0 and no missing objects or matches. Together the two passes cover every blob in that local Git object inventory, including unreachable blobs; they do not cover objects absent from that inventory or copies on inaccessible peers. The coordinator continued issuing sync-off, and the verifier request remained live without a response.

At 21:44 UTC a read-only fleet `doctor --only=processes` request targeted at g1-server was refused before execution because the fleet reader could not obtain a complete server readiness record. The server mesh ping succeeded, but `fleet why-not-ready g1-server` reported no known worker. The local daemon had meanwhile restarted as PID 6536 and its readiness receipt was not verifiable. No additional sync-on or readiness restart was issued.

At 21:45 UTC a one-second sample of PID 6536 found it actively evaluating manifest rows in the fleet tick, not establishing a stuck I/O call. A later heartbeat showed it had entered its run loop and was again sync-paused with the rebaseline marker still present. The original CLI verification remained live and had not returned.

At 21:53 UTC the bootstrap search examined the six original paths in 535 named code snapshots. All 3,210 path lookups were absent, with no read errors; it did not search renamed paths. The recovery audit was updated to copy versions found only in the replica's lost area into the ticket's local generated recovery directory, with SHA-256 verification, fsync and exclusive atomic placement. Its new pass was started after the snapshot search.

At 21:53 UTC that pass finished. An independent SHA-256 check found verified local recovery copies for 67 of the ledger's 73 distinct hashes, six missing and none invalid. The missing six remain unresolved; the copies are local generated recovery data and must be retained while this ticket is open.

At 21:55 UTC the local snapshot search was expanded to recognize sealed build views whose paths omit the leading framework directory. It checked 984,380 directories and found no exact match at the six corresponding paths. This does not cover arbitrarily renamed files or unavailable peers.

At 21:56 UTC g1-server was still renewing sync-off. A fresh g1-m18 gate status again timed out while opening its local replica heartbeat, so its possible copies could not be checked. The verifier request on g1-m21 remained live and had no result at that observation.

At 22:01 UTC the local cache content search checked 1,353,578 directories and 695,076 files with the affected basenames, with no matches or read errors. It excluded Git, dependencies, target and nested cache directories and files above 8 MiB. A separate local lost-area archive recorded 65,016 entries; all 5,436 regular file contents matched the live area during verification, with zero reported issues. See `cache-content-search.md` and `lost-archive.md`. The archive and the 67 content-addressed recovery copies remain under this open ticket's generated directory; they are local copies on the same machine, not a separate-device backup.

At 22:04 UTC the fleet heal loop record for g1-m21 reported `sync-held`, observed by g1-m06. The coordinator's held-audit contains earlier g1-m21 disk divergence entries and requests to republish authoritative versions, but none establishes why the recurring sync-off is being issued. The coordinator still held the switch off. The archive was also listed successfully by the registered tar tool, which reported 65,016 entries.

At 22:06 UTC the original `repo replica verify --json` process exited 1 with `Replica verify timed out waiting for the daemon`. It produced no verification report. The live daemon was not stopped, and the known native control-channel and comparison concerns remain unverified for the installed binary.

At 22:12 UTC the coordinator's current `OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/summary.md` established the hold's purpose: m21's installed native was among workers that had republished stale content with null bases. The coordinator is retaining the pause while a tested replacement and a staged return are prepared; its report describes whole-tree harvest and later refreshes for m21. Its most recent recorded install work was still in final verification. Do not independently lift the guard or install a binary while that rollout is in progress. This resolves the earlier uncertainty about the purpose of the pause; it does not independently verify every harvested local version.

The search of 21 published fleet conflict files found no matching records among the six hashes, subject to each file's retention limit. A search of 12 distinct retained manifest snapshots from the preceding 24 hours found no matches and no unreadable snapshots. These are negative metadata searches, not proof that the content never existed. The g1-m18 gate continued reporting its local heartbeat read blocked.

At 22:15 UTC the coordinator's handover records listed the current m21 `json-reach` file as prepared but not landed under the install scope freeze, and identified current diagnostic files in its install tree. The six full hashes and their 12-character prefixes were absent from the searched handover and loss reports, so their disposition remains unproven. A separate local ticket archive was made using the registered tar tool and independently compared with the ticket files; the validated pass compared 34 regular files with zero issues, excluding generated recovery data and accounting for tar's AppleDouble metadata. Both archives are on this machine.


## Read-only peer preservation search, 2026-12-20 22:25 UTC

The supported lost-round search checked 18 peers without finding any of the six remaining historical hashes. Three older gates did not support the verb and m18 did not answer; one server round had an invalid or missing manifest. See peer-lost-search.md for coverage. Legacy entry listings were available on server, m01, m02, m06, m07, m08, m12, m14, m16 and m20; m04, m11, m13, m15 and m22 did not support legacy listing. m09 and m19 were not in the roster. m06 had 1,076 legacy directories, m08 595 and m12 149. Only nine m06 directories modified after 09:00 UTC were inspected; their metadata and candidate content hashes did not match. Older directories, unsupported gates, and inaccessible peers remain unsearched; directory modification time is not proof of content age.

The coordinator reports the corrected engine and conflict-ledger batch landed at 22:19–22:20 UTC and a live-tree rerun started. The pause remains intentional until the coordinated install, reconciliation and rollout. No conclusion that this worker has joined the fleet or that the six historical contents are preserved can yet be drawn.


At 22:26 UTC a fresh g1-m21 status still showed deliberate sync-off, a pending rebaseline, and the old native digest 6159301cc972. The coordinator had started its live-tree rerun. Its fresh logs report compaction 22 passed, Git 38 passed and conflicts 15 passed; those individual successes do not establish that the full run or rollout succeeded. The engine log was still being written. A fresh g1-m18 lost inventory request ended without a usable result, so that peer remains unsearched.


## Further peer search and rollout

The m12 legacy listing returned 149 directories. Read-only tree requests completed for all 149 with no reported errors or truncation; no file path ended in the original affected path suffixes. This does not search renamed copies or other peers legacy directories and is not proof that historical contents are absent.

The coordinator reported on December 21 that generation 2886ec29 was published but held from trial and promotion because its build snapshot contained an untested intermediate daemon. The coordinator subsequently restored its approved replica and saved unjournaled writes; it is preparing a new cut. A fresh m21 gate status still showed deliberate sync-off, rebaseline pending, and native digest 6159301cc972. These are coordinator reports and local status, not proof of fleet convergence or complete preservation.


A further read-only m06 legacy search checked the last 100 non-fleet-apply directory entries from the prior listing for the affected original path suffixes; no matches were returned. Four tree responses reported truncation (1797529701927-000000-g1-server, 1797557380713-000000-g1-server, 1797558153460-000000-g1-server, 1797615460711-000000-g1-server), so these and all other unsearched entries, renamed paths, and unavailable peers remain gaps. A fresh m18 lost-list request exited unsuccessfully without a usable result.


A second m06 legacy search checked the preceding 100 non-fleet-apply directory entries for the original affected path suffixes; no matches were returned. Seven responses were truncated: 1797513427716-000000-g1-server, 1797513444412-000000-g1-server, 1797513444454-000000-g1-server, 1797513495643-000000-g1-server, 1797513495648-000000-g1-server, 1797513495655-000000-g1-server, 1797515170887-000000-g1-server. These and unsearched entries, renamed paths, and unavailable peers remain gaps. The coordinator reports a second cut begun 03:09 local time with build-root validation; m21 remained sync-off with rebaseline pending when checked.


A third m06 legacy search checked the preceding 100 non-fleet-apply directories for the original affected path suffixes; no matches were returned. Six responses were truncated: 1797513391669-000000-g1-server, 1797513391677-000000-g1-server, 1797513391681-000000-g1-server, 1797513391685-000000-g1-server, 1797513409565-000000-g1-server, 1797513409576-000000-g1-server. These and the other documented gaps remain unverified. Coordinator reported its second cut stopped at 03:16 local due to a duplicate import and the owner was asked to repair it; m21 remained paused.


For the 17 truncated m06 legacy trees identified in the three preceding searches, the read-only lost fetch operation was called for each of the six exact original worktree-relative paths. All 102 requests returned missing, with no unanswered or remaining requests. This resolves those exact path lookups only: it does not search paths nested under a different prefix, renamed copies, other unsearched entries, or inaccessible peers.


A fourth m06 legacy search checked the preceding 100 non-fleet-apply directories for the affected path suffixes; no matches were returned, and 44 trees were truncated. Direct read requests for each of the six exact original paths in those 44 trees returned missing for all 264 requests, with no unanswered or remaining requests. Alternate prefixes, renamed paths, other unsearched entries, and unavailable peers remain outside this check.


A fifth m06 legacy search checked the preceding 100 non-fleet-apply directories. One contained the affected framework Cargo.toml path, but its SHA-256 e259050a486f2f1a36aa65066e1ada97313fa70194ed022bb177ce359b0494e0 differs from the missing historical hash 5013e45c92f53eee37acd3f26f67d937acee55b400712825e9d356ed9b3a0800. Eight trees were truncated; direct reads of all six exact original paths in each returned missing, all 48 answered. Alternate prefixes, renamed paths, other unsearched entries, and unavailable peers remain outside this check.


A sixth m06 legacy search checked the preceding 100 non-fleet-apply directories for the affected original path suffixes; no matches were returned. Four trees were truncated, and all 24 direct requests for the six exact original paths within those trees returned missing. Alternate prefixes, renamed paths, other unsearched entries, and unavailable peers remain outside this check. The coordinator reports its third cut failed because source files changed during sealing; m21 remained paused.


At 02:39 UTC on December 21, mesh calls from m21 to g1-server failed with public-key denial naming login unknown, while g1-m06, m12 and m22 answered pings. The reach summary nevertheless reported g1-server reachable. The store roster entry subsequently showed user ueli, sequence 47, modified 02:40:36 UTC; a fresh g1-server ping at 02:40 succeeded. The before-refresh roster content was not captured, so the precise cause is unproven. No credentials, roster records, or synchronization switches were modified by this investigation.


A seventh m06 legacy search checked the preceding 100 non-fleet-apply directories. One contained the affected framework Cargo.toml path, but its SHA-256 9c90a38f1826f11389a78966612b9045b391482272136a3b069b41e1407ff396 differs from the missing historical hash 5013e45c92f53eee37acd3f26f67d937acee55b400712825e9d356ed9b3a0800. Six trees were truncated; direct reads of all six exact original paths within each returned missing, all 36 answered. Alternate prefixes, renamed paths, other unsearched entries, and unavailable peers remain outside this check.


An eighth m06 legacy search checked the preceding 100 non-fleet-apply directories for the affected original path suffixes; no matches were returned. Five trees were truncated, and all 30 direct requests for the six exact original paths within those trees returned missing. Alternate prefixes, renamed paths, other unsearched entries, and unavailable peers remain outside this check.
