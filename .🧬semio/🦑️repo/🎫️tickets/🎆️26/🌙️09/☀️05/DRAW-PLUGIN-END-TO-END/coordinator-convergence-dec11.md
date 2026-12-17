# Coordinator Convergence Check

At 02:00 UTC on 2026-12-11, repo fleet status reported g1-m10 4,136,018 events behind the 2,000 bound. Its backlog reader timed out, so this figure may be stale; fleet scheduler returned 401. This is not a current authorization to re-admit.

The latest locally visible CLEAR-WORKFLEET-BLOCKERS coordination.md ends on December 10: RA reports m10 fed faster than drained, and new drain code requires adoption; old workers need a supported supervisor directive or manual restart. The SV report says its channel requires a stage already running the new code; its real-worker exercise was not confirmed. The Draw fleet-restart-scope-dec10.md records g1-m10 old digest e1bd80397be8 and blocked shared-source trust at 22:58 UTC. No current coordinator re-admission grant or verified loss-free repair sequence was found in the locally visible records. Preserve local changes and obtain current coordinator evidence before any restart or rejoin; a historic restart directive alone does not establish a safe merge or adoption.


## Local safeguards and automatic upgrade

At 02:02 UTC the daemon lock, running process and fresh heartbeat agree on PID `93807` with code digest `e1bd80397be8`. The current source trust has no verification time and reports `blocked`. Fleet backlog estimates range from 4,096,923 to 4,136,018 events against a 2,000-event bound. The scheduler returned 401, and some detail readers timed out.

The live supervisor has since recorded a different automatic upgrade toward `7ea0be8606a6` in the `validate` stage. A live self-check child is visible under the original daemon. This differs from the earlier refused `0d41ab9` candidate. No manual restart, reseed, rejoin, restore or source publication was initiated while this attempt is running.

The verified `🗑️generated/fleet-convergence-dec11.zip` contains 3,955 SHA-256-checked entries and covers 1,634 scoped source or conflict paths. It preserves current and held bytes for all seven differences, all 21 matching Draw conflict versions from the local recovery store, the authored ticket inputs, both virtual overlays and the 44-path native stage. The seven held differences are all in ticket inputs or reports. All 28 recorded native stage bases still match live source. The 16 missing production paths are new files in the native draft. Nothing was restored over the shared worktree.


The repository's live `replica status` completed after this check. It confirms the shared store is reachable and the `g1-server` retirement is still in force. It attributes the retirement to stale-base republishing and explicitly states that `g1-m10` applies and publishes no source while retired. Its queue counts 370,719 incoming files and an unknown outgoing count. Earlier fleet numbers are backlog event estimates. Re-admission is contingent on the daemon running the stale-base guard at publication level 2. At 02:02:31 UTC the supervisor was still validating the new code and the fresh health record still had no verified source trust.


The authoritative shared store contains a fresh `g1-server` convergence record at `1796954329273` and the existing `g1-m10` retirement written by `g1-server`. The current shared upgrade record for `g1-m10` says `recovering`, phase `validate`, target `7ea0be8606a6`. The claim lookup found no visible holder on the five queried Draw, Hub, Renderer, plugin and root lock paths, but reported 115 pending claim records. This is a local visibility result, so any later landing still needs fresh bases and a fresh claims check.


At 02:16:51 UTC the lock and heartbeat reported PID `90709`. Its fresh health record identified code `d79855298aa6`. The previous recovery record remained at `restart` for `7ea0be8606a6`, so the successfully running process and the staged target are recorded separately. The shared retirement marker remains, current trust still has no verification time, and the latest local convergence receipt still predates this restart. No manual restart or re-admission was performed.


At 02:18:50 UTC the shared store's live attestation for `g1-m10` named code `d79855298aa6` and publication level 2. That matches the current process's reported code and meets the version named in the coordinator's retirement reason. The explicit retirement record has no corresponding re-admission record. I started `repo replica join --adopt --dry-run --language en` to inventory differences against the current store before any apply. The plan reports that nothing is changed while it runs.


The repository does not expose a `repo replica retire` subcommand on this installation. The existing lower-level retirement helper replaces the shared record by temporary file and rename without comparing an expected record, and the old coordinator helper stamps itself as `g1-server`. I left that coordinator record intact. The running process meets the stated publish-level prerequisite, while a live shared-source convergence receipt still requires re-admission through an authorized, coordinated control path. The whole-tree adoption operation also applies Git metadata, so this check uses its dry-run form only.


The post-restart recovery archive `🗑️generated/fleet-convergence-dec11-after-restart.zip` passed SHA-256 verification for 3,968 entries. It includes the newer ticket-local browser and activation launchers, both versions of the affected artifact inventory and the same 21 recovered conflict versions. The 28 native stage bases still match, and all seven held differences in the scoped inventory remain confined to ticket inputs or reports.

## Follow-up at 02:25 UTC

