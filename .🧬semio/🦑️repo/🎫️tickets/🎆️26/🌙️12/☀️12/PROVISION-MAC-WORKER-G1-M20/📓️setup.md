# Worker Setup

The existing checkout is `/Users/ueli/Documents/semio`. No clone process was found; completion has not been independently proven. The local launcher is installed but its script entry fails because `hostAvailableOrFreeBytesV1` is absent, and the checkout topology lacks a required sidecar root.

Bonjour advertises instance `g1-server (2)` with TXT origin `g1-server`, hostname `semio-g1-server.local`, and address `192.168.178.70`. NFS and cache ports are reachable. The NFS export `/Users/Shared/semio-store` is mounted read-only at `/Users/ueli/.local/share/semio/store`. A native Darwin ARM repo binary in `v1/native` matches its published SHA-256 and the server's attested code digest. It supplies repo MCP and the native replica commands.

Opened this ticket under Running Repo. The existing origins go through `g1-m19`; the proposed new origin is `g1-m20`. A read-only native `replica join --adopt --dry-run` is running to assess the existing checkout before joining. Provisioning requires administrator privileges to install the persistent mount and services.

The native dry run twice classified approximately 348,760 local paths as new, with only 124 matching, despite a current fleet snapshot containing over a million entries. It saw no fleet Git tip; the built-in work threshold is 1,000. For example, the fleet snapshot and local `README.md` have the same SHA-256, so this is not a genuinely empty fleet. The native `plan_only` opens a fresh `Replica`, whose `open` refreshes a bounded journal slice without first loading the snapshot; the real adoption also surveys an opened replica. Do not join or publish with this plan.

The native `repo cargo` path downloaded the pinned Rust dependencies and refreshed `Cargo.lock`; its test build fails in existing engine code because fields `refresh_previous` and `checkpoint_good` are missing from `Replica`. The TypeScript replica command also cannot load the current checkout because the `storeHeldFoldV1` export is missing. The native launcher CLI similarly lacks `hostAvailableOrFreeBytesV1`. More work is required to bring the checkout and adoption implementation into a testable consistent state before joining.

No administrator password has been requested yet. Computer Use refused access to Terminal; a privileged provisioning command will need to be initiated by the operator in Terminal once the adoption plan has been verified safe. The mounted store is read-only and no fleet changes were made.

## Snapshot Adoption Repair

The native adoption path now folds the fleet snapshot and subsequent journal before surveying a fresh checkout; it refuses an empty or incomplete fold and merges the fleet clock. A shared JSON regression fixture and Rust test cover a local file already present in a compacted snapshot. `shasum` independently confirmed the fixture's SHA-256. The replica engine was missing its checkpoint recovery fields; those fields are initialized from the existing checkpoint recovery result.

Verification: the replica-engine suite passed 20 tests and the store-operations suite passed four tests. The adoption regression cannot yet compile: the unrelated `semio-framework-value-retirement` crate has two incompatible trait definitions (`chain_work_ceiling` and `admit`). The updated native command has not been built or run against the fleet. Do not join until the regression passes and a new adoption dry run is reviewed.

A second adoption regression checks that an empty store is refused rather than publishing an entire checkout. Both new adoption tests remain unexecuted until the retirement crate compiles. The ticket stays open and no adoption or privileged service installation has been attempted.

## Build Progress

The group server's current bootstrap inventory names SHA-256 `cdb7456cece8cb0dfb39d5e0dcfe0843297481b97dbc50b7e9cb3eb17e04f4b2` for `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs`. The unchanged checkout version was aligned to the verified fleet blob. The two adoption regression tests then passed. A native CLI build next found the same kind of checkout skew in the capacity queue; that unchanged file was aligned to inventory hash `b57870cb41711022e042cbd423a6fb8254c2308b6d20ef6a77aa5db1aa807bff`. The subsequent native CLI build is running and waiting for the repository's memory admission gate. No fleet writes or privileged service installation have occurred.

The full native build found another stale, unchanged file: `🎫️gate/🚪️selection/notice.rs`. Its checkout hash was `65b1d341a8558a14dadcc7d67c1d0030c7b13d484c8a5d27f812d3f584c8b16e`; the verified fleet inventory version is `5a3eef4b8b7e5bbb5fe890aa44402d198707fa502b2546561d774099d100b353` and supplies the missing function. The build governor then held a compiler growth request behind the build's own smaller grant. Explicit full reservations were repeatedly queued despite the capacity status reporting room, and the published binary refused the documented `SEMIO_HOST_CAPACITY=off` override for Cargo. No governor bypass or fleet join was performed. The corrected full binary remains unbuilt; the two focused adoption tests passed before this full build attempt.

## Live Dry Run

The corrected planner was exercised against the read-only fleet store through the native join-verbs test harness. It found 346,355 identical paths, 548,111 to materialize, 2,528 stale, 5 new, 2 edits and 3 conflicts; the fleet and local Git tips matched. This passes the planner's stop thresholds. A second run collects every conflict and edit before a join; one conflict is this ticket's adoption fix and must be preserved through adoption.

The detailed second live plan passed: 346,355 identical, 548,193 to materialize, 2,528 stale, 5 new, 2 edits, and 3 conflicts. The conflicts are `Cargo.lock`, the adoption command, and the replica engine. The fleet adoption command adds a reported-marker check, which was incorporated into the local fix. The only other edit besides the ticket's Cargo manifest was `cargo.cmd`: it differed from the fleet only in CRLF line endings; its bytes were aligned with the verified fleet blob so they are not published as an edit. The fleet engine differs substantially from the local checkout and must not be overwritten blindly; the local engine repair is retained in the adoption conflict backup and must be reconciled with the fleet version before publication.

## Native Command and Mount Preparation

A complete prototype native `repo` was built through `repo cargo` with the normal memory governor and a 3,584 MB up-front reservation. Cargo reported a successful build, though its optional offline compilation-graph observation lacked `accesskit`. The executable at `.cache/b/r/m/u/l/pde7be/debug/build/semio-framework-repo-cli/0a88da8bbd2a4222/out/repo` had SHA-256 `134c3d687e836aa79158d6e39a685d32c1cc4c7f59a9fab1860f2e7b79d43d6a` and completed the real CLI adoption dry run with 346,359 identical paths, 548,314 to materialize, 3 conflicts and 6 new or edited paths. A disposable-store adoption-apply regression passed.

The local topology configuration was aligned to the verified fleet version `9b77ab65a8e337d84590976e88af719b5467e552b541dcd43fc9120693f3fad9`; topology validation then passed. A second user-owned NFS mount at `/Users/ueli/.local/share/semio/store-write` is read-write, but no fleet files were written. The canonical store mount at `/Volumes/semio-store` still needs its root-owned parent directory prepared and the persistent mount service installed. The operator was asked to create the mount point in Terminal; joining has not started.

Additional clean checkout files were aligned with fleet versions to make the native build consistent: capacity status `80429d1c983b54ed3564d05f554ab7a00ceb8d2870718df3fc44b19f6f1f6bc3`, host profile `206efd468a2e36dbdaec6b06156c6bb1646152962d2720cd4dc845a032f0bc06`, and Cargo hooks `63d6bcf1ffeed0e8be924142b5115163bb6217ee2fd9d1fe0aef0c41616e4514`.

## Service Plan

