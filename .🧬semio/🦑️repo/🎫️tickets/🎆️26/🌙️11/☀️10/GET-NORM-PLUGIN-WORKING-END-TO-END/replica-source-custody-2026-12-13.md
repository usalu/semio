# Replica source custody and Part 27 recovery

Local registration identifies this checkout as g1-m08. The local daemon status was fresh at 02:10:38 UTC, and its checkpoint continued updating; converge.json reported converged at 02:08:04 UTC. These receipts concern replica transport/state, not semantic or source-cohort completeness.

The bounded conflicts receipt records a browser driver conflict at 2026-12-12 23:20:50 UTC: winnerOrigin g1-m08, winner SHA 24be79b4ddc4242201a192ea3d24def4dda31d3558c350749aba9fb7bc9b2660, loser SHA 9cb62570af99a4dcd4202ba6112a8b31c9e5ac43e8eb2261481de371ac8ceaf9. The kept path's bytes hash to the reported winner and contain the complete provider. Before recovery the live file matched the shorter loser content; afterward it matches the kept winner. This historical conflict predates the 01:39 verifier, and the bounded current conflict file does not establish when or why this later live regression occurred. EN1998 catalogue conflicts at 23:58:57 are likewise earlier historical evidence. There is no direct receipt here proving that g1-m08 is currently stomping these specific files, nor evidence excluding subsequent writes. Replica convergence is not a guard against later last-writer-wins updates.

Core run 20261213T015403632Z-36027-uesnyo recorded graph snapshot f9910f27d43c, with its own output stating that the command subsequently runs on the working tree; at inspection it remained in graph.host.plan. No later component snapshot receipt was observed. Its --snapshot-sources path is designed to capture a separate managed source generation after admission, so it is premature to claim this run compiled the repaired cohort. Two additional managed Cargo test requests remained in capacity admission and therefore have not demonstrated captured source custody either.

The bounded safe mitigation is to keep coordinated per-file guarded preimage checks and verify the actual immutable component-source receipt and relevant hashes after source capture, then rerun the light stock trace against the selected source. Do not rely on a converged flag alone or assume already captured graph sources freeze later execution. No daemon restart, detachment, cache reset, or replica mutation was performed.

The 137-row VDI trace was missing VD-27-FUNCTION. Retained sheet owner contained the explicit current-edition, valid-month and July 2025 guard. Its missing block, paired 138-row trace, and Rust report-vector test were restored without removing distinct live changes. The independent SQLite nine-case witness passed run 20261213T021316151Z-46678-g1g2vo; full stock trace run 20261213T021319637Z-47931-kh6woq passed with VDI3805 138 and all families ok. The Rust report test has not been run.

### 17:57 UTC, retirement confirmed and source preserved

A new `repo replica status` showed that g1-server has retired this specific origin, g1-m08, for a stale-base write. The daemon runs as PID 88349 but applies and publishes nothing. It reports roughly 120,100 incoming entries and an unverified manifest. The older local converge record predates this state. A fresh coordinator-store attestation showed publish level 3, matching the current policy floor, and sync disabled. The retirement record has no automatic lift, and local CLI does not offer a self-undo. The status backlog and attestation backlog represent different observations and cannot establish successful convergence.

Two private archives were written outside the shared tree and verified by re-reading and hashing every regular member. The focused archive holds 174 recent Norms, framework and ticket files. The working-tree archive preserves 19,542 changed or untracked entries against the local Git baseline, plus the 118 absent-path status records. Both recorded zero unstable members at their capture. The captures do not include later edits. No Git mutation, retirement toggle, apply, force, deletion confirmation or remote write was used.

- `/Users/ueli/.cache/semio-norms-custody/g1-m08-local-20261213T175506Z.tar.gz` · SHA-256 `6e7bb865bf2f94fd50313c27efd5c97a5aad041904729f579a52978dd05dc0d5`
- `/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz` · SHA-256 `ae04952e9d45d33d56a0bd460dd55912ff2b828ca123358f3e4ff96892fd4747`

A loss-free adoption dry run is underway. Its results will inform reconciliation and re-admission from the coordinator authority. Build and verification continue locally with the replica isolated.

### 18:01 UTC, adoption preview completed

The read-only adoption preview reported 351,589 equal paths, 10 missing locally, 1,174 local additions, 1,319 edits to an unchanged fleet base, 128 stale local versions, and 243 conflicting changes. Its stop limits are 50 conflicts and 1,000 publishable local paths. Both were exceeded. The preview also says that adopting the fleet stage would replace 11,472 paths staged in the local index. No adoption, force, stage replacement, re-admission or remote write was performed. The exact current-work overlap is still incomplete. The four missing-blob findings from current local health are separate from the preview and do not match the focused Norms archive contents.

A second private custody capture at 18:03 UTC preserves 16 entries, including the recovered ISO model changes and 1 Git index file(s), all read without modifying the index. The archive is `/Users/ueli/.cache/semio-norms-custody/g1-m08-followup-20261213T180313Z.tar.gz` and SHA-256 `34a83e5a01a6b4efff9938c9a269adb05305b40cd416f0f3f4b7f3fb5bb30532`.

### 18:37 UTC, guarded single-file reconciliation

The live authorizer source kept losing the two guards its sealed promoter imports. A read-only coordinator journal check located a verified g1-server blob with both guards, whose recorded base SHA-256 `27b8b5337d23d898b81c947be3956ee34daa87dcd1715a8785d4d5784eec159d` matched the local bytes. On two immediate source checks both hashes still matched the exact expected values. The one authorizer source file was replaced atomically with the coordinator blob `14d6951e77f1cc9a52fbd9c135dee0b758ffb857853cb9c0770932e7e52ad458`. Both versions are now preserved and hash-checked in private custody. The source of conflicting local rewrites remains unproved. The replica retirement and stage remain in place.