The replica command implementation `🔁️replica/⌨️command/🟦️.ts:318-335` supports retirement undo, but explicitly refuses a target equal to the caller origin. It reads the current retirement, advances its HLC and writes a replacement. `🩺️attest/🟦️.ts:416-419` describes another machine re-admitting the origin via tmp, fsync and rename; the examined command has no compare-and-set between read and replacement. No current coordinator instruction authorizing g1-m10 self-admission was found.

The path boundary `🚧️boundary/🟦️.ts:238-250,276-280` shares root `.git/HEAD`, `.git/packed-refs`, refs and objects regardless of gitignore unless the local ignore excludes them. The Git stage-follow implementation also describes replacing the local index. These source facts do not prove which paths the current live configuration will apply, but they prevent assuming normal rejoin honors a no-Git-metadata constraint.


## Dry-run verdict

The adoption dry run completed at 02:26 UTC and confirmed that it changed nothing. It reported 59 conflicts, 324,345 paths it would treat as new local work, and 72 staged Git paths it would replace. Its stop thresholds are 50 conflicts and 1,000 local publish/edit paths. The dry run saw no fleet Git tip and only 338 journal events of evidence. Its candidate is insufficient for trustworthy source reconciliation. The worker's retirement and the shared source tree were left intact. The approved local tool fallback remains available for Draw.

At 02:35 UTC, the coordinator still reports convergence and its retirement record for this worker remains active. The refreshed `🗑️generated/fleet-convergence-dec11-native-candidate.zip` verified 3,988 entries across 1,635 scoped paths. It includes the full 45-path native candidate, its recorded bases and all 21 recovered Draw conflict versions. No stage base was stale at capture, and the same seven held differences were confined to ticket inputs or reports.

## Coordinator snapshot at 02:36 UTC

The read-only scanner validated snapshot `1796956574730-000019-g1-server` and compared 1,055,656 manifest entries. Twenty-one of 45 native stage bases match. Sixteen new files are absent both locally and at the cut. Eight paths need reconciliation, including three local source files missing from the cut and five differing peer versions across three Cargo lockfiles and two native Store sources.

Of the 85 frozen browser inputs, 48 have different coordinator bytes and 37 are absent at that cut. The held and local versions match for every production path in that comparison. The only held-local difference is a ticket test. These results cover the named snapshot. Later journal events are outside the comparison.

The `🗑️generated/fleet-coordinator-versions-dec11.zip` archive verified all 53 distinct coordinator file versions for this scope. The local checkpoint and WAL generation 1002 verified, but contained applied or pending rows for only one of 127 examined paths. That does not establish a common ancestor for the five native differences. No worktree source, replica record or Git metadata was changed during this comparison.

A read-only check of commit `2dab52f85178f2288e999a81f1422a5d11c2d98a` confirmed four identical peer and checked-in versions: both native Store files and both service Cargo locks. A repository three-way comparison kept the staged versions for those four. The root lockfile merged cleanly in a separate candidate, and an independent TOML check verified four peer changes and eleven candidate changes across 2,034 packages. No merge result has been applied to the active build or worktree. The final Cargo graph still requires a locked check on the reconciled source.

Of the 85 browser inputs compared to the same checked-in tree, 40 match the coordinator's baseline, 37 are present only in the local inputs, and eight have differing versions on both sides. All available base, peer and held versions for those eight are preserved by checksum. The current browser build still uses its original held input and can establish only the isolated result for that exact input.

The 45-path reconciled native overlay is preserved in `🗑️generated/performance-dec10/draw-native-coordinator-candidate.json`. Its root lock is the only file changed from the existing 45-path isolated candidate. The WGPU check still runs against the original candidate, so it cannot validate this reconciled lock.

For the four browser framework source differences, the app-cell peer source differs from the checked-in source only by CRLF. The top-level maintenance ladder already contains the peer changes. The archive-load and envelope maintenance ladder line merges preserve both sides, but the latter calls `from_verified_pack`, `note_hydration_work` and `require_current_document`. The held checkout and the examined coordinator archive-load, hydration and envelope dependency paths do not define those APIs. The line-merge results are therefore preserved as evidence of the text reconciliation while the dependent package closure stays unapplied. The live coordinator again reported convergence at 02:46 UTC. At 02:50 UTC this worker attested publication level 2 with digest `d79855298aa6` and remained retired.

## Journal updates after the coordinator snapshot

The owned journal reader scanned 47,789 post-snapshot events up to the captured heads of all 19 origins in the snapshot cursor map. It found 13 matching paths in the staged, held or related framework dependency scopes. Their 16 referenced content and base blobs verified in `🗑️generated/fleet-coordinator-journal-dec11.zip`. The newer coordinator root lockfile also merged cleanly with the native candidate. The independent TOML check preserved two peer packages and eleven candidate package changes across 2,034 packages. The updated 45-path candidate is `🗑️generated/performance-dec10/draw-native-coordinator-journal-candidate.json`. It has no build proof. It supersedes the earlier snapshot-only alternative for the root lockfile at the captured journal heads.