The validated macOS topology renders the persistent mount as `/Library/LaunchDaemons/tech.semio.fleet.store-mount.plist`, the replica as `~/Library/LaunchAgents/tech.semio.fleet.replica.plist`, and daily compaction as `~/Library/LaunchAgents/tech.semio.fleet.compact.plist`. It specifies NFSv3 at `/Volumes/semio-store`, with the group server's exported path and cache endpoint. Neither the canonical mount directory nor these services currently exists on this machine. The user-owned read-write mount proves a local mount is possible; it is not the canonical persistent mount.

A reviewable root step is prepared in `📜️mount.sh`: it verifies the generated topology plist, refuses to replace a different existing daemon or launcher, creates the canonical mount point, links the standard launcher, loads the mount daemon and checks the mount. `bash -n` and `plutil -lint` passed, and an unprivileged invocation correctly refused. The operator was asked to run it with sudo instead of the earlier mkdir-only request. The script has not been run as root, and installing the user replica and compact agents still follows adoption.

## User Service Preparation

The user-level boot entry was installed using the repository entry installer. The checkout initially held boot version 12, whereas the fleet inventory held version 25; the unchanged checkout entry was aligned to the verified fleet blob `7dd2687a557ebc484963d1cd596960395afc3a4de643b258730a2b3ea08cb5ad`, installed, and verified (`ok: true`). The standard replica and compact LaunchAgent definitions were rendered and passed `plutil -lint`; they are staged in `🗑️generated`, not loaded, because the machine is not joined. The root mount service is still awaiting the operator's Terminal authentication.

The corrected prototype command's native self-check passed. The server-published native daemon independently passed its self-check with the server-attested source digest `bea252ed7e7ef327e08ab6e9bd80fa0e5b07380f3e75e74c03c12056d59b9848` and was staged through `stage-native` in the version-25 boot entry (binary SHA-256 `882bce17ff9ab624144397d45a4937cb930135c2efeaee86f5eae2a8408d700b`). No daemon or LaunchAgent has been started. The corrected prototype remains the command for adoption; the attested fleet binary is staged for daemon operation after joining.

`📜️activate.sh` now stages the post-adoption user-agent installation: it checks the exact worker identity and canonical mount first, refuses to replace different service definitions, and loads the repository-generated replica and compact agents as the user. Syntax validation passed and its pre-join guard refused as expected. It has not installed or started either agent.

The canonical mount directory and root mount daemon are still absent, `sudo -n` is unavailable, and no operator-run installer process was observed. A read-only tool verification request remained queued at the capacity gate despite available room and was cancelled; it is not evidence that tools are ready. The prepared root installer is the next required step before canonical adoption and service activation.

## Canonical Mount Verified

The operator installed the mount daemon. `/Volumes/semio-store` is mounted from the expected server, the system LaunchDaemon is registered, and `/usr/local/bin/repo` points at the standard launcher. The worker identity is not yet present and `g1-m20` is still unused.

Before starting adoption, inspection of `🧲️adopt/🪜️steps/🦀️.rs` found unconditional calls to `git write-tree` against the real repository index and conditional `git read-tree` / `git update-index` calls if the fleet tip changes. These mutate repository data and conflict with the explicit workspace prohibition on repository-modifying git commands. The tool also preserves conflicts aside and applies more than half a million missing paths, so the join was not started until a non-mutating stage path can be verified. The observed local and fleet commits matched in the prior dry run, but that cannot guarantee the tip remains unchanged during a long join.

The operator installed the canonical mount. On recheck the store is writable, the system mount daemon is registered, `g1-m20` is unused, the corrected adoption binary has its expected SHA-256, and the staged fleet daemon gate and user-agent plists verify. An explicit exception was requested for the repo-managed `git write-tree` and possible `read-tree` / `update-index` commands because the workspace instructions prohibit Git commands that modify the repository. No adoption has started while that decision is pending.

## Worker Toolchain and Preserved Build Cache

The worker setup provisioned the pinned Bun, Node, Rust, Go, Python, uv, micromamba, .NET, CMake, Ninja, wasm-opt and Tectonic toolchains before native dependency setup rejected the older directory-backed Rust build cache at `.cache/b/r`. No process was using that cache. Its entire 3.3 GiB was preserved by moving it to `~/.local/share/semio/preserved-build-caches/g1-m20-pre-image-20261212`; the corrected adoption executable was first copied into the ticket's generated directory and verified against SHA-256 `134c3d687e836aa79158d6e39a685d32c1cc4c7f59a9fab1860f2e7b79d43d6a`. No cache contents were deleted. A subsequent setup attempt stopped on a source descriptor consistency check; a fresh retry is in progress.

The TypeScript host sampler and cache reservation files were aligned only after their local versions were confirmed unchanged and their fleet inventory blobs were verified, respectively `479f3715c9d6a7cf5f78a20cfd0a837088bbeca3f2a302ea34a6011fe8588078` and `93b6c873d09f18528983cc34ea7a09dda18878326315c070b36b5389af7ba5e8`.

The subsequent setup retry reached dependency ready verification after reading over 11,300 native artifact inputs, then refused with `Exact staged input directory anchor changed` (reference `cb5c056c`). It reported six retained generations and no completed binding changes. The refusal checks the identity of staged directories during immutable-input verification; it was not bypassed and the retained generations were not removed. Worker-wide tool setup has therefore not passed. The separate explicit adoption Git exception remains pending; no join or user replica agents have been started.

## Refreshed Fleet Survey

A new read-only native adoption survey completed after the objective was reiterated. It reports 345,968 identical paths, 554,188 missing locally, four conflicts and eight new or edited local paths, with equal Git tips `31ba7e906843`. The conflicts now also include the boot entry, illustrating that the fleet continues to change. In particular, the local adoption Cargo manifest would be published as an edit while the corresponding local adoption command would be set aside as a conflict; publishing that partial repair is not safe without reconciling it against the current fleet. The survey is evidence at its observation time, not a guarantee against later concurrent fleet edits. The adoption implementation publishes targets using its surveyed state, so the no-overwrite requirement needs protection against intervening changes as well as a safe treatment of the local repair. No join or fleet write was performed.

## Concurrent Publication Check

Rechecked the current machine and store: the canonical NFS mount remains present, no machine identity is installed and the `g1-m20` origin does not exist. The engine's lineage admission rejects a known old content hash but admits a new divergent put whose base is not the current head; it is not an atomic compare-and-swap on the surveyed fleet version. `publish_paths` mints and appends local events based on the replica's in-memory known entry. Thus merely refreshing the survey or checking immediately before publication cannot prove that a concurrent fleet edit will not be overwritten. Protecting this invariant requires a protocol change shared by writers or an adoption approach that does not publish pre-existing local changes while bootstrapping. The latter must still preserve and reconcile every local change, including the incomplete repair, and prevent it from being picked up by the normal daemon before reconciliation. No such mechanism has been validated.

## Targeted Tool Setup

Targeted `repo tools setup toolchains wasm-pack` succeeded: wasm-pack 0.15.0, wasm-bindgen 0.2.129 and the pinned Rust WebAssembly targets passed the installer checks. `repo tools setup toolchains` subsequently exited successfully and prepared Trunk 0.21.14 and the other native tools; it specifically deferred Chromium until Playwright dependencies are installed and reported that compiler helpers would be built on first compile. `repo tools setup bazel` passed its Bazel 8.4.2 Darwin ARM64 readiness build and fixed module catalog check. `repo tools setup nx` failed during source bundling because of a duplicate `alone` key and a missing `OFFLOAD_REASONS_V1` export; no worker join was attempted. The ordinary non-adoption join was inspected and writes machine identity before checking the existing checkout for differences, so invoking it directly would not be a safe substitute for adoption.

