# Fleet Worker G1 M06 Recovery

- The machine identifies as g1-m06. The hostname apply command requires an interactive terminal and administrator authentication.
- The configured shared store is /Volumes/semio-store. Local replica health reports it unreachable; fleet why-not-ready cannot read the fleet store, and replica status did not finish. Convergence cannot be established while disconnected.
- The standard repo launcher refuses with “Closed release source receipt required”. Its reinstall also fails at the neutral child with the same refusal. A previously installed repo generation was usable for read-only inspection and MCP.
- The readiness native stage most recently failed in repo installation or its dispatcher probe. Earlier attempts faced memory pressure; the current capacity report shows memory available, so that historical observation alone does not establish the present failure.
- The local replica health records manifest gaps requeued at save and existing conflict records, some with saved losing bytes under .cache/f/lost. Do not remove these files, seed, force a join, or publish a stale tree. The saved converge record predates the reported store outage and is not proof of current synchronization.
- Restore the actual shared store connection, verify replica state and preserved conflicts, repair the launcher from a validated current release, then resume readiness and verify scheduler registration.

## Recovery after the store returned

- The replica status command confirmed the NFS store reachable, synchronization on, and daemon PID 12757 running. It reported 122,565 incoming items and 1,693 retained copies under `.cache/f/lost`. Its shared-source manifest remained unverified. The existing replica is already enrolled and is catching up.
- Fleet readiness returned a current host report and a stale readiness-loop report. The supported `repo run repo-mcp:install` repair was started through the existing installed generation.
- The prior native dispatcher failure referenced a watchdog export that is now present in the worktree. Promotion also reported other files whose imports or schema fields did not match the same snapshot.
- The sole record in `unpublished-edits.jsonl` referred to the local fleet blocker log. Its recorded SHA-256 matches the first 577,638 bytes of the current append-only file, proving the recorded local bytes are still present. No forced join, seed, or delete confirmation was used.
- The build-agent supervisor log identified its latest startup exit as a closed Rust test policy mismatch. Ajv reproduced the extra `texts.retainedRefused` field. The local schema matched the g1-m03 peer by SHA-256 before editing. The schema now requires the existing bilingual message and Ajv accepts the authored policy and rejects its omission. The existing repo test suite was started.
- The supported installer built and published the scheduler helper, then exited because the captured Cargo workspace lacked the retained snapshot member manifest. The test runner was separately waiting for a source cut containing the dependency-capacity JSON schema. The mesh readiness restart returned `no-agent` and ended no processes. The replica daemon continued running.
- A fresh agent passed the Rust test policy check and reached a different startup error: the dependency-capacity JSON schema is missing locally. The fleet mesh confirmed the exact missing JSON schema and the Cargo manifest both exist on g1-m03. Both remained absent on g1-m06 at the time of the check. Targeted replica restore dry-runs were started to distinguish a deleted head from incomplete local application.

## Targeted recovery

- Both restore dry-runs returned no deletion candidates. The current local checkpoint contained both path/hash pairs, and the shared store contained digest-matching blobs. With the receive-only rebaseline marker still present, materialized the two absent paths from the verified blobs using atomic exclusive creation. Both local digests matched after creation.
- The agent and readiness modules imported successfully through `repo tools exec --light bun`. The Rust policy suite passed all 23 tests through the managed Bun tool, including Ajv and the Python oracle. The earlier full snapshot test attempt ended as not verified.
- g1-m03 had two of the other five manifests that local Cargo references, and three were missing there as well. A peer read of its workspace manifest was started to distinguish a stale local workspace manifest from missing files on both peers.
- A fresh agent registered with remote execution at 15:36 and the readiness beat resumed with PID 62604. The loop adopted a native stage that was already running, so no additional installer was launched.
- g1-m03 workspace Cargo.toml differed from the local checkpoint and omitted all five old member paths. Local Cargo.toml was preserved pending normal replica application. The local launcher on PATH matched the older frontend, while its current selection named the newer separately packaged frontend and dispatcher. Manual activation through the native publication command was refused because an original installer invocation is required.
- The newly live readiness loop reported the adopted native stage failed and scheduled a 1,200-second backoff. Its local heartbeat remained fresh, while the store readiness record still named the prior PID and `fleet why-not-ready` still reported stale readiness. This is separate from the remote execution registration. An active edit was observed in the readiness status watcher, so subsequent checks should use current source and records.

## Readiness publication recovered

- Readiness PID 62604 wrote its own full `ready.json` temporary record to the NFS origin directory, yet the public record still named PID 76129. The status watcher detected wedged writes and automatically replaced PID 62604. PID 66630 published a new public record. The fleet verdict then moved from stale readiness to native stage 1/6 with the prior dispatch failure as its current reason.
- All nine readiness store writer tests passed through the managed Bun tool, including the independent Python ordering model and late-rename cases.
- The supported local installer was started from the existing current release with `SEMIO_REPO_INSTALL_SOURCE=green`, `SEMIO_FLEET_STORE_ROOT=/Volumes/semio-store`, and this machine’s own origin and group. The installer and the original replica verifier were still running at this check. Existing rebaseline was left in control of synchronization.
- Repo found 24 macOS ARM release receipts. The latest candidate differs on the Cargo request schema; g1-m03 has a newer different checkout copy of that schema than g1-m06. The two next candidates differ on the host capacity schema, and g1-m06 has a newer different local checkout copy than g1-m03. Both existing local files were preserved.
- Green adoption rejected the candidates as incompatible and proceeded to a fresh native build. Its captured workspace reported four missing Rust members, down from six in the earlier install. The latest replica health still has no verified shared-source sweep.

## Promotion wait and the latest install result

- All four single-flight tests and seven bounded-wait behavior tests passed. The one policy schema test failed locally on `texts.currentExactSource`. The local policy file matched g1-m03 byte for byte, and Ajv independently accepted it against g1-m03’s newer schema and rejected it against the local older schema. No schema edit was made for this replication difference.
- The green-adoption installer exited 1. Its local build could not load dependency `semio-framework-repo-cli-build-request` from `⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml` in source snapshot `85da2434a6cb`. No fresh launcher was activated. The replica verifier was still live and the receive-only guard remained in place.

## Cargo preflight recovered

- The checkpoint payload digest verified. Its persisted apply queue held 127,220 entries at generation 4563, including 116,045 outside `.git/`. The public replica status nearer the same check reported 127,279 incoming paths.
- All manifests missing from the prior native source cut were present in the working tree at the next check. Four paths had bytes differing from their queued heads, so their existing bytes were left alone. Repo-managed `cargo metadata --format-version=1 --no-deps --offline --locked` succeeded and resolved 986 workspace members. A single supported installer retry was launched after verifying no other native installer was running.
- This worker completed six successful remote execution tasks in the last 120 build-agent log lines at the check. Fleet setup remained in native-stage backoff and replica proof was still pending.

## Lease import interrupted the retry

- The installer retry after the passing Cargo metadata check exited during the live lease import because `leaseTimeoutHolderOfV1` was absent. The same import crash stopped readiness and temporarily prevented the repo mesh read. The queued lease module did not contain the new export. While inspecting the caller, a concurrent worktree update supplied the helper and its type. No replacement was applied by this recovery task. A managed Bun probe then verified that the helper is a function and the readiness module imports on the live tree.
- Terminal UI access was denied by the computer-use tool. The hostname operation still requires the operator’s own interactive Terminal and password.
- A later check showed the transient lease helper had disappeared and the file now matched the exact older queued g1-m04 blob. The active readiness supervisor still reports `loop-failed`. The replica contains no conflict or unpublished-edit record for that particular path. The earlier helper body was observed in the read-only tool result, but no shared path was overwritten to restore it.
- While the helper was present, the two-process timeout test passed for every lease class, and the typed refusal and bilingual rendering tests passed. The same suite retained one failure because a separate cache reset module also constructs the timeout text. No change was made to that file.

