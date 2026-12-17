# Replica Convergence on December 11

The local replica on `g1-m11` resumed under PID `8856` at 02:02:20 UTC. The previous PID was `31045`. At 02:03:22 UTC the new daemon reported the shared store reachable and healthy. The fleet view at 02:03:59 UTC observed a one-second-old heartbeat and listed the machine as working, waiting at `repo-mcp` 2/5.

The source checkpoint holds 362 changed or new files in the XLSX, package codecs, archive transport, and member open scopes. A byte-for-byte comparison before further local changes found no changes or missing files. The next comparison matched the three expected local edits in the archive parent, maintenance staging, and wire page transfer. The checkpoint archive and per-file SHA-256 manifest are under the ticket’s generated directory.

The replica conflict history returned 85 notices for this origin. Six notices were recorded since December 10 UTC. They concern raster, FEM and shared styling work. None covers an XLSX source file. The original bytes for all six were recovered into generated storage and verified against their recorded SHA-256 digests. The winning live files and conflict acknowledgements were left in their current state.

The replica status after restart reported 33,805 incoming records. Its published convergence receipt remained from December 9, so the newest shared source cut still needs confirmation. The replica’s stronger verify command requests an exclusive daemon lock and refused while the new daemon was running. No daemon was stopped for this check.

## Convergence confirmed

At 02:06:57 UTC the new local daemon wrote a fresh `converged` receipt with zero unresolved items. The record supersedes the older receipt above. The follow-up queue: 34759 incoming, None outgoing.

Two simultaneous lockfile changes were detected during catch-up. Both versions of each conflict were recovered and checked against the live dependency graph. The workspace lock retains every package and dependency edge from both versions, including the member-open BLAKE3 test dependency. The Hub lock retains every package and the whole local dependency set, including the XLSX worksheet-cell patch library and the peer's added Store dependency. Its 20 missing older edges belong to the three XLSX Hub packages that now declare profile-specific editor and viewer dependencies. All three live package declarations match the lock graph. Reinstating the older edges would undo that source split, so no lockfiles were overwritten.

At 02:11 UTC the file queue still reported 38,332 incoming paths, with the largest unapplied journal segments from g1-m08 and g1-m05. The convergence receipt reports the configuration and has zero unresolved items. The separate file queue is still active. The live workspace briefly referenced a missing repo MCP front package. A scratch stage removes that single absent workspace member from the staging manifest solely for the focused command test. The live workspace manifest is owned by the replica feed.

All eight tracked lockfiles that resolve the XLSX mutation crate still declare the worksheet-cell package and its dependency edge. The native Windows and Linux test requests reached the resumed fleet and found no ready checkout. Validation continues on the local Mac.

The later checkpoint contains 382 scoped files, including both live lockfiles and the archive ownership changes. It sits alongside the initial checkpoint in generated storage.

The 02:27 UTC replica status reported an empty incoming queue and no unpublished local events. The shared store was reachable. The latest scoped checkpoint still has all 382 of its 382 files after the queue drained. The two lockfile histories and the recovered conflict blobs remain available for exact comparison.

At 02:32:38 UTC a later configuration convergence receipt again reported zero unresolved items. The corresponding queue was empty and `g1-m11` had no unpublished events. The server journal remained 1,028 events ahead on that sample. The health record at 02:33:23 UTC recorded a Store call timing out and shared-source trust pending, so these checks establish local preservation and observed file-queue convergence. Full fleet equality remains unverified.

At 02:48:48 UTC the daemon published a fresh status record. A new wave reported 41,857 incoming paths, with zero local journal lag and 10 server events behind. A second source checkpoint records 399 scoped files. The only path from the previous checkpoint now absent is `clear-mutation.rs`. Its complete SHA-256 matches the new canonical `🧽️clear-cells/🦀️.rs` after the intentional move. The recent conflict census contained no XLSX path or conflict lost by `g1-m11`. The two prior lockfile histories and the checksummed local source remain preserved. The new wave is still being applied.

The second checkpoint comparison at 02:56 UTC found all 399 files. Four source changes were the ongoing OPC, TSV parser and dense Cut work. Both lockfiles retained every package and every XLSX and member-genesis dependency. Four workspace edges and one Hub edge changed outside that scope. No XLSX notice or local losing edit appeared in the 661 conflicts visible since the preceding checkpoint.