## Nx Readiness and Full Setup Retry

Aligned two files that were clean relative to the local Git index to verified bootstrap inventory blobs after checking both source and destination SHA-256: remote offload policy `af459c5626ad3bc3918d1c9a7c24c9db8c86e7d304eaf21d01f69a00955f64aa` and remote cache client counters `df9dc66b1d53b933877c8c2b654c7e319e11733c228128c35a3f87a51b908b34`. The prior local hashes were `1115ae53029aa5ef4ebcefa1a597de6cd34d8a8285cb115c725e590be4aaf471` and `cfb55bafce7148a0f03276c8af28157a77b7163c0ccdc7c2cc16e0b3fd5e6ab1` respectively. The targeted `repo tools setup nx` then passed and identified local Nx 23.2.0. A new `repo tools setup all worker` retry completed input staging and advanced through workspace dependency edges but again refused `Exact staged input directory anchor changed` (reference `cb5c056c`), with no completed bindings changed. Full worker-wide tool setup and Chromium remain unverified. No fleet identity was registered and no adoption was run.

## Dependency Generation Anchor Investigation

The launcher had been running an older sealed source snapshot, so a temporary path-only refusal diagnostic was promoted through the normal local `SEMIO_REPO_SEAL=promote` operation. The subsequent full setup run identified the failing anchor as `j/11878fba840685f39ddb`, immediately after `dependencies:ready-write` and `dependencies:ready-verify`. Its generation root was observed as mode `0500`. The ready writer `writeJavascriptDependencyReadyDescriptorV1` calls `sealJavascriptDependencyGenerationV1`, which removes write bits from that root; the staged-input anchor includes the full mode alongside device and inode. This is a plausible deterministic conflict between the ready seal and the earlier anchor, but the diagnostic did not record the pre-seal mode or original and current identities, so it is not yet a complete proof. No integrity check was weakened. The diagnostic was removed, its original source SHA-256 `087681836e6a907d6a638b294330a5b4c1771ba11a4cce8d64b865ab3e223f81` was verified, and normal source was re-promoted. The four retained generations reported by the failed run were left intact.

## Sealed Root Verification Change

A focused Mac test using the real dependency seal confirmed that it keeps a directory's device and inode but removes write bits from its mode. A bounded anchor predicate now accepts the same identity or the exact removal of all write bits on a staged root; it still rejects changed device/inode, added write bits, altered non-root modes and other mode changes. The language-neutral `🔣️anchor-cases.json` fixture is checked both by `📜️anchor-test.ts` and by `📜️anchor-oracle.py` using Python's `stat` constants; all eight cases pass. `📜️seal-anchor-test.ts` also passed against the actual seal. The updated source was promoted locally and `repo tools setup all worker` is running under process 30886 (session 81102; output in `🗑️generated/anchor-fix-run.log`). It wrote three ready receipts and proceeded past the previous immediate anchor refusal, but it has not reached binding publication or full readiness and has spent over 35 minutes repeating retained-input and provider checks. The change remains local and must be reconciled with current fleet code before publication. No worker identity or fleet events have been created.

## Shared Git Stage Restriction

Further inspection found that the normal replica daemon's shared-stage implementation also invokes `git update-index` against the real index when it applies fleet stage updates (`🌿️git/📮️stage/🦀️.rs`). This is not confined to the initial adoption. The supplied workspace instructions prohibit repository-modifying Git commands, so an explicit exception was requested for both adoption and the ongoing repo-managed service. Permission would resolve that instruction conflict but would not itself establish safety against concurrent fleet edits. The worker setup process from the preceding section is still running in session 81102; as of this check it had written three ready receipts and had not published dependency bindings.

At the next check, session 81102 and its Bun worker remained live after more than 40 minutes, repeatedly reading staged inputs and replaying provider checks; it still showed three ready writes and zero binding publications. This is a verified active process, not proof of completed dependency setup. The explicit Git-operation permission request covers the ongoing daemon as well as adoption and remains unanswered.

At approximately 45 minutes a one-second process sample of the live Bun worker showed its main thread spending the sampled time in filesystem `lstat` calls; subsequent checks at about 50 minutes still showed active CPU, three ready writes and no `dependencies:publish-binding` events. The process remains running rather than having reached a terminal result; it was not restarted or interrupted. This is evidence of expensive repeated filesystem verification, not proof of an infinite loop.

At approximately 54 minutes, the still-live setup log contained 198 observed restarts each of provider enumeration and provider replay, and the funded-ownership frontier counter exceeded 44 million. Three ready writes and zero binding-publication events remained recorded. These counts locate the repeated verification work but do not by themselves establish whether it will terminate. The original process remains active and was not restarted.

## Correction: Local Dependency Binding Progress

The earlier notes saying that no binding publication had occurred were based on the wrong event name. The active installer reports `dependencies:sync-bindings`, not `dependencies:publish-binding`. Its log now reports `220/327:canonical:0:changed:220`: 220 local dependency bindings have been changed by the preservation-aware setup, and more remain. This is meaningful progress; the process is still running and full setup is not yet verified. These are local dependency bindings, not registration of the fleet worker.

The active setup advanced to `dependencies:sync-bindings:327/327:canonical:0:changed:327` and then continued through ownership, source-alias, retained-data and current-binding verification. Session 81102 is still running; completion and full worker readiness remain unproven.

The full setup remains live after updating all bindings. It has continued post-binding verification and has processed at least seven distinct retained-generation postorder checks. No terminal success has been reported, and no fleet join has been attempted.

Session 81102 remains live after more than two and a half hours and has reached an eighth distinct retained-generation postorder check. No terminal setup result has been reported.

Session 81102 is still live and has reached a tenth distinct retained-generation postorder check. No terminal setup result has been reported.

## Worker Tool Setup Completed

The existing `repo tools setup all worker --language=en` process completed with exit code 0 after dependency bindings, retained-generation verification, browser installation and build-tool checks. It reported local Nx 23.2.0 and completed its `repo` stage. This proves that command completed successfully with the local sealed-root change, but does not prove fleet membership; the `g1-m20` identity and replica service still need safe adoption and activation. The local source repair and all other local edits must be reconciled with current fleet changes before publication.

A subsequent independent `repo tools verify --language=en` passed and reported all 22 pinned tools matching, including Chromium 1248 and Bazel 8.4.2. The first verification invocation exited 75 because the sealed launcher had captured TypeScript before dependency installation; it withdrew that stale snapshot as designed. The next invocation automatically promoted current source and passed.

## Post-Setup Adoption Survey

A fresh read-only CLI survey after tool setup found 345,835 identical paths, 559,113 missing locally, 3,045 stale, seven conflicts and 13 new or edited local paths. Git tips remained equal at `31ba7e906843`. The conflicts now include the native storage publication file containing the sealed-root fix, the adoption command, the engine, boot entry, Cargo lock, capacity queue and cache reservation. The independently added anchor helper would be published while its calling file is retained as a conflict; similarly, the local adoption Cargo manifest would be published while its command implementation is retained as a conflict. These partial publications must be prevented and the work reconciled against the then-current fleet state before starting the service. The survey is read-only and no worker identity was created.