The shared candidate remains isolated. The separate `🗑️generated/fleet-convergence-index-dec11.zip` verified the exact local index and 71 staged blobs for all 72 staged paths named by the adoption dry run. The index, staged content and HEAD were read with Git optional locks disabled and checked again after capture. None was changed.

The Draw guest comparison found the editor and Viewer roots merge exactly to the held source. Scene preparation and mounted scene still require semantic reconciliation despite syntax passing. See `draw-guest-convergence-dec11.md` for the exact four source variants.

The 12 non-lockfile journal changes also passed exact text comparison against the same checked-in base. Ten produce the currently held bytes. The two remaining peer files implement batched history folding and its fixture. They require a new `HistoryFoldJob` batch quote interface that the held SPR source lacks, and the held pack scan still calls the earlier quote signature. I preserved the peer versions and their results without adding them to the active build. Their safety and performance require the same dependency cut.

## Targeted inventory restoration

At 03:14 UTC I restored the browser artifact inventory to the exact coordinator bytes as a selective local update. The snapshot and the latest journal event for that path both identified `8b76df40e95e108206cb88750e5ecc1a90a281e394c8b6b18c0d819e2d35d9bf`, the same bytes held by the browser build. The prior live bytes matched both HEAD and the staged index on that path. The guarded write rechecked those live bytes and the unchanged coordinator retirement immediately before replacement. The original, held and coordinator content remain preserved in `🗑️generated/performance-dec10/draw-coordinator-browser-inventory.zip`. The Git index and replica state were not changed.

The restored module streamed 628 actual component receipt bytes, matched an independent Node SHA-256 and honored pre-cancellation before either callback. The ticket Vite helper now imports the ordinary live module when its bytes match the held inventory. This restoration covers one file; the remaining cross-file reconciliation still requires a complete authoritative source cut.


## Coordinator recheck at 03:49 UTC

The coordinator's convergence receipt advanced to 03:39:48 UTC. The local daemon advanced to PID 70578 and digest `23fc43be8fed1` on its own. Its fresh attestation still reports publish level 2. The coordinator's explicit retirement remains in force. The latest status reports 370,719 incoming files, zero observed publishes or applies and no verified local source trust. The local convergence action recorded by the shared store still predates this incident at 06:05:56 UTC on December 10.

The newer coordinator snapshot `1796959125401-000129-g1-server` contains 1,057,967 manifest entries. The exact stream comparison found 59 manifest-row updates in the 128-path Draw scope. Fifty-seven retained their previous content hash. Only the root Cargo lock and original document archive-load source changed bytes. Their 59 distinct content blobs were retrieved and SHA-256 verified in `🗑️generated/performance-dec10/fleet-coordinator-latest-cut-dec11.zip`. These revisions include native WGPU and browser actor paths. They are being compared with the held input and local candidates before any source reconciliation. The local browser BlobWrite correction and its test inputs were preserved independently as 10 SHA-256-verified records in `🗑️generated/fleet-draw-blob-codec-dec11.zip`, including the exact before and after production file. Neither operation changed the live source or Git state.


The newer Draw-scoped journal scan followed all 19 saved origin cursors. It continued past the initial g1-server batch ceiling and checked 90,397 events through the captured head, with 12 matching events and 10 distinct content blobs verified in `🗑️generated/performance-dec10/fleet-coordinator-journal-new-dec11.zip`. Neither the local BlobWrite codec nor the restored browser inventory appeared among these matches. The newest archive-load source and associated envelope/hydration paths form a dependency change. In particular the newer archive loader accepts separate parent pages and members, adds a current-document precondition, and reports internal hydration progress. The component under verification still uses the earlier coupled interfaces, so the acquired files were preserved as a related source cut.

The four coordinator app-cell, instance opening, job, and projection files still have the same content as the earlier coordinator cut. The held Draw source has an activation owner and threads its lease into mounted snapshot reads. Replacing just those four files from the coordinator would omit the lease that held raster hydration requires. The current root lock comparison also found one new dependency change outside the existing merge. [Activation source comparison](coordinator-raster-activation-dec11.md) and [root lock comparison](coordinator-root-lock-current-dec11.md)


## Browser wake sources

The later three-file check found exact agreement between the coordinator snapshot, held build and live source for the retained job funding and shard step wire files. The coordinator's handle-turn driver differs because its captured version lacks the local browser blob read/write integration. The verified peer body is preserved in `🗑️generated/performance-dec10/paid-wake-peer-snapshot-dec11.zip`. Its complete diff contains the local blob integration differences and no additional coordinator behavior to apply on top. The paid wake updates a separate job loop in the local driver while preserving that existing integration. The scoped journal reached the captured heads. For the job funding test, the latest exact-path coordinator event named the same content as the live and held copies.

The server retirement was re-read immediately before the guarded local edit and still prevented replication. The four exact before and after variants passed SHA-256 verification inside `🗑️generated/fleet-paid-job-wake-dec11.zip`. This was a targeted local correction based on the verified sources. The Git index and replica state were not touched. [Paid wake coordinator audit](paid-wake-coordinator-audit-dec11.md)