## Readiness fallback and another incoming contract pair

- At 15:57 the supervisor’s exact live Bun probe returned clean for both readiness and agent. The existing supervisor subsequently recorded a failed live import and continued retrying sealed snapshot `112a99ba2c51`. Its sealed manifest does not list the JSON imported by its readiness dependency-capacity module, and none of the five local sealed snapshots listed that JSON. No sealed snapshot was modified.
- The fallback tests then stopped during import because the newly arrived build policy included `hostCapacity.estimates.quietMinimumMegabytes` while the local framework schema did not admit it. Independent Ajv validation reproduced the failure. The queued store schema blob matched its checkpoint digest and accepted the exact live policy, and the matching decision code was also queued. Existing source files were preserved and the replica remains responsible for applying those rows.

## Verified queued launcher fix and preservation audit

- Top-level fallback wiring in the local launcher still selected the newest sealed snapshot without passing either the refused-digest set or an import probe. The SHA-256 verified queued launcher from g1-server already wires both into the selection and runs role-specific imports. The readiness child wiring is also present in the newer agent source. No replacement was made over the existing local launcher source.
- Verified all 312 files with `.lost.json` records in the local recovery tree against their individual recorded SHA-256 values, totaling 8,556,381 bytes. There were no exceptions among those records. The one logged unpublished edit still matched the first 577,638 bytes of the current file. These checks cover recorded recoverable files and the one logged unpublished edit, not unrecorded local content.
- The published replica head for g1-m06 remained `g1-m06_145_710835_2153_1797724534557-000000-g1-m06`, unchanged from the earlier recovery check. The replica advanced to turn 166 while shared-source verification remained pending. The separate `repo replica verify` process was confirmed live.

## Confirmed replica baseline and operator action

- Decoded the checkpoint’s path book, local file table and apply queue. The on-disk capacity schema, capacity decision module and sidecar launcher each exactly match the last applied local replica hash, and each has a different pending store winner. This distinguishes known pending application from an unrecorded local edit to these paths. No current worktree file was replaced.
- `repo fleet why-not-ready g1-m06` still reports `loop-failed`. The shared-source verifier remains live. The daemon reached turn 170 and g1-m06’s store head was unchanged.
- The macOS local hostname still read `Uelis-Mac-mini-9`. The operator was sent the exact command printed by `repo fleet hostname apply` for an interactive administrator prompt.

## Verified capacity and launcher recovery

- The capacity schema, capacity decision module and sidecar launcher now match the exact queued g1-server store digests. The replica remained receive-only. Before each exchange, the helper verified that both the current baseline and incoming bytes were present by digest in the fleet store. Each exchange preserved the outgoing bytes until checking their digest. An unexpected concurrent edit would have been moved to the local recovery tree.
- The initial helper returned an incorrect post-exchange failure for the two capacity paths because a buffer shadowed the expected digest. Independent filesystem hashing confirmed both exchanges. The helper now keeps the expected digest and incoming bytes separate. No unexpected displaced bytes were found. The launcher exchange was also verified by filesystem hashing.
- The live capacity policy validated with managed Bun. The readiness and agent imports both passed the exact supervisor probes. The launcher fallback suite passed all 10 tests and 124 assertions, including its independent Python model.

## Build-agent restart and recovery

- A concurrent update to the live lease caller removed the invalid import. Both managed Bun imports passed; its bytes differed from the checkpoint baseline and store winner, so they were left in place.
- The directed restart stopped the old build-agent supervisor and returned a 30-second restart failure. The persistent replica supervisor subsequently started a new build agent, which registered with remote execution and started a fresh readiness child. A temporary repo-managed supervisor started while the failure was being diagnosed. It was stopped after verifying that the new build agent was owned by the persistent replica and that the readiness heartbeat was live.
- The restart surfaced a separate front-door startup failure in `dependency-heal`. The current queued winner has two declarations of `missingLockedBootstrapV1`. The queued bytes were verified and were not applied manually. The g1-m06 store head was still unchanged after the restart.

## Dependency-heal import and native stage

- The persistent readiness child adopted the native attempt already in progress. That attempt had captured the older dependency-heal module before recovery and logged the missing export, then refused an incompatible green fallback. The old error no longer reproduced when directly importing the live module.
- g1-server and g1-m14 returned the same malformed queued blob, with two declarations of `missingLockedBootstrapV1`. The fleet mesh returned a clean g1-m03 version. The peer bytes matched their announced SHA-256 and the identical durable store blob. Node syntax verification passed. The local baseline matched its recorded store blob, so the guard exchanged it atomically for the verified g1-m03 blob during receive-only recovery. Managed Bun verified the real module recognizes both locked packages and rejects an unmanaged path. The current published head did not change.
- The independent replica verifier remains pending. The persistent worker registered with remote execution and recovered after a heartbeat timeout, but the fleet readiness reader was still reporting a store-read error. A temporary process reported a potential macOS Network Volumes consent prompt. The operator was notified, and the hostname still read `Uelis-Mac-mini-9` on the last direct check.

## Fresh promotion result and replica boot restart

- The fresh official installer reached sealed tooling promotion, repaired around torn imports using its previous proven bytes, and then exited because tooling publication exceeded the 2,048 MB reservation under real memory pressure. The publisher records observed peaks to size subsequent attempts. Its green fallback remained incompatible.
- The two absent modules named in the promotion report were restored by exclusive hard-link creation from exact queued g1-server and g1-m17 store bytes. Both resulting hashes matched, and existing destination bytes would have been kept. The land resolver appeared concurrently with its exact queued digest and was left in place. The missing release-metadata export was restored from the SHA-256 verified queued g1-m04 blob after checking that the current local bytes still matched the durable checkpoint baseline.
- The persistent replica service restarted itself. Its initial git probe had reported `config-unreadable`, but both PATH Git and the macOS binary passed the exact read-only configuration probe when rerun from this account. No Git metadata was changed. The new daemon resumed applying shared source with the receive-only guard present. Shared-source trust remains unverified.

## Second guarded native retry

- The capacity ledger recorded 2,702 MB and 2,683 MB for the stopped tooling publication, which had received a 2,048 MB reservation. No limits or guardrails were changed. The next official installer waited for the live source to settle, entered its own memory queue and successfully sealed the preflight kernel.
- The previous `repo replica verify` request timed out waiting for the daemon after the daemon restarted. A new verification request was issued against the current daemon. The new daemon moved from initial scanning back to shared-source application. It has not yet written a verified trust timestamp. The published g1-m06 head remains unchanged.
- The receive-only daemon reapplied the malformed dependency-heal store winner over the temporary local g1-m03 recovery. Both versions remain in the fleet content store. Further native status is taken from the fresh installer after that transition.

## Complete-capture blocker repaired locally

- The second official installer sealed the tooling kernels and then refused the current-source installation with status `unstable` because its capture held back the native-storage provider and backend. The fallback green generation remained incompatible. Fleet status meanwhile identified g1-m06 as working in native stage 1 of 6.
- The storage compiler still imported the obsolete remount function. Its queued g1-m04 module calls the current `openPersistentNativeExistingImageV1(options, "remounting")` API. The old working-copy bytes exactly matched the durable checkpoint baseline. The queued module was applied with the existing atomic guard, and a live Bun import of the storage compiler succeeded.
- After the receive-only replica applied the current malformed dependency-heal winner, a local six-line repair removed only the duplicate declaration and retained the remaining function and all other winner bytes. Before applying it, managed Node and Bun independently imported the candidate, recognized both locked packages and rejected an unmanaged path. The original blob remains durable in the fleet store. The local replacement was exchanged atomically and its live import also passed. No remote head was published by the repair.
- A fresh official native install was started after these imports passed. The previous installer exited 1, so that attempt can no longer be adopted.