## Reconciliation and Updated Worker Boot

The group server's `bfef7fb7bb2710cb` bootstrap inventory named the current snapshot adoption command blob `8e36bf85ac6e8918105da8484292052e34400d45289eee7c29d0897308584a33`; a read-only diff shows the local adoption command consists of that snapshot version plus the snapshot-fold repair and tests. The native storage publication file was rebuilt locally from the verified fleet snapshot blob `fe7de66af0c517ad41f160b8ada69e841b0e33ad9b67f2a6fa6623675f3ee092` with the tested root-seal anchor change applied, preserving the fleet's newer host-capacity change; resulting SHA-256 is `a81fd3bcf9644ba714a39538f6888d51a80c1268871b761b3eb399d2be4a2a01`. The anchor fixture passed again. This snapshot may be older than subsequent fleet events and is not authorization to overwrite live work.

The local capacity queue and boot entry, which still matched the exact previously fetched fleet hashes and carried no independent local edits, were advanced to verified inventory hashes `5f0f4e62d7c851755278b7cf78ebe40dce1aa203ee69ca813f8f889ec6bf9d06` and `87de8d3e212689050dac8d9a0870cfa449a850fc3949fe6b791ddcabd6221aef`. The updated boot version 34 passed its self-test; its companion scripts matched the same inventory, and `install` and `verify` succeeded. The server-published native binary for Darwin ARM64 had SHA-256 `c4892cd63ae91d52d20e65a0f3c395cf65b42b242e40ec3087c82cd1ba4149ce`, matching its server manifest; the standard `stage-native` self-check accepted it with source digest `6e9e92c2c6d99b928af4ba2921f166d414b24025aac25ccd951b3c828ce4a6a9`. The local gate reports `ok: true`. No replica LaunchAgent is loaded and no machine identity is present.

A read-only adoption survey using the newly staged server native binary `c4892cd63ae91d52…` still reported only 124 matching paths, 348,770 new paths and no fleet Git tip; it is affected by the same incomplete-snapshot planning defect as the prior server binary. It must not be used to adopt this checkout. The locally repaired prototype remains the only tested planner for this checkout, and its conflicting implementation and manifest changes still require coordinated reconciliation before any live adoption.

## Lockfile Reconciliation

The verified group-server bootstrap lock blob `b4d7b5b128fecccb1d68a4e3ec2e7b4251455fe581e2919ab8e450ff33c2c459` contained fleet package entries absent from the older local lock. A read-only diff showed exactly one local added line, the `semio-framework-replica-operations` dependency of `semio-framework-replica-join-verbs`; all other differences were fleet-only entries. The local lock was rebuilt from the verified fleet bytes plus that one dependency, after verifying the prior local hash `ced1dad3dcc0063d3a6ffa65eb08b80427979e04d6c3667421c93a9b125ad530` and rereading before writing. Python's standard TOML parser verified the resulting document and dependency; its SHA-256 is `8f610583b2ea72bb131c7f5644da313f709df4a915705c40f08ce73942f515d7`. This reconciles against the sampled bootstrap, not against events that may have arrived later. The fleet store was not modified.

The `bfef7fb7bb2710cb` bootstrap inventory does not list the local replica engine's `⚙️engine/🦀️.rs`, although it does list other files below that engine directory; the independently folded adoption survey still classified the engine as a conflict. Bootstrap inventory alone is therefore insufficient to select an engine replacement. The local engine was left intact; resolving it requires the current folded manifest and any later concurrent events, not a guessed snapshot or a blind copy.

## Folded Conflict Reconciliation

The preserved compiled Rust survey test was run read-only against the canonical mounted store and passed, returning exact fleet hashes for each conflict (the former user-owned read-only mount is no longer mounted). At that observation it found 345,832 identical, 560,589 missing locally, 3,048 stale, seven conflicts and 13 new or edited paths; Git tips were equal. The current folded engine hash was `366f5dacb57873c8bd3ecdc39d2e95be81e79ddacebda1fa1fce234d93a397ab`. The prior local engine diff against its checkout base consisted only of this ticket's two checkpoint fields and their initialization; the verified fleet engine contains equivalent fields and initialization, along with newer fleet work. After exact hash checks and rereading, the local engine was aligned to that fleet blob. The previously fetched local queue, reservation and boot entry carried no other local edits and were likewise aligned to folded fleet hashes `1dda0fde3eb1ea2e9d9a58f7f40c46ee0ee83be21ce47c806ac73fc402935ec3`, `b4670411523168fe4b65b4d6fe9455ab46f25ea4eb61071af689ca7266d77caa` and `27ef3cc10065b7d530203d7d60e0fb8981e7ac22869b28ebf3d911ff6869bbcf` respectively. These are point-in-time observations; other workers may advance them again.

The boot entry in the server's pinned sealed source matched the folded boot hash and its companion script hashes. Boot version 36 passed its self-test, was installed and verified; the replica agent remains unloaded. The folded fleet Cargo lock was `d1078ac8dddf61708a5d22f0e3da2b7740f3aa1b7f95ff24d5646b01a4dd69f4`. The only local added lock line remained the adoption repair's `semio-framework-replica-operations` dependency. The lock was rebuilt from the verified folded bytes with that one line, parsed with Python TOML and now hashes to `37986a021d728e2c02f48c671b67cd84eb98536c22ac14488d60177f726a0150`. No fleet write, adoption or service activation occurred.

## Reconciled Test Attempt and Lockfile Restoration

To run the adoption regression against the aligned fleet engine, the capacity-wrapped Cargo test exposed additional locally stale cache budget files. The clean budget module, elastic module, policy and schema were aligned only to hash-verified files in the server-pinned code seal; their respective fleet SHA-256 values are `917aade4d67e921285351f506230aa32232499ff411d6237b80ba2b3c41e9c91`, `768a39130ebe126891bab60a65cab67e5bc238bae06d4fc48ead0d49ff774d1a`, `6b092ff74469a0c8ec9f0016bd06411571fbb562321e78a3ed4531b7b0000962`, and `d1f464d21c6d114262be44c933297874b19669c8281640b4b7d2615a531c2177`. The local implementation seal was promoted before retrying. The proper native `repo cargo --store=shared --configuration=prototype -- test --locked ...` invocation nevertheless refreshed `Cargo.lock` before passing `--locked` to Cargo, then failed in the capacity hook with `tempfail tag` and did not run tests. That refresh reverted the local lock to its earlier exact SHA-256 `ced1dad3dcc0063d3a6ffa65eb08b80427979e04d6c3667421c93a9b125ad530`, dropping entries present in the sampled fleet lock. The verified folded fleet lock plus the one local dependency was immediately reconstructed, TOML-parsed, and restored to its exact prior SHA-256 `37986a021d728e2c02f48c671b67cd84eb98536c22ac14488d60177f726a0150`. The canonical fleet store was not modified. Do not retry native `repo cargo` in this mixed checkout without preventing its pre-Cargo lock refresh; `--locked` alone does not prevent it. The prior focused tests passed on the earlier engine, but the reconciled engine has not yet been compiled or tested locally.

## Resumed Adoption Safety Check