The 02:57 UTC status reported 40,457 incoming paths, zero local journal lag and 1,387 server events behind. A fresh manifest scan found zero missing explicit root Cargo members. The previously missing MCP workspace member no longer blocks root-manifest resolution after peers converged their workspace update. The live manifest was never changed by this task.

The 03:11 UTC sample reports zero event lag for both `g1-m11` and `g1-server`. The separate incoming file queue contains 43,801 records as other origins continue publishing. The status retains its configuration convergence receipt. This does not establish file equality across the fleet.

The 03:22 UTC source checkpoint contains 405 files. All 399 files from the preceding checkpoint still exist. The new checkpoint adds the decoder batching sources, related neutral test data and the updated archive ownership code. It was captured without applying a restoration or changing live files.

The 03:23 UTC fleet status identifies the local machine as working with a two-second heartbeat. Its `repo-mcp` 2/5 stage is explicitly waiting on replica catch-up. The reason reported 45,459 pending events. The separate earlier replica-view sample reported 48,207 incoming records, zero local journal lag and 23 server events behind. The Linux worker `g1-m04` remains offline. Windows `g1-m05` is live at native setup 1/5; that stage has no ready checkout for an offloaded XLSX test.

## Coordinator publication pause

The local replica produced a new configuration convergence record at 03:36:17 UTC with zero unresolved items. The 03:44:49 status shows a separate coordinator protection recording `g1-m11` as retired from publication following stale-base writes during catch-up. The server requires the publish-level-2 stale-base guard. The Store answered, the local origin reported zero journal lag, and 781,527 file events remained incoming. Zero local lag under this pause does not establish that new edits have reached peers.

The staged self-check rejected code `431e48d5` because its materialise module imports an absent native unlink helper. The local shared directory, tracked files and searched peer notes provided no intended helper contents. The running daemon, coordinator protection and the peer's modified materialise module were preserved.

The 03:47 checkpoint verifies every stored byte by SHA-256. It contains 407 files, retains all 405 from the 03:22 checkpoint and adds the new paged clipboard source and the replicated materialise source relevant to the failed self-check. Seven existing files changed, including the clipboard, mounted laws and archive hydration source. No XLSX notice or losing local edit appeared in the latest 1,000 visible conflicts. No restoration or force publication was attempted.

The 03:51 UTC follow-up still showed exactly 781,527 incoming events and the active server-owned pause. The documented recovery requires a supervised candidate passing the canary and self-check with the stale-base guard, followed by another origin undoing the retirement record. The local tier schema still declares publish level 1. Neither the live worktree nor the inspected sealed snapshots identify the required level-2 candidate. Local validation continues while the protection is active. [Upgrade evidence](replica-unlink-convergence-diagnostic.md)

The 04:01 UTC checksum checkpoint contains 429 files and preserves 407 of 407 files from the previous checkpoint. It adds the native grid pointer work, clipboard publication, XML retirement fixture and paged equality work. Status of prior files absent at capture: [].

## Verified server guard candidate

The 04:02 UTC sample still showed the server-owned retirement and 781,527 incoming events. The live server subsequently attested publish level 2 for sealed generation c0689bc78ebb7e9842967479ea2f8b92393778f89c465e768b603a27c57b0bd7. All 2,648 files, 29,763,039 bytes, matched the Store seal's exact sizes and SHA-256 values. This server generation's materialise source does not reference the unresolved unlink helper present in the local rejected candidate. The verified server build is being checked against this Mac with the read-only self-check command. It has not been installed or started as the live daemon.

The local supervisor selects worktree and fallback code automatically. Its supported configuration exposes no exact-digest activation for the already-running service and cannot guarantee that reboot selects level 2. The server-owned retirement has therefore been left in place. [Activation audit](sealed-replica-activation-diagnostic.md)

The verified server build's full local-state self-check reached its 210-second limit with no verdict. It did not modify the live daemon or shared tree. An isolated smoke check continues using the same verified digest to distinguish local-state cost from a code startup error.

The isolated check reached its 125-second limit before emitting a verdict. The two self-check attempts are inconclusive; the sealed-file verification and live server attestation remain valid. The daemon still runs under its current supervisor with the server-owned protection. The 429-file checkpoint and the archived equality draft preserve the current local source work while the origin is paused.