- After the latest receive-only application, rehashed all 330 metadata-backed recovery files, totaling 9,864,277 bytes. No size or digest differences were found. There is still one unpublished-edit record, and its recorded 577,638-byte prefix matches. The published head remains `g1-m06_145_710835_2153_1797724534557-000000-g1-m06`.

- The next installer sealed the native-storage fix, then held one release source because its schema lacked `definitions.cataloguePreflight.const`. The g1-m04 queued schema provided the exact definition. A guarded exchange applied that schema after verifying both digests in the store and confirming the local file was still at the checkpoint baseline. The failed installer also logged a missing `readCargoArtifactAuthoredPlanV1` in its fallback tool. That symbol is absent in both the current native provider and its live consumers, so a fresh complete-source run is testing the current contract instead.

- A direct managed Bun release import located the missing Cargo export in the TypeScript facade. A framework-wide search found both obsolete names only in that facade. g1-server and this worker had identical current provider bytes with both names absent, while the much older g1-m03 provider still included them. The identical stale facade on both peers and g1-m06 was preserved by its durable digest. The local guarded repair removed only those two unreferenced re-exports. Managed Bun verified the two retained functions and imported the live release entry successfully. A fresh official native installer is running after that check.

## Exact-source receipt writer restored

- The installer continued to reject the captured source after the facade and release entry imports passed. All ten current receipts lacked `exactSource`, including kernels captured during that installer. The current publisher matched g1-server and g1-m14 and contained no code to record that proof. The verified g1-m03 version retained the strict writer. Applying its complete older file would have reverted newer bootstrap retry handling.
- Restored only the strict current-source behavior into the current publisher, retaining the newer dependency-heal and bootstrap handling. A current capture cannot borrow proven bytes, hold files, accept holes, or accept drift before or after loader verification. The existing receipt validation and fresh-source checks remain in force. No existing receipt or pointer was edited.
- The existing publisher test suite reproduced the regression before the change with six failures and one passing test. After the guarded source change, both exact-source suites passed all eight tests and 97 assertions, including the independent SQLite test oracle. The fresh official installer has started.
- The live loader also reported one absent graph fixture. The exact g1-server store blob was validated as JSON and linked in only while the destination was absent. The initial test run exposed the loader's single-link check because the temporary link still existed. The temporary link was removed immediately and the live fixture now has exactly one link with the expected digest.

- The 16:33 installer produced exact-source proof for all ten live receipts and passed the completeness gate. Darwin ARM64 green adoption was incompatible, so it proceeded to capture a native build snapshot. The fleet verdict still reports work in stage native 1 of 6, and the direct macOS hostname check still reads `Uelis-Mac-mini-9`.

## Rust source admission recovery

- Cargo planned the release from a 189,443-file sealed snapshot, refreshed its lockfile inside the copy, and refused the Rust capacity gate because its declared `grant_ladder` file was absent from both the captured and live trees. The exact g1-m04 queued file was restored by exclusive link with the temporary name immediately removed.
- Scanned framework Rust explicit module paths and checked the reported absences against the replica checkpoint. Seven additional referenced Rust files were confirmed as absent locally with durable queued winners and no known local baseline. All were restored without overwriting existing bytes. Independent reads verified all eight digests and a single filesystem link for each file. Apparent missing references without matching queued blobs were left alone.
- The persistent readiness loop has begun its next native attempt and is waiting in the host memory queue. No second installer was started.

## Replica resilience companions and next native retry

- After a 255-second managed memory wait, the automatic native attempt refused the live resilience module. Its local schema lacked `SealRolesPolicy`, and its attestation support lacked `roleClosureV1`. The two g1-server queue blobs contained the exact required entries. Both current paths matched durable checkpoint baselines before the guarded exchanges. The live resilience import and targeted definition/export assertions passed. That automatic attempt exited on the previously captured refusal.
- Started the official installer behind the documented capacity governor with a 3,072 MB request. The earlier capture peaked at 2,702 MB under a 2,048 MB reservation. This uses the normal host floor and queues behind other active work.

- The checkpoint had 123,818 pending entries, of which 112,645 were checkout paths and 11,173 Git metadata paths. The current verification request is still in flight. The manual capacity wrapper remained queued behind host pressure. The readiness service started a separate native installer under its own grant, so the manual queued duplicate was cancelled only after checking process ancestry. The persistent readiness service and managed native run remained live.

## Older-receipt retry regression

- The 16:48 managed retry refreshed all nine kernel receipts, but the verified door receipt still dated to 16:33. The early decision treated any fresh verified tree as reusable, while final admission also required capture after the command started. The existing complete-source gate correctly refused the mismatched group.
- Reproduced that mismatch with a regression test that starts a second install against an unchanged, verified tree. Before the fix it exited 75 without calling the publisher. Both early decisions now enforce the current command's capture timestamp, and the same source must be freshly verified again. The fixture's unchanged digest receives a newer witnessed receipt. The two exact-source suites now pass nine tests and 101 assertions. No receipt was edited manually.
- The official installer is running with the timestamp fix and the eight verified Rust module restorations in place.

- The 16:52 native retry wrote ten qualified receipts for that invocation and froze all eight recovered Rust modules. Cargo source admission advanced from unit 16 to unit 245 of 594, then refused the missing native reinstall diagnostics module. The next checkpoint now carried that g1-server blob. Restored it and the newly queued capacity charge-report test module with exclusive creation, independently verified both hashes and single-link regular files, and started a fresh official installer. The earlier capture log remains in the ticket audit.

- Cargo passed full frozen source admission on the 16:55 install and began compiling real crates. Its retained check stopped with E0432 in snapshot projection because the retained-clone contract had not yet applied its shared-root exports. The two types already existed in the local and frozen source. The local contract still matched the durable checkpoint baseline, and its verified g1-m04 queued file adds both exports. Applied that exact file and started a new official installer after the failed check exited.

## Retained Cargo artifact diagnosis

- The 17:02 installer froze the corrected retained-clone contract but failed at the same Rust imports. Verified the sealed contract and both crate facades byte-for-byte against g1-server and g1-m03. The retained-clone dependency records still dated to the preceding build and did not list its newly imported shared-root source. No source was changed based on that repeated compiler error.
- The supported targeted fresh-lane Cargo check did not reach Cargo because the already sealed snapshot could not acquire compiler partition custody as an independent invocation. Started a new official installer with compiler-unit cache reuse disabled through the documented local option. The normal frozen source, custody, Cargo verification, and release proof checks remain enabled. No cached data was deleted.

- At 17:13 rehashed the expanded recovery archive. All 333 metadata-backed files matched their recorded hashes and sizes, totaling 9,877,134 bytes. The one logged unpublished prefix still matches. The head remains at its original fleet digest. The cache-free official retry is in the host memory queue.

## Independent synchronisation pause

- At 17:14 discovered the live daemon in `sync-paused`. The external marker `.cache/f/sync.json` explicitly declares a deliberate pause and has a 17:04:52 UTC modification time. The daemon logged the transition at 17:05:26 UTC. No tool in this recovery requested that pause. The separate receive-only rebaseline marker still exists, and the published g1-m06 head remains unchanged. The operator was asked whether to resume the deliberate pause. The native installer is independent and continues.

- The compiler-unit cache-free build reached real Cargo work and exposed two capacity-ledger errors: the receipt declared `prepare_child` twice, and the borrow module lacked its exported `observe_ancestor`. The two exact g1-server queue blobs remove the duplicate and supply that function. Both local baselines and both winners were verified against durable CAS bytes before the guarded exchanges. The cache-free installer is retrying with the corrected pair. The deliberate replica pause has been left in place pending operator direction.

- The second shared-source verification request timed out while waiting for the now deliberately paused daemon. Its trust record still has no verified timestamp. The 17:20 UTC macOS check still reports `Uelis-Mac-mini-9`. The outstanding administrator operation is the hostname command already sent to the operator.