The user explicitly authorized Git commands provided they do not cause other fleet work to be lost. The canonical store remains mounted, the machine identity and replica agent remain absent, and the local Cargo.lock changed after the earlier restoration; its current SHA-256 is ffc3077c25266f09d17eeab80f3040d722749e94c4675e77a51cbf5844c85abc and it was left as found. A newer fleet-published Darwin ARM64 native binary, generation 001797132975734-2b784729e9d6dd7e, was tested only with a read-only adoption dry run. It still read only 338 journal events, identified 124 identical files, and incorrectly proposed publishing 348,770 paths as new, with no fleet Git tip; it is unsafe for this adoption. A separate complete-history survey remains in progress. Permission to perform Git operations does not resolve partial publication or concurrent fleet edits.

The full-history read-only survey completed: 345,737 identical paths, 565,727 missing locally, 3,136 stale paths, 12 conflicts, 3 edited paths and 12 new paths, with equal Git tips. New local Cargo manifests and lockfiles appeared since the earlier survey and were left unchanged. This is a point-in-time observation of an active fleet. The source engine also advanced remotely from 366f5dac to b08ed15a; no local replacement was attempted. A registered Cargo metadata attempt using --locked and --offline under a 1536 MB capacity grant failed before resolution because the compiler ingress requires the enforcing repo cargo session; it did not test the repaired adoption and did not refresh the lockfile. The repo cargo session previously refreshed the real lock before invoking Cargo even with --locked, so it remains unsafe in this mixed checkout.

## Snapshot Test Route

The local test-file policy was clean against the local Git index but missing a field required by the current schema. A group-server bootstrap inventory named the newer policy blob bcd961ecd58f27286adfce89abb7f7827cd6ff6aec760aab2edb43e14702c2fb; after checking both source and destination hashes and rereading, the local unmodified policy was aligned to those verified bytes. The local implementation seal was promoted. The test-file dry run then correctly routed the adoption regression file to the semio-framework-replica-join-verbs native Cargo library tests. An actual test-file run with SEMIO_SOURCE_SNAPSHOT_MODE=on and remote offload disabled captured source snapshot sha256:73aefbb06cf7, reported that it reads only the snapshot, and is checking the Rust toolchain. Its terminal result is not yet known. This is a build snapshot, not a second Git worktree. No worker identity or fleet write was made.

The snapshot test ran through tool verification and scheduler admission but failed before compilation: the fallback launcher answered `Cargo runs only through the native repo binary`. The runner reported 0 passed and 1 failed. The live Cargo.lock remained ffc3077c25266f09d17eeab80f3040d722749e94c4675e77a51cbf5844c85abc at the subsequent check. The snapshot test did not verify the adoption repair. Its held snapshot was released on exit, so it must not be modified or treated as a protected source for a new build. A separate local repo-mcp installation is active; it was not started or interrupted by this ticket.

A second test selected the group-server native repo through the registered SEMIO_TOOL_REPO and SEMIO_TEST_FILE_CARGO_EXECUTOR settings. It captured snapshot sha256:39b7bc505b68, reached the native Cargo owner, and failed before compiling because `rustc -vV` could not execute: the compiler was not found in the child environment. The registered rustc probe itself passed with nightly 1.99.0. The fallback route defect is therefore bypassed for this process, but the test still has not passed and no fleet operation was attempted.

The snapshot retry with the registered native executable and explicit registered rustc reached actual compilation. It failed because the previously reconciled engine still named an `objectsum` module that this checkout no longer contains. The current local engine manifest already names the refactored apply and packgate crates. The folded fleet survey had identified engine blob b08ed15ade458ee86043659de6262229c3cf3d90ab358b5574b8254593ae8fc2, whose diff replaces the missing module declarations with those crate exports and adds the fleet proof/incoming changes. After verifying the old local engine hash 366f5dacb57873c8bd3ecdc39d2e95be81e79ddacebda1fa1fce234d93a397ab, the fleet blob hash, and rereading before writing, the local engine was aligned to the surveyed fleet version. The prior local version was itself a verified unmodified fleet blob; no independent local engine edits were removed. The test did not pass and needs another snapshot run; no adoption or fleet write was made.

## Replica Source Reconciliation

Compilation after aligning the engine reached missing proof and then 24 errors caused by stale companion modules. The absent proof module was restored from the group-server bootstrap blob 041a38e47ad121de28959d526ef9036bb11fb33b3d254b7f835b54f5c1d78ae7 using exclusive creation. The bootstrap inventory contained 107 matching, 66 differing and three missing Rust or Cargo files under shared-worktree; the other differences were not blindly applied. Fourteen related, Git-clean production files were individually checked against their observed local hashes and verified fleet blobs, reread and checked for local modifications immediately before replacement. The list below records each path and sampled fleet SHA-256. Two absent companion files were exclusively created from blobs fea68bd6bf7e9340d077ef1cda3c5fd6ae5806cb281ed5d0feb3694f26c3c76f and 96dfefdf95f2473aea098101be117c6f53027c04f00fa31e5ca2ade8b31e5c3d. These are point-in-time bootstrap versions and must not be blindly published over later fleet changes.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🦀️.rs 3218cdc9ce476c58ec97358729fbda44446e7b4b41be20ee43237534ff872cff`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/📖️read/🦀️.rs 2f595b663b5d408d50b6aa59cd69193a55925be75857ac06544536df69598297`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧾️event/🦀️.rs 114858a66eefe5f3faba223c31c51364bc9261aa33d3e1c8dc6fe93a094b05d5`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🌿️stage/🦀️.rs 9bf723e6eebf743a67bfed14ae125f0b61196fcd30adf3ba098eb6164d07dab7`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/💽️persist/🦀️.rs 168447f0277d956a637f8dd8807eb7daa4c55df1de6fdb4227f7ff4973a70806`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/📦️packages/🦀️rust/Cargo.toml 45871c31588a1164d5adf19c167fca4032887c77dd9c6e8333ed4021b8fe4ae4`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🔏️rules/🦀️.rs 153e9083d9e081984f9e27950f917d3007604cf15a22c251f22bb1067feb2f8f`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🚧️faults/🦀️.rs 65b1cd0c82b68c6a67e51d93427913f166cfdf7293f95abf52562233244b0df8`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🛬️follow/🦀️.rs 5f66ab26e640b8f0da25035da9496c558bf9378c00bdb2f34cf8fb5846c1b61d`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧯️gate/🦀️.rs f493a70fb1cac5791939e0d0e11d6e1702e6eaf0b22516c759b0ae30148eb986`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/📦️packages/🦀️rust/Cargo.toml 48a6c3e4028ce81049b3cb59ef38354165097d94b11f97ad15c85b4d2e43d1a0`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🦀️.rs 865b6879e34e4c45666adfb19b5a1ecd171b37ef8175c8c8ab660e7a28a3e1cd`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🦀️.rs 9491a6ab388264dd2d02c014533b70319b66ef6fe11c5ff0cc92ffc199ca7d5e`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🪨️loose/🦀️.rs e81ff3205032419bc5bf6d3efb40f014ef77771f3ab273b4e63cdc4593184d03`