The 04:24 UTC status still had the server-owned pause and 781,527 incoming events. The 04:26 checksum inventory contains 430 live source files. It accounts for 427 of the preceding 429 live files and verifies the other two in the isolated equality draft. Three scoped files were added. The framework lock cleanup removed only the dependency edge introduced by that isolated draft. The original framework lock was preserved, and comparison of the parsed manifests confirmed every other package entry and dependency edge is identical.

## December 12 read-only audit

At 03:41 UTC `repo replica status` reported PID 8856 running, Store reachable, and `g1-m11` still retired by `g1-server` (record timestamp 1797010465736). The incoming queue was 785,340, outgoing unknown; server journal lag was 3,379 events and 1,413,904,715 bytes. The old convergence receipt is not a current shared-source proof: trust remains blocked and unverified, and local `sync` attestation is false. A fresh Store snapshot appeared from `g1-m06`. The pending worktree candidate still failed its self-check on the missing native unlink module.

Fresh attestations from `g1-server` and `g1-m14` reported publish level 2 for digest `bea252ed7e7ef327e08ab6e9bd80fa0e5b07380f3e75e74c03c12056d59b9848`; local daemon attested digest `9f45a6f9e1b099894ad6997159757000c6cc70df53a3f605ff75ed66cbfa5544`. The current local supervisor still tries worktree first and ranks fallback offers; inspection did not establish a supported exact-digest activation request. Peer attestation alone does not establish a locally tested or activated upgrade. No daemon control or restore was attempted.

The 04:26 archive has exactly 430 members and each matches the SHA-256 manifest, with no extras or missing entries. All 430 paths exist in the live tree; 427 match that checkpoint and three clipboard files differ (`funded-rows.rs`, clipboard `🦀️.rs`, and its unit test `🦀️.rs`). The archive is a valid checkpoint of those historical bytes, not proof that restoring them over subsequent edits would be safe.

## December 12 checkpoint and peer comparison

At 03:48 UTC the Store was reachable, daemon PID 8856 was alive, and the coordinator's retirement of g1-m11 was still active. The status listed 785,340 incoming events, unknown outgoing, 3,392 server journal events behind, and a compacted-away g1-m06 cursor. Local shared-source trust remained blocked. The newest g1-m06 snapshot was 517 seconds old. Its filename carries the last folded g1-server event. Status labels synchronization configured on even while the coordinator's retirement holds the origin.

The checksum-verified 471-member `🗑️generated/xlsx-coordinator-dec12-0349.tar.gz` captures the current XLSX working files and the two isolated retirement/equality drafts. A second read found every archived path unchanged during collection. The three historical clipboard differences are the intentional funded-row byte-tape consolidation. The removed `paged-actions.rs` remains in the previous 430-member archive and the pre-consolidation checkpoint. New copies of clipboard coverage, the framework archive diagnostic and the native test edit are included.

Compared the 438 live-path hashes in the new checkpoint with folded manifest `1797046781608-000000-g1-server.json` from g1-m06. The scoped read found 49 equal, 189 differing and 200 with no matching snapshot entry. All 189 differing Store blobs and three native unlink records were captured separately in `🗑️generated/replica-peer-variants-dec12.tar.gz`; every entry matched the snapshot's declared length and SHA-256. The generated JSON records the path-by-path comparison. This comparison is bounded to that snapshot; later journal events can supersede an entry.

Of the differing files, 112 Store blobs match current Git HEAD, 69 have independent byte differences from HEAD on both sides, and eight have no shared HEAD blob. A three-way preview of the 69 found 18 clean textual candidates and 51 conflicts, including the XLSX workspace manifest and lock, clipboard wiring, archive paths and the native materialiser. The clean preview archive is review material; its source closure and semantics have not been tested. Nothing was applied to the live tree. Neither archive was published to the Store.

The snapshot includes the missing TypeScript unlink module at 767 bytes and SHA-256 `dc4d838af0a301fe047c773f13f2a7e118ae64e8d6828ad984b888ad03e00fd9`. The Store TypeScript caller and the local caller have different hashes. The corresponding Rust caller hashes match. The local staged-daemon check still rejects the missing import; the retirement marker is still owned by the coordinator. A stage or current journal check remains necessary before considering an exact peer-source adoption.