- The 17:18 installer froze both corrected capacity files and then identified a newly introduced missing file, the borrow supplement. The current queue held the exact durable g1-server supplement blob. Rescanning explicit Rust paths identified that source and two additional referenced test modules with matching queued blobs and no local baseline. All three were restored with exclusive creation and verified as single-link files. The cache-free installer is trying the completed set.

- The 17:27 native retry sealed all three new files but found that the borrow supplement itself referenced a missing worker. Verified the exact g1-server worker blob, walked its explicit module and include edges, and found no further missing dependencies in that chain. The no-clobber restore installed it as a single-link regular file. The cache-free installer is retrying the complete chain.

- Synchronisation was switched back on externally at 17:34:47 UTC. The pause marker disappeared and the daemon resumed `apply` under the same receive-only rebaseline. The original published head remained unchanged. Started a fresh read-only replica verification after observing the resumed daemon.

- The 17:33 installer froze the verified worker and passed source admission. Rustc then exposed two further API-version mismatches: light-lane calls still used the old split evaluation arguments, and the capacity child crate lacked the parent-booking and supplemental authority types. The durable queued light-lane and child sources have the matching APIs. Both were applied from verified baselines, and the recursive check visited ten related sources without detecting another missing module. A fresh cache-free install is running.

- The 17:41 cache-free build compiled or checked 230 Cargo packages, passed the earlier capacity API errors, and stopped at a missing `checkout_snapshot_base` helper. The local helper still matched its durable baseline and the g1-m04 queued file exports the required function without introducing additional module paths. Applied it atomically, verified the resulting digest, and started a fresh cache-free install.

- The 17:47 cache-free build reached 373 Cargo packages, passed the checkout base helper, and failed on two old `HolderSample.observed_megabytes` callers. The exact g1-m04 queued sources use the new footprint API and verified ancestor-observation entry. Both paths still matched their durable local checkpoint baselines before atomic replacement. A fresh cache-free install is running with the two current callers.

- The 17:54 native build reached the replica CLI after passing the footprint API correction. The frozen replica-verbs manifest lacked process identity, the replica entry crate and libc required by its current source. The verified g1-server manifest declares all three, and both repository-relative dependency manifests exist. The current manifest matched its durable local baseline before atomic replacement. The new official retry will resolve its Cargo lock inside the frozen build copy.

- The 18:00 install waited behind detached local group promoter PID 3370 for its 90-second bound and then fell back because green was incompatible. The claim pointed to the `tooling freshness check` at a 401 MB grant and an active capacity wait. A guarded attempt to cancel only that queued background worker declined because the process had already exited. No signal was sent, no claim or cache file was edited, and a fresh foreground installer was started.

### 18:10 UTC Native CLI contracts

The installer compiled across 400 packages, then failed in the split admission and serve crates. The sealed snapshot had the monolithic reinstall module, an initial admission manifest without two dependencies, and a launcher-context version without the operation index requested by serve. The receive-only worktree adopted three exact store-backed queued files after validating their paths, dependencies and digests. Both displaced Rust files are in the store. The previous manifest, absent from the store, was atomically displaced into the local recovery area with metadata and rehashed successfully. A fresh canonical installation will check this set.

### 18:13 UTC Replica proof still open

Verified 334 metadata-backed recovery files totaling 9878282 bytes. Fingerprinted 1067 older files lacking checksum metadata, totaling 67770297 bytes, as `ff6fb0c13b8d42ec643f59db2f5e43fbe6b7a728186b4a9cae01e0f5a5b3a3d3`. The latter fingerprint records the current archive, with no older independent digest for comparison. The replica briefly lost the store and resumed applying changes. Its content-compare register pass has reached the end; the preserved-local-files sweep waits for the apply queue and origin cursors before it can finish. Left the receive-only safeguard in place.

### 18:19 UTC Split graph reset and leases commands

The three corrected CLI files were verified inside the sealed install snapshot. Cargo passed the prior import errors and reached the now standalone native graph-reset crate, which still imported its launcher context through the old parent module. Examined 263 repo Cargo manifests and found one other obsolete crate-root import in the split leases command. The exact queued g1-m04 replacements for both files refer to the current declared dependencies. Applied both through the receive-only exchange after matching both complete old and new store blobs. Started another canonical installer run.

Read-only process samples showed the running replica spending several seconds on remote directory and fleet head I/O in the automatic lag-snapshot probe. The loop can immediately repeat a slow or below-threshold probe. Added fixture expectations and an independent SQLite check while preparing a targeted native regression test. The marker and the remote publication head were left alone.

### 18:24 UTC Native replica probe backoff

Three further process samples showed the native replica in automatic jump probing, opening remote origin directories and reading heads. The implementation reread the entire origin set after a below-threshold result because it marked a probe only when it searched for a snapshot. A slow probe could also consume its own cooldown because the timer started before I/O. The local Rust fix counts a head probe even when no snapshot is needed and starts the same policy cooldown after it completes. No catch-up threshold, journal validation, snapshot admission or receive-only condition changed. The actual Rust probe failed the at-head scenario before the change and passed four fixture cases afterward. SQLite independently reproduced all four results. Installed only the source and tests in the receive-only worktree using verified old blobs. The running replica still has its previous binary and needs a normal build and adoption before throughput can be measured.

### 18:26 UTC Limits and resident-client contracts

After the graph-reset and leases updates, the sealed native build found the old crates provider behind the limits boundary and report, and the resident client Cargo manifest used a package name without the required Rust alias. The exact g1-m04 limits provider supplies the existing reporter's Closure.source and the boundary's six-argument walker. The exact queued resident manifest adds the machine_state alias. Verified the previous limits provider is in the store and retained the entire previous resident manifest locally under the recovery archive before continuing. Verified all three relevant byte sets. Started a new canonical build.

At 18:31 UTC opened the exact fleet hostname workflow in macOS Terminal for interactive authorization. The native repo process was confirmed attached to a Terminal session. macOS still reported the previous hostname at the point the prompt was opened.

### 18:33 UTC Observed Cargo grant interface

The installer snapshot contained all native limits, resident-client and replica probe changes. Rust passed the prior diagnostics and then rejected the capacity command because its Cargo grant provider was missing AttemptObservation. The exact g1-m04 queued provider implements the caller's observed configuration and re-exports the parent and supplemental authorities already present in the child gate. Verified the previous file and both store blobs before applying the queued version, and started a fresh canonical build. The current fleet source head is still the original g1-m06 head and the recovered archive's 335 recorded files pass their checksums.

### 18:36 UTC Replica verify route

The older installed replica verification command timed out after one hour. It left a nonce for a TypeScript daemon control channel. The running replica is native, and the live Rust daemon has no handler for that request. The current CLI source already calls the standalone verifier directly, so repeating the obsolete command cannot establish convergence. The native daemon is still applying changes and has not recorded a verified shared-source sweep. The current receive-only safeguard remains required.

### 18:39 UTC Final native CLI crate

Rust reached the top-level repo CLI after passing the earlier dependency failures. Its local entrypoint contained three unpublished crate-split imports, so retained them while applying only the incoming fixes for the duplicate build request alias, the launcher command parser and the serve crate import. Also adopted the exact queued compiler scheduler and two broker growth modules after checking their aligned interfaces. Preserved the full previous local CLI and broker port in the recovery archive and rehashed both. The canonical retry is running.

### 18:44 UTC Independent checkout verification

The standalone current verifier folded 23 origins and checked 405618 worktree entries. It reported 2067 differences and zero read refusals. By kind: 743 content mismatches, 108 extra local paths, 1215 missing paths, and 1 register-state mismatch. It also recognized 10886 already packed or pruned loose Git objects separately. This audit ran while the daemon followed peers and did not update trust or receive-only state. It establishes that the checkout differs from the folded store and needs continued application before authorizing publication.

### 18:49 UTC Retained native Cargo lane reused an obsolete artifact