The next snapshot build got past the 24 earlier engine errors but found 10 errors in the delete-protection dependency. The two Git-clean production files were aligned after verifying their old and bootstrap blob hashes and rereading immediately before replacement: `🧯️delete-breaker/🦀️.rs` to 135b942ef5b890e50e991dff65ef0d232b4a0277244645dde4c60a037d2a2d72 and `🧯️delete-breaker/🗑️ledger/🦀️.rs` to da91e04cd88d945261b2b1d29b8e7c6daaf6f6858d87ec797d506ac0154c3da5. Snapshot sha256:6e9ad4c7513a is running the next adoption regression; no result has been reported yet. No adoption or fleet write was performed.

The next snapshot build compiled the replica engine and stopped on one older replica CLI intent initializer missing the fleet `revert` field. The local intent file was Git-clean and was checked again immediately before replacement; its old SHA-256 was 0ca59f30d04fbfbc850b3dc4a8e1de63ac783eb0309a29cbbcb4d8ed1739a7f5, and the hash-verified bootstrap version is 557af58270ac8a8253457898292e806ac91ef7e4c22192cc0bbb61599958564f. The subsequent snapshot sha256:74fb36570855 is running the adoption tests; no result is known yet.

The snapshot test compiled the repaired code and ran three tests; all failed with a panic because the old engine schema lacked `mergeBytes`. Inspection of production Rust `include_str!` references found six stale runtime schemas or texts in the reconciled module set. Each local file was Git-clean and matched its observed hash, each sampled bootstrap blob matched its SHA-256 and parsed as JSON, and each file was reread and checked immediately before replacement. The aligned paths and bootstrap hashes are:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json ba323fdbd4cd7004f634b398f49fffe585fe7d2995411777d03042a739e4248d`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json acd7fbffbd22bcb28ba2ebedfe4578a055272c792ffeac8bbce21db9dbd93a25`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🚧️faults/📖️texts/🔣️.json 14dbb8049d071d9913615493dbb5c58439a3abd49ad0b42f3f513a1ec2e8744d`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧬️schema/🔣️.json 85ba74f6bcc35f4fe0ffb2c70376f104b6924e73b879ae0634f3b0a56e83332c`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/📖️texts/🔣️.json 0ee4aa31117191460b1714436997bbc0c0c9a0553fed4819bd27b2124ac79781`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🧬️schema/🔣️.json 8f3dff531c494a30a3dfd73aa62b850cc945ea7be3cb04da59f47d43b110e36d`

Test fixtures were not changed. These local alignments are not a fleet publication and do not resolve concurrent adoption safety.

## Adoption Queue Regression

After schema reconciliation, two adoption tests passed and the compacted-snapshot apply test failed with one pending `hello.txt`, even though the survey classified it identical. A diagnostic assertion included the report. The opening replica can already have a queue entry for a path that the adoption survey proves matches the folded manifest; recording it as known did not remove the obsolete queue entry. The local adoption step now removes that path from the queue when it records the matching manifest entry. The snapshot test at sha256:f54fa8488c2c passed: three passed, zero failed, and the explicitly live-fleet survey remained ignored. This is a focused synthetic regression, not evidence that concurrent adoption or partial publication is safe. No live adoption was performed.

The matching-file regression now also asserts that adoption emits no local origin head, then appends a different, content-addressed update from the simulated fleet origin and reopens the replica. The test verifies the new fleet hash enters the manifest and the path is queued. Snapshot sha256:d31431235a2f passed: three tests passed, zero failed, with the live-fleet survey ignored. This checks a later event after adoption, not a simultaneous edit during publication. The real worker remains unjoined.

## Current Full-History Survey

The read-only full-history survey completed with 345656 same, 567896 materialise, 3179 stale, 34 conflict, 22 edit, 28 publish paths. The local and fleet Git tips were equal at `31ba7e90684320522afaee3ec225964d62e76ccf`. Other local agents have active changes, and the fleet advanced after the sampled bootstrap, including newer engine, stage, persistence, proof and packgate files and deletion of the older engine faults files. Therefore the bootstrap alignments above are local point-in-time build inputs, not versions safe to publish over the current fleet. The current Cargo.lock differs from its earlier recorded value and was left untouched. A normal adoption would separately publish some edits and new files while retaining other conflicts, and cannot be run without risking fleet or local work. No machine identity, origin or replica service was created.

## Conflict Merge Assessment

A read-only Git three-way analysis of the 34 sampled conflicts, using seekable anonymous temporary inputs and without saving or applying merged bytes, classified 14 as clean, 17 as overlapping, two as fleet deletions and one as lacking a local Git base. The files were checked against the sampled hashes before analysis; the result can become stale as the fleet or local agents edit. The first two reports used non-seekable pipes, which made their classifications invalid; both are explicitly marked invalid. The corrected report is `📓️merge-survey-3.md`. A synthetic check confirmed the corrected input method distinguishes a clean merge from an overlapping edit. A clean merge is not a guarantee against a new concurrent fleet write.

An ignored read-only Rust inventory helper was added to the existing test module to expose the folded shared-worktree manifest. Its snapshot build failed before compilation when the native Cargo wrapper panicked at `tempfail tag`; the same failure occurred with a newer group-server binary whose SHA-256 matched its manifest (931e6e9b70b24776a89ef1675dbdb649cca252f96280b5515b67851ceb5b1241). The previously passing adoption regressions remain the latest successful test evidence; the helper has not been built or run.

## Folded Replica Source Inventory

A small ticket-local read-only Rust helper was compiled through the registered Rust tool against the preserved replica libraries, avoiding the failing native Cargo wrapper. It folded the canonical store without opening the worktree and emitted 5,550 shared-worktree entries at head `1797146620894-000000-g1-server`. Eleven relevant conflict hashes or deletions independently matched the preceding survey. Within the selected engine, materialisation, packgate, journal, boundary, tiers and delete-protection source areas the sample contained 58 matching files, 14 differing Git-clean files, nine missing files, eight differing files with local modifications and four fleet-deleted files still present locally. The latest engine depends on a `manifest-proof` crate absent from this checkout; its workspace manifest and lock are independently modified by other local work. No source was changed based on this inventory. The temporary ignored inventory test was removed after the standalone helper worked, restoring the prior regression test module. The inventory is a point-in-time fold, not a concurrency lock.

## New Fleet Binary

The fleet published Darwin ARM64 binary `931e6e9b70b24776a89ef1675dbdb649cca252f96280b5515b67851ceb5b1241`, source digest `c488cef6cb010df7e629201247e55472cc526f3f572b242c3dedac0e5b8f21ac`; its bytes matched the server manifest. Its read-only adoption dry run recognized the compacted history: 345,631 matching, 567,925 missing, 3,197 stale, 38 conflicts, 26 edits and 34 new local paths, with equal Git tips. Unlike earlier published binaries, its planner no longer treats nearly the whole checkout as new. The installed boot program accepted its native self-check and staged it locally; boot verify returned `ok: true`. The replica LaunchAgent remains absent and neither machine identity nor origin exists. The dry run still proposes publishing edits and new files while conflicts exist; it does not prove concurrent adoption safe.

A generalized read-only folded-inventory helper rebuild is queued as execution session 96725 behind another live local job. Its preceding build and full shared-worktree inventory completed successfully. The queued command has not yet finished; do not restart it merely because a poll times out.

The queued 3.5 GB helper compiler request in session 96725 was deliberately cancelled after the capacity report showed it was oversized for this small helper and held behind a long-running job. The same compiler was rerun under a 1 GB repo capacity grant and completed successfully. The generalized helper is now folding the store read-only for the adoption source prefix (session 41365). No other job was interrupted.