The focused follow-up read all 19 origin cursors in the snapshot through the later journal records available at scan time. There were 34 subsequent events, no updates to the unlink leaf, and no read errors. The peer implementation depends only on filesystem built-ins. Its unchanged peer test passed in scratch (one test, five assertions) for file, missing leaf, directory refusal, and symlink target preservation. The peer TypeScript caller includes stale-base and case-handling logic absent from the local caller. Adding the missing leaf alone could allow the supervisor to admit a mixed old generation, so the verified module remains isolated and the coordinator's pause remains in effect.

The inactive XLSX compiler output reclamation released 14,796,312,576 bytes. The deletion was limited to the abandoned ticket-local Cargo build cache. Source archives, checksums, tests and reports were retained.

## December 12, 06:11 UTC

The Store was reachable and daemon PID 8856 was running. Replica status still listed g1-m11 retired and reported 819,462 incoming records, unknown outgoing, 7,848 server journal events behind, and 4,348 prior overwritten files retained under the local recovery directory. The decoder checkpoint for this phase was checksum-verified separately before any live adoption. No live patch or peer variant was applied during this phase. The shared cut is still unverified from this origin. See [the decoder checkpoint](clipboard-native-packet-driver.md).

## December 12, 06:54 UTC

The Store was reachable and daemon PID 8856 remained active. G1-m11 was still retired. The queue listed 819,462 incoming records and 7,882 server journal events behind. As before, 4,348 prior overwritten files were retained locally. No live patch or peer variant was applied during this phase. The measured-action checkpoint is recorded in [the counted clipboard action handoff](clipboard-counted-action-handoff.md).

## December 12, 07:19 UTC

The Store was reachable and daemon PID 8856 was running. G1-m11 remained retired by g1-server and reported 819,462 incoming records and 7,986 server events behind in the 07:10 status. The bounded follow-up found 59 coordinator puts on 48 already scoped XLSX files, with no unlink-module change through the recorded 07:14 byte boundary. Forty differing file pairs were checkpointed and all 80 archive members were independently rehashed. The coordinator segment did not grow between that cut and 07:16, and 39 of 40 local files still matched the 03:49 checkpoint. The editor clipboard root was the one newer local file. No shared source or daemon marker was changed during checkpointing. See [the event cut](replica-coordinator-scope-0715.md) and [the verified pair checkpoint](replica-coordinator-pairs-0716.md).

The three-way preview pinned local HEAD at 2dab52f and found both sides changed on 39 of the 40 differing paths. Twelve combined text previews were clean and 27 conflicted, including the XLSX clipboard implementation and its unit test. The remaining path differed only on the local side relative to that HEAD. The historical 03:49 local snapshot is available as recovery evidence and has not been established as the peer branch point. The clean preview archive is isolated pending authority and integrated verification. See [the per-file three-way preview](replica-three-way-preview-0721.md).

## December 12, 10:05 UTC

G1-m11 PID 8856 is still running, retired by g1-server and blocked on shared-source trust. The old daemon’s staged worktree candidate still refuses the missing unlink module. The latest status confirms the Store is reachable and the effective native filesystem floor remains unmet. No restart or change to the retirement marker was made. The coordinator comparison preserved exact peer and local source, workspace and lockfile variants for worksheet-order selection and package admission. See [the verified worksheet checkpoint](worksheet-ordinal-source-boundary.md).

## December 12, 10:34 UTC

G1-m11 is still the affected machine. The local status identifies the running old daemon and the coordinator retirement record remains active. Current Store origin heads match the Pack receiving checkpoint. Since the earlier worksheet split checkpoint, only the server head advanced. Its 18 intervening events included two of the 96 scoped paths, the framework workspace manifest and lock, already captured with the Pack receiving variants. Both the local and coordinator paths were kept separate. The complete 184 coordinator lock variants were independently rehashed and archived. No path in the live source tree, replica marker, or Store was modified. Global convergence remains unverified because retire/trust policy still blocks this worker.

See [the Pack convergence scope](pack-receiving-peer-preimages.md), [the verified archive and Cargo metadata receipt](compact-original-spans-checkpoint.md), and [the worksheet checkout checkpoint](worksheet-ordinal-source-boundary.md).