The scheduler function existed in the captured native source, but Cargo reported its retained scheduler artifact as fresh and served an older metadata file. Disabling the repository unit cache did not prevent the pooled Cargo build directory from reusing that artifact. Reproduced the missing fresh-lane request in the actual retained relay's lane-selection function, added the existing fresh-lane option only for retained checks, and kept ordinary checks on their regular lane. Also updated the pre-existing companion test to exercise the current snapshot-owner entry point instead of an obsolete helper. The complete targeted suite passes both tests and 17 assertions, with SQLite confirming the fixture decisions. The new canonical installer is running with the revised relay. No compiler cache directories were cleared.

A read-only checkpoint audit at generation 4624 found 107,637 queued same-content checkout puts, 719 other known checkout rows, 1,893 checkout rows without a known register row, and 11,173 Git metadata rows. The live replica implementation already has a metadata-and-bytes guard that can settle identical puts from the local disk. The supervisor still runs the older binary, so that path and the probe cooldown need measurement after the supported native build and adoption.

### 18:52 UTC Automatic exact-source compiler wrapper

The supervised attempt admitted all 594 source units and then failed when the optional Cargo unit-cache wrapper returned 1 for the compiler version probe. That attempt started before the fresh-lane change. The retained check was still requesting the optional cache wrapper by default. It now requests a fresh compiler lane and no unit cache for retained source only, the same uncached compiler path already proven to execute the real checks in manual recovery. The existing live Cargo relay still requests its normal unit cache. The test reproduced the incorrect cache request before the change, then both retained relay tests passed with 17 assertions and SQLite fixture confirmation. The manual installer was already running with the unit-cache environment opt-out and continues.

At 18:55 UTC the isolated canonical native run passed the top-level retained Rust check in 42.14 seconds, after the previous run had reused obsolete scheduler metadata. The checked source snapshot is b881ae8594dc. The installer remains responsible for source confirmation, release build and activation.

### 19:08 UTC Scheduler helper built and published

The scheduler executable and its source-bound receipt were created at 18:55:49 UTC. The installer remained active while fleet artifact sharing completed. Its log now confirms successful publication of the Darwin ARM64 scheduler helper and shows the main release Cargo workspace selection beginning. No waiting lease or deadlock was reported for the current installer. All 342 metadata-backed recovery files rehashed successfully, and the 1,067 older files retained the identical archive fingerprint. The g1-m06 source head remains unchanged and its receive-only marker is still present.

At 19:13 UTC the automatic stage hit a real overlapping promotion and waited through its bounded window before entering the green-only fallback. The detached promoter was alive and had lent its small initial reservation while queued to grow to 2,048 MB. The foreground main release was already compiling under its own grant. Left both managed processes under their normal admission rules.

At 19:20 UTC the replica supervisor had replaced the previous lock owner. The new authoritative replica reopened the persisted checkout and reached its register-repair step. The receive-only guard and g1-m06 publication head were checked again, and the readiness and build-agent heartbeats were fresh during the transition. The release was still compiling; this supervisor restart is separate from the pending native installer activation.

### 19:23 UTC Root capacity failure exercised in the release build

The full release compiler reached 612 activity records. The semio-framework-repo-cli unit estimated 2,371 MB against its 2,048 MB parent reservation. It requested 323 MB and received the larger live grant immediately, then continued. A later growth request reported a capacity wait and remains governed by the normal host floor. The replica supervisor finished reopening its checkpoint and started a new build-agent and mesh sidecar, with a fresh agent heartbeat. Its source trust timestamp remains unset and the receive-only guard remains in effect.

### 19:35 UTC Native release selected, public dispatcher upgrade pending

The full release built both executables and wrote the closed release source receipt. The native installer selected generation 10a7c764e5ff, and its pointer, receipt, frontend and dispatcher hashes agree. The selected frontend answers its version command and passed the native replica self-check. The installer returned 2 during its later public-entry smoke test, where the older frozen dispatcher still rejected the receipt. The installed dispatcher is from an earlier release. The standard dispatcher promotion policy keeps it unless a configured signing requirement approves the replacement, and the local diagnostics found no configured requirement and zero valid macOS code-signing identities. Asked the operator for the fleet's approved upgrade workflow.

Separately staged the exact active release frontend through the existing local fleet daemon staging function, which self-checked it again before the atomic replacement. The previous managed daemon executable was copied and verified byte for byte before staging. The new executable and associated source digest are now in the managed local entry. The supervisor must finish adopting it and the replica must still prove convergence. No manual publication, public dispatcher rewrite, or marker edit was used.

### 19:41 UTC Rebuilt daemon is running receive-only

The supervisor completed the automatic takeover and the new daemon reported native source digest 3b06e49e9e89, matching the verified selected release. It completed an apply turn and its work-agent heartbeat is fresh. The daemon correctly says that this locally staged release is not a pinned, sealed, or green binary of the store and therefore will not publish source. The existing remote rebaseline marker also remains in place. The previous daemon executable is retained as a verified rollback input while the supported release trust and public dispatcher steps are pending.

### 19:46 UTC Next readiness run's decoder dependency

The later supervised install captured newer source and failed because the owned DSL decoder used NativeRetirementDecodeControl without declaring the crate that exports it. Added the exact relative path to the existing native decoding loan crate. The previous manifest bytes were verified in the store before the receive-only exchange. Managed Python TOML parsing and locked, offline Cargo metadata both verified the dependency resolves to the same crate. The live Cargo.lock was hashed before and after the check and did not change. The next supervised native run still needs to compile the new checkout. The previous unpublished blocker-log prefix and the original source head were reverified with no differences.

### 19:50 UTC Cargo frontend request contract

The managed Cargo ingress panicked before its compile because the installed frontend embedded an older request schema with no sourceDigest or releaseTransaction option. The live schema and g1-server matched that older digest. A read-only authenticated mesh request returned the exact newer schema from g1-m03, with its byte count and hash verified. The revision adds the retained-release transaction and capture definitions and preserves the existing policy definitions. The current schema rejected the existing held-source fixture. The newer schema passed all 19 authored valid request cases and the closed configuration in Ajv, and still rejected malformed digests, wrong field types and unintended fields. Adopted that exact peer schema locally behind the receive-only guard and retained the previous durable store blob. The active frontend must be rebuilt to embed the newer schema; its separately staged daemon is already running.

### 20:08 UTC Independent verification and the provisioned signing requirement

The managed Cargo ingress declined a separate direct compiler attempt because it lacked the original enforcing launcher. The supervised install is exercising the normal source and compiler pipeline. It began another sealed promotion at 20:06 UTC.

The independent read-only comparison folded 23 origins and checked 407,725 paths. Differences dropped from 2,067 to 210, with 112 content differences, 82 extra-local paths and 16 missing paths. There were zero read refusals. It separately identified 3,167 loose Git objects already accounted for by pack retention. The native comparison has reached 446,202 of 446,370 paths and still reports the receive-only rebaseline.

The machine has the repo's dedicated signing keychain. The default macOS keychain query did not show it. The repo's signature verifier confirmed both selected executables satisfy the exact recorded certificate requirement, and the previous public shim does not. Retried the canonical installer with that machine requirement; no signing policy, marker or public launcher was edited by hand.

The entry supervisor declined a same-version refresh. The managed and worktree boot program both carry version 56 and differ by one source line, which extends the boot closure scanner to compact import/export syntax. The installed bytes still match the approved local manifest.

The signed full installer retried against sealed snapshot 56fdd191e982. The supervised run held its active lease, so the parallel attempt timed out after ten seconds waiting for the snapshot and stopped before dispatch promotion. No lease was cleared and the holder continued. The install script also refused a standalone invocation without its Original parent, so installation continues through the canonical run.

The live boot program passed its own supervisor and fallback self-tests at version 56. The native replica is responsive and returned a locally verified daemon heartbeat. The fleet still reports the worker in its native readiness stage. The published source head stayed at segment 145, event 2153, while incoming files continued to apply.