## Correction: Published Binary Snapshot Defect

The preceding statement that the newest binary no longer treats a compacted checkout as new was too broad. Its realistic dry run happened to see a plausible full manifest, but an isolated synthetic test shows that binary 931e6e9b still fails on a valid snapshot with no journal tail. An independent store fold verified the synthetic fleet file, while the binary classified it as new and its real adoption into the synthetic store published the local file over the fleet head, without reporting a conflict. The synthetic fleet hash changed from 4c76a4d73ff5202f781aa92a1da26f49236fa8eaf5cb14acfe7917742a15ffc5 to c8197c8127ceb0605ea7d0819c2c31e4b61c595f821def0d0f27b97cad47fba9. Full evidence is in `📓️sandbox-adoption.md`. The fixture used its own repository and store entirely inside ticket-generated output; the real machine identity and fleet origin remained absent and the real replica service remained stopped. The published binary must not be used for real adoption despite its successful native self-check and plausible real dry run.

## Synthetic Publication Safety Tests

The fleet-published binary 931e6e9b was tested in a separate temporary Git repository and store entirely inside ticket-generated output. With a snapshot-only fleet file and a different local file, its plan classified both local files as new and its actual adoption changed the synthetic fleet head without reporting a conflict. The separately repaired prototype recognized that conflict and kept the synthetic fleet file, but published a new companion file while leaving the conflict aside. Evidence: `📓️sandbox-adoption.md` and `📓️sandbox-repaired.md`.

A deterministic test of the repaired prototype injected a new synthetic fleet edit immediately after the adoption planning step and before publication. The local edit then became the final folded head, replacing the concurrent synthetic fleet edit. This confirms the race in executable code rather than merely inferring it from a read of the implementation; see `📓️sandbox-race.md`. All three tests targeted only ticket-generated synthetic stores and repositories. The real machine identity and origin remain absent and the replica agent remains stopped. Neither the published binary nor the repaired prototype is safe to use for the real adoption under the no-overwrite requirement.

A newer fleet-published Darwin binary, SHA-256 `65a43db42886dda4acdf521e2725a15b8f32f5f0bf0d17988983ed6b5668f34f`, was checked against its manifest and run against the same isolated synthetic snapshot-only store. Its dry run omitted the conflict and its adoption replaced the synthetic fleet head, reproducing the earlier defect. See `📓️sandbox-latest.md`. No real fleet adoption was performed.

### Fleet coordination check

`repo claim --help` describes claims as advisory: replica writes are not blocked. `repo land --help` describes locks for staged landing operations, not a fleet-wide lock honored by all replica publishers. Neither protects adoption against an independent concurrent replica event. The isolated test of the current native binary records the resulting overwritten synthetic fleet head in `📓️sandbox-native-race.md`. A coordinated fleet-wide compare-and-publish protocol or verified quiescence of all relevant writers is required before this existing divergent checkout can be safely joined. No real identity, origin, or replica agent was created.

## Rebaseline Join (2026-12-14)

The task resumed with the coordinator's fix from ticket 26/12/13/JOIN-A-DIVERGENT-WORKER-WITHOUT-LOSING-WORK: plain `repo replica join` on a fresh divergent checkout writes `.cache/f/boot/rebaseline.json` and runs receive-only until caught up, moving older differing files to `.cache/f/lost/`. `join --adopt` is forbidden for the real join; only its dry run may be used. The ticket was still open, so no reopen was needed.

### Published binary check (01:16 CET)

The newest Darwin ARM64 generations `001797193781556-cb369d597da764c6` (SHA-256 `cb369d597da764c6e3c042367b203ab51064bce7338d5dd9c660ddb8c19dd29f`) and `001797200537416-13e83a2c036f9011` (SHA-256 `13e83a2c036f901179fb7d462233d0e2b72ffcf7aeba1a69ef8077c5cc813dc7`, published 2026-12-13 23:22) match their `native.json` manifests. In both, `strings | grep -c join.rebaseline` returns 0. They contain the marker engine (`.cache/f/boot/rebaseline.json`, `RebaselinePolicy`, the supervisor-directed `rebaseline` restart) but not the join path that writes the marker. Neither was staged. Waiting for a newer publication.

### Preconditions (01:16 CET)

`/Volumes/semio-store` is mounted over NFS from `192.168.178.70:/Users/Shared/semio-store` and is writable (probe file created and removed in `v1/tmp`). The first directory listing stalled for about two minutes and then recovered; later listings returned in under 0.1 s. `.cache/f/state.ckp`, `state.wal`, `machine.json`, `adopt.json`, `boot/rebaseline.json` and `lost/` are absent. Origins g1-m01 to g1-m19 and g1-server exist, g1-m20 does not. No semio LaunchAgent is installed or loaded.

### Stopped: no published binary with the join fix (02:12 CET)

`📜️watch-native.sh` polled `v1/native/darwin-aarch64` every minute from 01:16 to 02:12 CET. No new generation appeared. All four published generations match their manifests, and all return 0 for `join.rebaseline`:

| Generation | SHA-256 | join.rebaseline |
|---|---|---|
| 001797176948080-be25a5fc1783b151 | be25a5fc1783b1518b1e682c327c1a0d91c9046fe2583729ff2fccc0c95b47e8 | 0 |
| 001797189298972-b3f6647c14601a95 | b3f6647c14601a953502b735e2a006d1e0bb200af0de48a73a8a02572da907de | 0 |
| 001797193781556-cb369d597da764c6 | cb369d597da764c6e3c042367b203ab51064bce7338d5dd9c660ddb8c19dd29f | 0 |
| 001797200537416-13e83a2c036f9011 | 13e83a2c036f901179fb7d462233d0e2b72ffcf7aeba1a69ef8077c5cc813dc7 | 0 |

Under the task's stop rule, nothing was staged, surveyed, preserved, joined or loaded. The machine identity, origin g1-m20, the rebaseline marker and the LaunchAgents are all still absent. The local copies of the binaries were deleted. To resume, the coordinator must publish a Darwin ARM64 build of the 26/12/13/JOIN-A-DIVERGENT-WORKER-WITHOUT-LOSING-WORK change; then rerun `📜️watch-native.sh` and continue from staging.

### Staged generation 001797215463831-32bf61396c491dad (05:17 CET)

The coordinator published `v1/native/darwin-aarch64/001797215463831-32bf61396c491dad`. Its SHA-256 `32bf61396c491dad5a34fb62695ad192384151ad495bad3afdcdb662bbd26832` (71,631,360 bytes) matches `native.json`, which also gives sourceDigest `7d073714cf26af272589a9c14f8dbf4abe753c54d359abddc87d10b6d361a633`. `strings | grep -c join.rebaseline` returns 3. Results:

- `self-test` printed `boot-self-test-ok 36`.
- `stage-native --binary <store path>` printed `staged`.
- `verify` returned `{"ok":true,"problems":[]}`.
- `native/gate.json` records the same SHA-256, and `native/repo.digest` holds the sourceDigest.

### Survey and preservation (05:19 to 05:30 CET)

The staged binary no longer has `--adopt` (its join takes only group, origin, store, worktree and language). Passing the flag to it might have started a real join, so the read-only `join --adopt --dry-run` survey ran with the published, manifest-verified generation 13e83a2c instead:

| Survey result | Paths |
|---|---|
| identical | 344,440 |
| missing here | 587,962 |
| only-here (publish) | 802 |
| stale | 6 |
| conflict | 4,037 |

The survey lists at most 1,000 examples, so `📜️preserve.py` also compares against the folded fleet manifest (1,131,366 rows, head `1797222275068-000000-g1-server`). It adds every local file that is git-visible or tracked in the fleet and whose hash differs from the fleet put, is deleted in the fleet, or is unknown to the fleet. It then adds git-modified and untracked paths, `Cargo.lock` and this ticket folder.

The result went to `~/.local/share/semio/preserved-g1-m20-20261214T052945/` (575 MB): 4,914 files copied. 20 listed paths had no local file: they are fleet-only `.git/objects` examples. The SHA-256 manifest is `🔣️preserved-g1-m20-20261214T052945.sha256.tsv`. `Cargo.lock` hashes to `4a4e68ed8e563c92808d85980b9464a86cfd5a0cf2071ef340617b5ece285964`.

### Join (05:31 to 16:27 CET)

Preconditions were rechecked at 05:30:57 and all passed again: the mount is writable; `state.ckp`, `state.wal`, `machine.json` and `adopt.json` are absent; origin g1-m20 is absent; no agent is loaded. The only local agent session, "WFC plugin production readiness", paused. The staged binary ran `replica join --group g1 --origin g1-m20 --store /Volumes/semio-store --worktree /Users/ueli/Documents/semio --language en`. It exited 0 with this output:

```
The worktree holds 5394 shared files that differ from the store: the machine joins receive-only, keeps each differing file under .cache/f/lost/ before it applies the fleet's version, and publishes nothing until it caught up.
Joined: 1131366 paths, 430328 already matched, 108042 still queued.
```

The join wrote the marker `{"atMs":1797222825085,"by":"join","reason":"differing","sequence":0,"version":1}` at 05:33:45 and content comparison finished at 344,450 of 344,450 files. `.cache/f/lost/` holds 4,045 files, which include 243 shared-worktree, 224 WFC and 6 broker files. `v1/origins/g1-m20` did not exist at 05:33, 05:36, 05:48 or 16:27.

### Activation (16:28 CET)

`📜️activate.sh` installed and loaded `tech.semio.fleet.replica` and `tech.semio.fleet.compact`. The boot entry started `native/repo replica run --handover`. `📜️watch-lift.sh` polls every 30 s until the marker disappears. It raises an alarm and exits 3 if anything appears under `v1/origins/g1-m20` while the marker still exists.

### Daemon blocked on its first store write (16:28 to 16:50 CET)

Under the LaunchAgent, `native/repo replica run --handover` never gets past startup. `sample` shows the main thread blocked in `mkdir`, reached through `replica_daemon::run` → `attest::record::write_activity` → `journal::store::replace_origin_file` → `ensure_directory`. It is creating `/Volumes/semio-store/v1/origins/g1-m20` so it can write `activity.json`, the heartbeat; content events go to `segments/`. The process uses 0% CPU and the directory never appears. `replica status` keeps reporting "Daemon: not running" with 108,788 incoming paths queued.

`nfsstat -c` counts only my own probe mkdirs (1 → 2) and reports 0 retries and 0 timeouts, so the daemon's mkdir never reaches the NFS RPC layer. The same mkdir from the shell in `v1/tmp` returns at once. Restarting the agent with `launchctl kickstart -k` produced the same block within a minute (PID 29979). No other local process is blocked in a filesystem call.

The likely cause is a macOS privacy (TCC) check: a binary launched by launchd that writes to a network volume for the first time needs "Network Volumes" or "Files and Folders" consent, which the shell already has. Granting it is the user's decision, so the daemon was left waiting. The marker stays in place, nothing is published under g1-m20, and the files in `lost/` and the preserved copy are untouched. `📜️watch-lift.sh` now raises its alarm only for content (`segments/` or `head.json`), since the activity heartbeat is not a content publish.

### Daemon unblocked (17:44 CET)

After the user allowed the macOS prompt, the daemon (PID 32000) wrote `v1/origins/g1-m20/activity.json` at 17:44, along with the AppleDouble sidecar `._activity.json` that macOS adds on NFS. It then began seeding the manifest proof from the newest snapshot (`manifest_proof::seed`, `snapshot::stream_members`). The origin directory contains no `segments/` and no `head.json`, so nothing has been published. `📜️watch-lift.sh` keeps watching for the lift.

### Marker lifted (17:48 CET) and first publishes audited

The daemon caught up in about four minutes; the queue fell from 108,788 to 833 incoming. `📜️watch-lift.sh` last saw the marker at 17:47:38 and found it gone at 17:48:17. In the engine, `rebaseline_lift()` runs at the start of a publish pass, before that pass builds its events (`🔁️replica/⚙️engine/🦀️.rs`, around line 1026). So the first g1-m20 event (`1797266883907-000000-g1-m20`, 17:48:03.9) was written after the lift: nothing was published while the marker existed. `📜️audit-publishes.py` and `📜️audit-history.py` classify the 57 events in `v1/origins/g1-m20/segments/000000000000.jsonl` as of 17:51:

| Events | What | Verdict |
|---|---|---|
| 29 | New paths, all inside this ticket folder (`🗑️generated` excluded) | expected |
| 26 | `reassert: true` puts. Each is based on a g1-m14 put written between 17:40 and 17:44, and every one of those g1-m14 puts is listed in `.cache/f/held-stale.jsonl` with reason `probation`. g1-m14 is retired (`retired.json`, 17:44:30). Each reassert restores the head g1-m14 had replaced; 15 of them equal the fleet head at join time and the others equal later heads | the engine's convergence after held probation puts (`reassert_head`), not a local edit |
| 1 | `.🧬semio/…/☀️08/CLEAR-WORKFLEET-BLOCKERS/pl-touch-1796852169.txt`: a plain put of the same content (`e35cf290`) as the current g1-m13 head | no-op |
| 1 | `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🖊️dwg-format/🦀️.rs`: a plain put with no base over a delete by g1-m03 (`1797185816344-000008-g1-m03`). The content (`9f1d9fe6`, local mtime 2026-12-12 05:23, before the marker) is this machine's pre-join file | **unexpected: it brings back a file the fleet deleted** |

All 244 paths the fleet had deleted at join time (`fold-fleet-deleted` in the preserved copy) are still in the checkout. The rebaseline did not remove them, and they were not moved to `lost/`. So far only the dwg-format file has been published. `replica status` also reports peer deletes held in quarantine: 26 from g1-m13 and 1 from g1-m07, waiting for `repo replica confirm --origin=…`. These were not confirmed, because that is the user's decision.

Following the stop rule, step 8 (reconciliation) has not started. The daemon keeps running. The dwg-format resurrection was not reverted.

### Engine fix and reconciliation (18:00 to 20:20 CET)

On the user's go-ahead, the cause of the resurrection was fixed in the engine:

- the follow `remove()` keeps the stale copy under `lost/`;
- compare now includes delete heads;
- the restore runs before the lift;
- the TS twins and a shared fixture scenario were added.

Step 8 then merged the preserved copy and `lost/` into the fleet files with compare-and-swap writes: 312 written, 160 deleted, 28 conflicts resolved, and 6 stale-snapshot reverts fixed by hand. Counts, checks and open points are in `📓️merge-report.md`.