A further narrow snapshot at `/Users/ueli/.cache/semio-norms-custody/g1-m08-followup-20261213T183327Z.tar.gz` preserves 59 entries from the active Norms, kernel, framework build and hub lock scope with no unstable members. Verified SHA-256 `bf6ec8f595e53fc7b5c48d0553a0e907b2e4644f132b57e47cb58bf388e0ac29`.

### 18:45–18:46 UTC, post-restart scoped observation

After the owner-reported single supervisor-managed termination, the local lock reports daemon PID 9940 with start time 18:44:39 UTC. Fresh health reports the same PID and the same four missing-blob findings. The g1-server retirement record remains in force. The fresh store attestation reports publish level 3 and `sync:false`; its incoming queue sampled 23 then 20. The status field `sync:true` describes the enabled synchronization setting and must not be read as the attested convergence state.

At 18:45:35 and 18:46:15, no lost copy of the scoped sealed trampoline, promotion or authorizer paths had a filesystem ctime after the new daemon start. Their live SHA-256 values were stable across the two samples: trampoline `50905d3e32a49669ed6a62dcfb1101a6127d70e2bd7e272dbc13c271a347ed8a`, promotion `360ba1540ea31f9d0dbad17bab34d2e20b512557aa0a84c4c4391487bd4ecae3`, authorizer `27b8b5337d23d898b81c947be3956ee34daa87dcd1715a8785d4d5784eec159d`. Their file mtimes all predate the new daemon, including the authorizer's 18:43:24 return to its old bytes. This bounded observation does not prove that other paths are stable or that later writes cannot occur. No lost copy, daemon, store or replica state was changed in this observation.

Private follow-up `g1-m08-followup-20261213T185819Z.tar.gz` preserved 40 recent paths and verified every archived member against its SHA-256 manifest. The compressed archive SHA-256 is `bf433ad32272bbc9f7c7e31a19fe675c158dbd75229958dc874b8963b0581747`. The capture skipped 0 concurrently changing or unavailable paths. It did not modify the working tree or local index.

Private follow-up `g1-m08-followup-20261213T191719Z.tar.gz` preserved 46 recent Norms, Play, schema renderer and ticket inputs and verified every member. The archive SHA-256 is `3813ea850345e93f0ee85c5ab5252952c6e9fdb2bbba12c945125e3510ab6268`. The capture skipped 0 concurrently changing or unavailable inputs. The replica worktree and index were left intact during capture.

### 19:18 UTC recheck

The daemon advanced to code `0931664537ce` and PID 30668 at 19:16:16 UTC without a second termination from this session. Its current store attestation has publish code 3, `sync:false` and two incoming missing blobs. The g1-server retirement remains active. Managed replica status still says the worktree manifest is awaiting verification. The local lost archive's newest event remains a retained `📋️build-owners.json` preimage from 18:52 UTC. No newer retained loss was observed in the sampled archive.

The newest g1-m08 segment held 12 events after the authorized 18:44 restart. All 12 were content-addressed `.git/objects/` puts with no previous base. There were no shared-source path events in that interval and no events after the replacement PID started. This is a read-only observation of the journal, not attribution of the Git-object puts to a specific process. No shared or Git mutation was made during this check. Read-only evidence runs `20261213T191831882Z-32667-c7sy8h` and `20261213T191857296Z-33033-tjehh3`.

The private replay archive `g1-m08-replay-versions-20261213T193449Z.tar.gz` preserves 949 affected paths across 1898 versions, including every captured current and retained preimage. Its per-member manifest was read back and verified. Archive SHA-256 `3692757f32b5cd4f72579c2b11a57fbf95c28b9631b64026b83ef81c457ea431`. The capture skipped 0 unavailable or concurrently changed versions. No repository path was written during the archive capture.

### 19:44 UTC containment and recovery

A follow-mode replay modified a large group of local files from 19:28 to 19:32 UTC. The restored native replica source shows an incoming follow stage while the origin is retired and synchronization remains enabled. The installed status message incorrectly described retirement as stopping future writes and incoming apply. The actual source uses the separately polled `.cache/f/sync.json` setting.

At 19:32:56 UTC I atomically disabled local replay in `.cache/f/sync.json` and saved the previous setting privately. Managed status confirmed synchronization off with the daemon running and retirement still active. Two samples observed 949 new lost-archive paths and no additions after the setting changed. The verified two-version archive contains 1,898 regular file members with no skipped paths. The shared store, retirement record and Git index were not edited.

I restored 105 product, framework and lock files in three hash-guarded batches. Each preimage matched earlier verified source or private custody. Concurrent recovery covered the EN 1998 shell and selected EN 1993 and EN 1997 paths under the same rules. A consolidated check at 19:38:40 matched 947 of 949 captured live paths to exact preimages, and both remaining paths were subsequently recovered by their schema owner. Additional stale trace owners were recovered separately from the verified producer after preserving the current versions. These files were outside the replica's lost archive case count.

A live-source ISO Cargo check started before the replay was fully understood. I cancelled that separate invocation while it waited for capacity. The exact Play producer continues in its independently held source. Source changes to the status wording now distinguish coordinator retirement from the local incoming-sync setting in both languages. The updated text's language and interpolation fields passed an independent Ajv check in `20261213T194045861Z-50944-epuh9p`. It has not been installed over the active daemon.