### 20:20 UTC Compiler image headroom and the recovery archive

The supervised native run completed the optimized compile step in 1 minute 35 seconds and moved past the previous decoder error. Its main release writer then reported 4.18 GiB free in the compiler image against 4.25 GiB required. The request to collect Cargo cache entries failed at the nested Original selection. The host volume separately had more than 47 GiB free. Dry runs from the verified native frontend reached both supported cache selectors, including the compiler image's exact unit area and capacity. Neither found any eligible bytes to reclaim; no collection was applied. The canonical signed retry sealed newer snapshot b26dc523e8db and inherited the verified native frontend in both of its Repo binary settings.

Rehashed 371 metadata-backed entries under the local recovery area, totaling 15,006,131 bytes, with zero digest or size mismatches. The fleet head still reported the original g1-m06 segment and event count. The native attestation now says the journal basis and file register agree. Its incoming checkout queue was between one and three entries in the successive attestations, and its own comparison still holds the rebaseline marker while it waits for the remaining apply and sweep.

### 20:23 UTC Native compare complete and release blockers cleared for another retry

The managed replica comparison reports rows complete and done, and its last pre-restart attestation recorded zero checkout or incoming entries. The rebaseline marker is still present and there is no verified publication trust timestamp. The original source head, segment 145 and event 2153, remains unchanged. The daemon restarted automatically and is applying its next turn under the guard.

The newer signed retry confirmed that the shared source restored the older decoder manifest while the daemon remained receive-only. Its frozen manifest lacked exactly the one dependency the previous successfully checked snapshot included. Reinstalled the proven dependency-only version with the existing receive-only atomic-exchange helper after matching and rehashing the displaced bytes against the store. A new canonical signed retry is active.

The managed idle-lane fallback retired two generated compiler cache lanes after its lease and receipt-retention checks. Free space in the measured compiler image rose from 3,954,532,352 to 5,076,746,240 bytes, above the 4.25 GiB writer floor. The cache-only recovery did not touch the checkout, replica archive, or fleet store. A local challenge signed with the g1-m06 fleet cache-write role verified against the registered public key and published no document. The machine signer's release pair passed the separate platform signature check.

### 20:26 UTC The native daemon resumed publishing after its own comparison

The managed supervisor restarted the native daemon and kept the completed comparison. The daemon subsequently removed its receive-only marker itself and published one changed file and zero deletes. The prior segment 145 prefix remained in place through byte 710,835 and event 2,153. The first 399 appended bytes were exactly one put for the owned DSL Cargo manifest. Its event names the old shared digest d3ad3921af42 as its base and the tested dependency-only manifest b011761a1792 as its new digest. Both files were re-read and rehashed in the store, and the published digest matches the local file. No unrelated source event had appeared in the origin journal at that check.

The signed retry's retained preflight passed in 52.18 seconds. The active compiler image again approached the floor during that step. The managed idle-lane fallback retired two more generated lanes after its lock and receipt checks, leaving 5,392,023,552 free bytes in that image. The native release is still running. macOS still requires Terminal confirmation and sudo for the hostname.

### 20:29 UTC Independent comparison after the managed guard lifted

The next independent run checked 404,159 paths across 23 origins with zero read refusals. It recorded 200 differences at its read point, comprising 104 content differences, 84 local-only files, 10 incoming paths it had not yet seen and two journal-state differences. Both state paths existed on recheck. All ten incoming paths already existed locally on immediate recheck. Thirty-three of the local-only files had modification times preceding the guard, and all 84 were still present locally. The replica's latest attestation still had an empty checkout queue, but briefly changed its basis to a saved snapshot, which withholds publishing until the journal basis returns.

The next published g1-m06 event was the new recovery ticket helper, with no preceding path. Through event 2,155, the only other source event after the guard lifted remained the reviewed one-line dependency change against its exact durable base.

### 20:30 UTC Retried under the incoming server-only Green publication policy

The repository received a change limiting Green generation publication to the fleet server. The prior sealed checkout still included an installer that could publish Green from a worker. Cancelled only this recovery's earlier canonical run through its verified process and let its owned execution unwind. The run log confirms cancellation and lease release; no installation or Green publication had begun. The managed retry immediately began sealing fresh entry points. Verified that the new process still has the provisioned platform signing requirement.

The managed retry froze snapshot 678329b33060. The installer in that exact frozen tree includes the server-only Green rule. Through event 2,176, the resumed origin published 23 puts and zero deletions. The two existing downstream Cargo.lock files changed only by adding the same missing decoder dependency edge. The earlier and new blobs of those lockfiles were re-read and verified. Six more lockfiles arrived as first puts without a prior path. The other events were the decoder manifest, the worker's blocker log, and the recovery ticket's inputs and findings. The live attestation returned to journal basis with an empty checkout queue.

At 20:33 UTC the fleet's native replica attestation reported synchronization complete, journal basis, and zero queued checkout entries. This establishes that source participation is restored. The scheduler still reported the worker in native setup, during the new signed installation.

### 20:38 UTC Hostname and automatic readiness retry

macOS reported LocalHostName semio-g1-m06 and the waiting Terminal process had exited. The managed hostname command then confirmed the name and returned success without another rename. The readiness supervisor and work agent both had fresh heartbeats. The automatic native retry reached the busy snapshot path, waited its 90-second bound and logged that it was waiting and retrying rather than ending the stage. Its holder is the live detached sealed-promotion group process 50835. The concurrent signed release compiled its retained preflight and has started native release compiler work under the current server-only Green policy. Both builds remain governed by the host resource broker.

At 20:42 UTC the automatic run moved past the busy promotion into a sealed local build. Green candidates were rejected because their receipts covered one to three different contract files. The automatic retained preflight passed in 1 minute 27 seconds, then its compiler image measured 3.90 GiB free and reopening the native image under its lease timed out. The readiness loop scheduled the next retry for 21:05 UTC. The signed release remained active and the lease registry showed live holders on the compiler image. Used the managed cache fallback to retire only four eligible idle lanes, restoring the image to 5,589,803,008 free bytes. No live lease was cleared.

### Source and ticket paths recorded by recovery commands

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/apply-fleet-hostname.command`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/apply-verified-capacity.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/catch-up-probe.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/check-catch-up-probe.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/check-fleet-release-role.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/check-install-requirement.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/findings.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/reclaim-compiler-headroom.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/restore-absent-store-files.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/stage-verified-native-daemon.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/verify-replica-direct.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M06/🎫️ticket.json`
- `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock`
- `🌎️hub/Cargo.lock`
- `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock`
- `🧰️framework/Cargo.lock`
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🌱️supplement.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🔌️worker.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/inheritance.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/learning.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧒️child/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️charge-report/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪪️footprint/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🔖️identity/🌲️owned-descendants/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️observed/🏠️child/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🔐️pending/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🌱️transfer.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🔌️growth.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/📜️diagnostics/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/📜️diagnostics/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🧾️evidence.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/⌨️command/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts`

### 20:58 UTC Third-party receipt of the restored source participation

The fleet server and worker g1-m11 both attest that they have consumed through the current g1-m06 head, including the reviewed decoder event. g1-m03 and g1-m17 are still replaying saved state and have 22,856 and 12,823 incoming entries respectively. The worker's retirement record remains lifted. The repo's documented installation-only route was queued using the already verified release pair and the machine signing requirement. It is respecting the active full install's exclusive gate.

At 21:01 UTC, after the replica had resumed publishing, rehashed the original 577,638-byte unpublished blocker-log prefix. It still matches the pre-recovery journal record. The previous fleet version named by the new blocker-log event also rehashed successfully in the content store.

### 21:09 UTC Verified the sourced work published after the guard lifted

The outgoing journal included versions of files from a separate sourcing ticket whose checksums differed from the previous fleet versions. Temporarily paused this worker's replica through the authenticated fleet gate to audit the batch. The based sourcing edits were written after the original receive-only marker. The reviewed changes adapt existing tests and commands, including the managed Repo binary and current checkout APIs. The repo's read-only stale replay scan found zero candidates in both the latest batch and the entire resumed publication window. Its JSON result was complete, although the installed CLI then exited while rendering the unpopulated reasserted summary field.

Rehashed all 100 referenced previous and new blobs across 81 published puts. No blob was missing or mismatched and no delete was published. No versions were replayed or rewritten during the pause. Resumed synchronization through the same gate after the audit.

### 21:19 UTC Reduced competing native work while preserving installer checks

The host reached memory pressure with both the automatic native build and this recovery's full signed build actively admitted. Verified that the independent readiness supervisor was still building and that the previously built canonical frontend, dispatcher, and closed release receipt still held the known signed digests. Cancelled only this recovery's duplicate full-build wrapper. Its owned execution logged cancellation and lease release. The queued standard install-only operation then acquired the exclusive installer gate with the provisioned platform requirement. Its run record confirms the documented exclude-dependencies flag. All installer receipt, signature, ownership and smoke checks still run, and the automatic readiness build continues separately.

### 21:21 UTC Public Repo dispatcher repaired

The install-only run completed with exit 0. The installed public entry now hashes to 74e74a5c95a8, the verified, provisioned-machine-signed dispatcher for selected release 10a7c764e5ff. The normal public launcher completed its version command and local replica status. The install's public help and tool dispatch probes passed, and the managed graph service started. The installer reported that this worker did not publish Green or native release artifacts. The independently owned readiness loop continues in the native stage.

### 21:29 UTC Partial readiness after the signed public install

The fleet now accepts the last known setup as ready while its native refresh runs. The exact why-not-ready reply still says “ready but degraded” and withholds tools, Cargo and run. The older failure is still the reported degradation; the current native attempt passed its optimized preflight and admitted the scheduler source. Cancelled a queued stop request for the newly restored idle graph service before it took effect. That service remains part of the installed setup. Full scheduler readiness is still pending.

At 21:34 UTC the restored graph service still had zero workspaces, queued requests or requests in flight. Its 1,536 MB broker reservation was holding up several compiler-growth requests. Stopped the idle service through the repo's draining host command during the native refresh. Verify it running again after the refresh and before closeout.

At 21:54 UTC the compiler image approached the writer's configured space floor again. The same managed idle-lane retention procedure retired generated cache lanes and measured 5,850,689,536 free bytes afterwards. The automatic native build remained active and had advanced to 364 compiler records by 21:59 UTC. The public signed launcher remains installed. The graph service is still due for a restart check after the refresh; the scheduler continues to withhold native capabilities while the refresh is in progress.

### 22:40 UTC A new protected fleet rebaseline began

The active native build reached 455 compiler records, then waited on new 512–1,024 MB compiler-growth grants under host memory pressure. The local replica, worker and readiness heartbeats all stopped around 22:27 while the server and other peers continued reporting. The mesh gate still responded. A new marker appeared at 22:40 UTC with by=mesh-gate and reason=remote-rebaseline, alongside supervisor activity attaching the managed cache images. This recovery did not request the new rebaseline. The local automatic native compiler process is still present. The new receive-only guard is authoritative until the daemon completes its own comparison.

### 22:44 UTC Confirmed macOS access failure and prepared the stable fleet host

The macOS TCC log records a failed code-requirement match for the existing Documents-folder grant to `~/.local/bin/repo` at 22:26:58 UTC, matching the simultaneous heartbeat stop. Native sampling found the old daemon in an ordinary file open and its heartbeat writer in rename. The old replica LaunchAgent still launched the shell directly, and the stable host app had not been created on this machine. The managed identity command reused the provisioned certificate and built `SemioFleetHost.app`, which its verifier classed as stable. Opened macOS Full Disk Access and revealed that exact app in Finder for the user's approval.

Prepared the repo's existing service-definition reconciler in its pending-only mode. It validated this worker's identity, worktree and store, and started its standard five-minute quiet period. The reconciler generates the current LaunchAgent, retains the installed definition and rolls back if the new service cannot start. Application is pending the user-controlled Full Disk Access grant. The fresh fleet rebaseline remains in force.

### 22:56 UTC Restored the signed host in the macOS service renderer

The fleet journal contains both a signed-host integration and later topology writes that dropped it. The live renderer was an exact match for its existing fleet blob, SHA-256 `45c137d2c86bc4c91313763fdc460a2b78d05c06a72eb9ebf950e1b035e237d3`. The original integration was independently verified from fleet blob `615d404263668a3cfd266f0921a0297c29d81231f0e8931dcea061d232774ab8`. Under the receive-only guard, restored exactly its import and macOS LaunchAgent argument expression onto the latest local renderer. Leave all other source lines and both durable fleet blobs intact. The one surgical change now hashes to `f828cabcf969ad426b596ea9baccdb9fb4766a4b64fda370227f84d11e5e0626`. The existing cross-platform worker-service contract now passes all 35 assertions. The canonical reconciler staged the updated definition in pending mode with a five-minute quiet period. Neither the installed plist nor its environment has changed.

The macOS property lists also passed an independent Python `plistlib` check for the signed host in replica, compaction and worker status. The replica keeps its existing shell, boot entry and arguments. The wider topology suite moved from 73 passing and 8 failing to 74 passing and 7 failing. The remaining topology failures are in preflight expectations. The service suite passed 16 tests, including actual launchd replacement and rollback, and still has one unrelated fixed Linux unit oracle failure. The guarded reload helper refuses to change even the local plist until its launchd access probe has returned exit code 0.

At 22:58 UTC, rechecked the entire published g1-m06 journal since the initial protected recovery. It contained 157 put events, no deletes, and 197 unique prior and current object hashes. Independently rehashed every referenced blob with zero missing or mismatched values. The renewed receive-only marker was still set. The latest scheduler check reported that the machine showed no sign of life for 31 minutes. The signed launchd probe is active and waiting to open the existing Documents checkout file.

At 22:57:55 UTC macOS attributed the protected read from the fresh launchd probe to `tech.semio.fleet.host` PID 72729. Its unified log entry for `kTCCServiceSystemPolicyAllFiles` returned `authValue=0`. The current signed host is therefore the responsible app and its Full Disk Access grant was absent when the probe started. At 23:01 UTC the five-minute definition quiet period had elapsed. The current service and its plist are still in place while the grant is pending.

At 23:14 UTC, the scheduler still reported g1-m06 readiness unverified, with no sign of life for 47 minutes. The exact publication head was still 2,310 events, the renewed receive-only marker remained in place, and the last local replica heartbeat remained at 22:26:59 UTC. The consent-gated service definition and its rollback are ready. Completion requires the operator granting Full Disk Access to `SemioFleetHost.app`, a successful fresh launched probe, the reconciler reload, receipt of a new replica heartbeat and scheduler registration, then restoration of the graph service. No ticket cleanup should remove the retained daemon before the verification.

At 23:17 UTC a bounded `repo capacity run` obtained a fresh authoritative launchd result. The probe launched at 23:05 had exited 1, and its own macOS access preflight confirmed Full Disk Access was absent. The generic Python wrapper had been held in the local memory queue. A second invocation of the same single-shot probe started at 23:18 and was confirmed live under PID 47324. The apply helper now also requires launchd to report the probe stopped, so a last exit status from an earlier run cannot qualify a running probe. No service definition or publication guard was changed.

At 23:19 UTC launchd reported the fresh probe also stopped with exit 1. The reload stays gated on a successful probe. The public scheduler and local replica commands still report no verifiable readiness or replica daemon. The host capacity report showed the stale automatic install grant and two unrelated interactive grants. No build or interactive process was cancelled.

At 23:20 UTC the latest launchd probe remained terminal with exit 1. The fleet scheduler still reported readiness unverified, the receive-only guard and publication head remained intact, and the original daemon rollback artifact was present. Three consecutive goal turns reached the same macOS approval requirement. The goal is blocked on the operator enabling Full Disk Access for the signed host.

### 01:54 UTC Restarted the approval audit and cancelled the orphaned native wrapper

After the operator reactivated the goal, the fresh signed launchd probe completed with exit 1. The scheduler still reported no live readiness and the receive-only guard and publication head of 2,310 events were unchanged. The compiled native install grant was still held after over four hours, with the watchdog's last substantive progress at 22:25 UTC. The live process table confirmed the stage wrapper had been reparented to launchd after its readiness supervisor disappeared, and proved the repo-mcp:install and repo-mcp:build descendants belonged to that exact invocation. Sent SIGTERM to the wrapper process group and verified the wrapper recorded its exit and signal. The separate build-only child session also received SIGTERM and its own logs began owned-execution cancellation. The install grant was still present after the grace period. A follow-up targeted stop waited in the repo capacity gate under host memory pressure and was withdrawn before it ran. No compiler cache, source file, replica guard or unrelated interactive process was removed or changed in this step.

At 01:56 UTC the scheduler still reported readiness unverified, the receive-only guard and publication head remained intact, and the original daemon rollback file and probe plist were still present. The install grant was still held. A live launchd status query remained in the repo capacity queue because host memory pressure was raised, and was withdrawn after the verified wait. The latest completed signed-host probe remains the failed 01:48 UTC run.

At 01:57 UTC, the third resumed check still found no replica heartbeat or scheduler readiness, the head unchanged at 2,310 events, and the receive-only guard and daemon rollback present. The supervisor continued to time out starting the old service with its file-access diagnostic. The latest completed signed-host probe was still the failed run at 01:48 UTC. Host memory pressure held the latest status query in the capacity queue. It was cancelled without making changes. No macOS approval was received.

### 02:05 UTC macOS access confirmed and protected fleet recovery resumed

The fourth signed launchd access probe finished with status 0 after the operator reactivated the goal. The old native install grant is gone. A directed restart from heal-g1-m13 kept the worker receive-only, and the fresh local daemon PID 9549 is now verified. It is copying the authoritative snapshot and has started the build-agent sidecar. The scheduler has a fresh machine heartbeat and is still waiting for a readiness receipt. The outbound journal head remains 2,310 events. The signed-host service reload has been held until the in-progress snapshot catch-up reaches a stable point.

At 02:19 UTC the protected apply counter had stayed at 411,058 for over three minutes. The exact signed probe had already passed. Ran the repository service-definition reconciler, which staged both the replica and its compaction job atomically, preserved the existing fleet environment block and kept verified prior definitions. Its detached helper reported `applied` at 02:20 UTC. The live replica LaunchAgent shows it running through the signed SemioFleetHost executable. The heal-g1-m13 receive-only marker remained present and the outbound journal head stayed at 2,310 events throughout the reload. The legacy daemon reported its Git configuration unreadable during termination, while the actual local config remained present. The new signed daemon still needs to finish startup and verification.

At 02:32 UTC used the documented capacity option only for small diagnostic commands because the host queue had delayed the ordinary probe. Process observation confirmed old daemon PIDs 9549 and 74893 are gone. The current native daemon PID 73783 is a child of the signed LaunchAgent and its boot supervisor. A one-second stack sample shows its first store activity receipt blocked in an ordinary `open` under `replace_origin_file`, before it attempts the replica lock. A separate signed launchd probe for `/Volumes/semio-store/v1/origins/g1-m06/head.json` is live. macOS TCC attributed this access to the verified host and reported service-policy denial for its Full Disk Access preflight. The earlier success only establishes Documents checkout access. Asked the operator to enable the exact host’s Full Disk Access and approve any network-volume prompt. Keep the publication guard and existing store state intact.

At 02:39 UTC the mounted-store access probe was still live under PID 94523, with no exit. The signed replica LaunchAgent restarted automatically at 02:37 UTC, with the previous launchd run reporting exit 137, and remained in the boot-channel step. The same store head was readable from the operator session in 245 ms, so the NFS mount itself was reachable. Repo still had no verifiable current local replica daemon. The receive-only guard and publication head of 2,310 events were unchanged.

At 02:39:24 UTC the third consecutive check of the mounted-store access blocker still found the signed launchd probe PID 94523 running without an exit, the signed entry in its channel step, no current replica heartbeat or readiness receipt, and the fleet head unchanged at 2,310 events under the heal-g1-m13 receive-only marker. The signed configuration and rollback stay installed. The goal is blocked on the local macOS Full Disk Access grant.

### 02:43 UTC Mounted-store access verified

After the operator reactivated the goal, the exact signed store probe finished with exit 0. The signed replica restarted under daemon PID 24992 and emitted its first boot heartbeat. The receive-only guard and publication head of 2,310 events were unchanged. The detached native readiness stage still waits on capacity behind another process, so scheduler readiness has not yet been reached.

At 02:51 UTC the currently running signed daemon had reached its protected apply loop, with a live verification heartbeat and no outbound head change. The new native attempt reported a `source-transient` deferral after the 2,048 MB tooling promotion grant timed out and no available Green candidate could pass both compatibility and the machine signing requirement. The canonical read-only compatibility comparison now finds no differing contract files for the latest g1-server native Green receipt, generation `2886ec299c05587aece069420281c869e6f51d07cea4a64eca94b40064c19274`; the earlier attempt ran before protected catch-up brought those contracts together. Receipt compatibility does not grant permission to install or accept a foreign binary. The earlier 3,840 MB admission has ended, and the readiness agent's dependency stage is active and tracing JavaScript dependency preservation. The next native retry is currently scheduled for 03:09 UTC.

At 02:54 UTC the dependency stage completed with exit 0. The incoming replica version restored the exact prior topology renderer blob `45c137d2c86bc4c91313763fdc460a2b78d05c06a72eb9ebf950e1b035e237d3`, so the local two-line renderer repair is no longer in the live file. The signed replica definition itself is still installed and the running signed daemon owns the replica lock. Kept the repair script and original authenticated blobs. Wait for the protected rebaseline to finish before publishing the two-line repair against the verified current version so a later service reconciliation preserves the signed launcher.

At 03:06 UTC, the signed daemon stayed live, the second recorded dependency pass exited 0, and a later dependency key was being assessed as the checkout changed. The rebaseline remained receive-only with head 2,310. Rehashed the original daemon rollback file to the recorded `b39454b64376090b24a88978446bf9127c9fbf0cead60279c4c986d41c90d6af` and counted 1,496 local recovery entries. The prepared post-catch-up renderer command refused its write while the guard was active, as required. The native retry remained scheduled for 03:09 UTC.

### 03:28 UTC Protected catch-up verified and signed renderer repaired again

The daemon itself lifted the receive-only guard. Its journal stayed at 2,310 events through catch-up. Once a fresh attestation reported `sync=true` and both queues zero, restored the two-line signed-host integration from exact prior blob `45c137d2…` to `f828cabc…` through the guarded helper, preserving the rest of the renderer. The worker-service test passed all 35 assertions. The first 29 post-catch-up publications were puts with all 54 unique previous and current blobs independently rehashed. The read-only stale-journal audit scanned 8,253 rows and returned zero candidates and no missing objects. Its localized summary formatting still exits 1 after the valid structured result. The native retry successfully promoted live tooling, captured a consistent source snapshot and is compiling locally after refusing the server payload for the local signing requirement.

At 03:31 UTC the g1-server cursor confirmed the exact signed renderer publication had arrived. The renderer event carried its preserved old digest as the base and the restored two-line digest as its new value. The worker’s signed LaunchAgent and daemon remained running. The local native build passed source admission for all 595 units and entered Rust checking. It has not yet supplied the native readiness receipt. The lease-aware compiler-cache maintenance ran at 03:32 UTC and found no idle lanes to evict at that moment.
