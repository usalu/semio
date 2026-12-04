# Mac Worker Enrollment G1 M17

## Preparation

- The Apple silicon Mac mini runs macOS 27.2.1, has 16 GiB RAM, and had 159 GiB available after setup. Its canonical checkout is `~/Documents/semio`. No replica identity or service was present when work began.
- The LAN route reached the group `g1` NFS export, cache, and scheduler. The export is mounted at `/Volumes/semio-store` with the topology's macOS options. The live store had no `g1-m17` directory and listed `g1-m16` as the highest enrolled worker. The reserved `g1-m09` record contains only fleet authentication metadata, and this Mac showed no local fleet identity.
- Installed the repository launcher with pinned Go and Bun. Installed Apple Command Line Tools and verified the selected developer directory and Clang. Set the user launcher's symlink to the canonical target required by native `repo` installation.
- The standalone `repo preflight --lang=en` exited 0 and installed the pinned Rust nightly into the repository's managed tools cache. Fleet preflight still requires a joined replica.
- Read `repo://goals` through the repository MCP server and opened this ticket under AI-optimized Repo. Verified all 14 SHA-256 checksums in the fleet kit.

## Adoption Preview

The read-only adoption preview exited 0. Both Git tips were `ee3a328d0bc5`, the relation was equal, and the preview found zero conflicts and zero staged paths to replace. The provisioner will preserve the local bytes of the 3,302 stale paths in its adoption recovery area. The reported new work comprised two onboarding ticket files and a Windows launcher shim whose line endings had been expanded by checkout. Normalizing the shim returned it to the shared Git tip's SHA-256 `b3fcf89f0e61d124e00af0095ab5499848ebd641afab6f5be6a9d1792b930e1f` before enrollment.

## Local Provisioning

The background administrator process could mount NFS but macOS rejected its attempt to read the provisioning script in Documents. macOS also denied Apple events to Terminal. The local operator must run the checked wrapper in Terminal, authenticate to sudo there, and allow the repository launcher's Documents or Local Network prompts if shown.

```bash
bash "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/PROVISION-MAC-WORKER-G1-M17/provision.sh"
```

The wrapper validates the kit and derives the NFS address from the canonical mount. Provisioning exit codes 3 and 4 require checking the worker service and readiness before running setup again.

## Enrollment

- The privileged provisioner installed the canonical NFS service and both LaunchAgents. Its adoption wrote the machine identity and reported 320,469 identical paths, 384,662 paths taken from the fleet, four ticket files published, zero published edits, 3,303 stale paths preserved, and zero conflicts. The provisioner stopped before loading the agents because its remaining queue contained 80,021 entries. The adoption report listed no pending worktree paths at that point.
- Loaded the installed LaunchAgents from the login account. After macOS Documents consent, the replica began publishing attestations and drained its reported incoming queue to zero. The temporary inspection mount was unmounted.
- The scheduler registered the worker, then restarted at 03:13:03 local time. Reconnection initially returned HTTP 401. The worker registered again, and the signed scheduler status returned HTTP 200 for both worker and submit roles with `g1-m17` in the worker list.
- The automatic native stage initially failed in Rustup's download rename. Its next attempt completed Rust and proceeded through native setup. The compiler is visible to the scheduler.

## Verification

- Fleet preflight reported 23 checks and zero failures. It warned that clock synchronisation could not be inspected without root, native readiness was pending, and event visibility measured 62,097 ms at the 95th percentile during catch-up. The canonical mount, write probe, cache endpoint, clock skew, Documents access, daemon, watcher and scheduled compaction passed.
- A live replica attestation reported `sync: true`, zero incoming entries and Git revision `ee3a328d0bc5560752ef483d92e678b37c1338c7`. The fleet comparison still showed the worker's replica code and tracked path refusals differing from its peers. Full verification exited 1 with 364,036 drift entries out of 432,108 checked, and nine pre-existing overlong paths. The printed drift sample included the Git index and loose Git objects. A sampled missing Git object was also absent from the local object database.
- No successful scheduled action was observed on this worker. The Mac still uses its original hostname.

## Shared Readiness Gates

The `repo-mcp` stage first failed because the macOS cache-status crate embedded 276,247 bytes of inputs at a 262,144-byte boundary. The Rust and TypeScript APFS readers now use the same focused disk information schema. The TypeScript cache test passed all four cases, and Python's independent plist parser agreed with the shared usage fixture. The Rust readiness build then admitted the cache-status crate.

The retry stopped later at `semio-framework-repo-cli`, which admits 192 files and currently references 194. The worker's readiness remains false at stage 2 of 5. This build belongs to the [Rust repository control-plane work](../../☀️02/UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE/🎫️ticket.json). The automatic runner remains enabled.

### Latest Check

- Signed scheduler status again listed `g1-m17` after the next scheduler restart and the replica attested zero incoming entries.
- The readiness runner reproduced the shared CLI file-count refusal on the next attempt and entered backoff. It remains enabled.
- A Rust cache-status test selected an older snapshot that hit the old source boundary. A run pinned after the schema change waited over three minutes for the local memory quota and was cancelled before it could compile. The TypeScript tests and the independent plist fixture check passed.

## CLI Ownership and Replica Repair

The CLI imported the anchored source-digest worker directly, charging the Rust module and its schema to the CLI. The existing source-inventory crate now owns both inputs. The CLI re-exports the same worker entry point and the source-inventory manifest and lockfile agree. Independent SHA-256 checks matched the existing cross-language fixture. The standalone Cargo check waited for the same memory pool and was cancelled when the automatic readiness runner began a new installation attempt.

A read-only Git check confirmed that the local HEAD tree could not be opened. The replica's supported repair operation was accepted by the running daemon and queued 278,933 entries from the group store. The repair and the new native installation attempt require verification before enrollment can be considered complete.

The next readiness installation passed the CLI source limit and reached the test-runner crate. That crate's 348,434-byte source closure included the entire 216,518-byte operation catalogue. The catalogue now has a native owner in the existing operation domain. The test runner and CLI help consume the same authored bytes through that owner, including the test runner's live-catalogue comparison. Cargo metadata recognized the new producer and both consumers. A direct installation now checks the new source before the automatic retry's backoff elapses.

The test-runner closure was still slightly above its limit after that separation. The native test-file planner now has its own package in the test-file domain and the runner re-exports its prior entry point. The planner's 15 existing tests moved to a test-only source file with all 14 fixture imports checked. Both new package manifests and lockfile entries were checked. The next install passed source admission and produced compiler artifacts. The replica repair remained live with a last published count of 153,692 incoming entries.

The compiler then found a missing native task-inputs selector. The task-inputs request now invokes the existing declared-inputs renderer, and the selector uses the same single-task planner and validation as dry-run. A targeted Rust fixture test and another install were started. The subsequent install encountered overlapping array decoder implementations in another framework crate. A peer's correction appeared in the live worktree, so the new install uses that correction.

The repair queue drained to zero after the daemon reloaded gracefully. Fleet comparison still reported that the archivist stage was blocked by missing objects, and a read-only object lookup still could not open the HEAD tree. Separately, the scheduler listed the worker and its own agent log recorded multiple assigned jobs finishing with exit code 0.

The second full verification found 79,380 drift entries across 711,712 checked paths, down from 364,036 before repair. The sample still contained Git index and object differences. The first task-inputs test reused an older snapshot, so it was rerun on the live worktree through the same Cargo admission path and passed. The native test-file planner suite and full native install remain under observation.

The planner's first test run exceeded its test-mode source byte limit. Its schema, policy, and text now have a separate contract owner, with identical authored inputs and verified manifest and lockfile paths. A full planner test against that layout remains pending. At 04:31 local time the manual native install (run `20261204T030603475Z-19281-wn0otu`) and the automatic retry (run `20261204T032529602Z-61389-3i0oy6`) both had live processes. The fleet receipt still reported `ready: false` at stage 2 of 5.

## Stale Git Multi-Pack Index

At 04:37 local time both failing subtree IDs were found in the intact 7,563,441,607-byte shared pack. Parsing the individual pack index and decoding each object reproduced its Git SHA-1, and Git read both objects with multi-pack lookup disabled for the read-only commands. The local multi-pack index instead routed both IDs to a pack that had been retired. The archivist's reported base tree was itself present, but a normal recursive read failed at the first unreadable descendant.

The replica's existing Git maintenance now discards a machine-local multi-pack index when a pack or its individual index is absent. A language-independent fixture creates overlapping packs with Git, confirms Git accepts the original index, retires the preferred pack, and verifies that the surviving pack remains readable after the sweep. The shared-worktree Git suite passed all 82 tests. The worker's maintenance sweep discarded one local file of 78,524,112 bytes. Ordinary Git reads of both affected objects and recursive reads of both HEAD and the archivist's base tree passed after the repair. The complete replica verification found 63,270 drift entries across 711,953 checked paths, down from 79,380. Of the 50 reported examples, 46 were valid Git objects whose archived bytes differed and four loose objects still failed a local Git lookup. The stage record continued to show the old missing-object reason. Replica status had a fresh checkpoint, the same reported code digest as several peers, and a lagging verdict. A batch read subsequently resolved every one of the 310,095 blob references enumerated from the archivist's base tree. The replica verification reported no index-tree difference.

The build agent drained and restarted after the Git maintenance code changed. It registered again at 04:50:44, and the next signed scheduler check returned HTTP 200 and listed `g1-m17` for both roles. The native installation continued producing compiler artifacts. The fleet receipt still showed attempt 8 running at stage 2 of 5, and the native bootstrap completion marker was absent. The Mac still uses its original hostname.

### Follow-up on the Repair

All four missing loose-object examples from the latest verification have puts in the current group journal, and every referenced blob was present on the shared store. By 04:55 local time two of the four had materialised on the worker. The live replica was concurrently progressing through 69,941 of 170,222 entries in its publish scan. The latest signed scheduler request still listed the worker. The automatic native installer was alive and waiting for the manual build's product lane, while that build continued producing compiler artifacts.

### Readiness Queue Watchdog

At 04:58:50 local time the watchdog stopped the automatic `repo-mcp` process after ten minutes without recognized progress. The previous installer log showed recurring Cargo product-lane notices while the manual build still held the requested lane. The notices arrived about a minute apart with 26 nested command lines between them, outside the existing four-line capacity lookback. The automatic stage restarted at 04:59:20 and queued for the same live build.

The readiness supervisor now tracks the latest English and German notices that explicitly say the Cargo waiter holds no leases. Its decision uses the notice's declared queue age and refreshes only when a new notice arrives. The existing capacity freshness and maximum wait apply. A live-runner test covers the intervening command heartbeats, and fixture cases cover a held-lease message, both languages, expiry on repeated output, and the wait maximum. All 15 capacity-watchdog tests passed. Python independently rendered the canonical Cargo messages and matched the fixture's liveness sequence.

The separate Cargo planner test reached the compiler pipeline but did not finish. It was cancelled to release its reservation when the native installer was waiting to rebook memory. The native installer and automatic readiness stage were left running. At 05:07:50 the updated supervisor adopted the same automatic installer process, PID 28696. At 05:08 the manual installer and automatic installer were both alive, the receipt still had readiness false at stage 2, and the replica had scanned 110,283 of 170,222 entries.

### Installer Lane Handoff

At 05:10 the manual installer had waited more than nine minutes for a wider memory grant. The capacity broker reported that the `repo` unit needed about 4,096 MB. The automatic stage was alive and had repeatedly reported the same product-lane holder. I cancelled the manual install at 05:11 after confirming the automatic process was live. The manual process and its lane holder both exited and released their leases.

The existing automatic installer passed the lane wait and built the macOS ARM64 scheduler helper, publishing the output to the fleet cache. The scheduler restarted, and signed worker and submit checks both listed `g1-m17` again. At that checkpoint the readiness receipt still reported false at stage 2, the replica had scanned 120,701 of 170,222 entries, and the original hostname remained in use.

By 05:13 the automatic build reported 369 fresh Cargo artifact rows, including the repository CLI library. The remaining `repo` executable unit reached the same 4,096 MB admission gate. At 05:15 its compiler supervisor and the automatic installer were both live, waiting for another 2,507 MB while a separate live graph planner held 7,540 MB of reservations. The machine was under memory pressure. The replica advanced to 137,573 entries. The capacity gate remains enabled and the readiness receipt has no completion marker.

### Replica Stage Recovery and Planner Source Boundary

The replica finished scanning all 170,222 entries and published 26,595 changes. Its log then recorded a Git objects-missing repair, and the local Git stage transitioned to shared. After a graceful reload, the ordinary replica status reported the shared stage tree `b80d4f09b8ed6758aca8d31772b95ac7d05606f3`. Its checkpoint was still catching up, so a new full verification was started. Two sampled loose objects from the previous report still had not materialised at the first post-scan check. The new full verification reported 41,256 drift entries across 714,424 paths, down from 63,270. All 50 sampled paths named valid local Git objects, and the shared index matched. The scheduler continued to authenticate the Mac and list its worker after another scheduler restart.

The Cargo grant grew to 4,695 MB, including process overhead. A subsequent build snapshot failed on the test-file planner's authored source boundary. A concurrent edit had restored a direct module reference to the operation catalogue. I reinstated the planner's existing catalogue dependency and preserved the current planner code and contract imports. A read of the edited file with the production Rust source-closure parser measured 172,429 bytes in build mode and 227,519 bytes in test mode against a 262,144-byte limit. Restoring the direct catalogue reference in memory raised the build closure to 389,253 bytes.

The repeat installer process had already captured its older sources and exited with the same refusal. The readiness supervisor remains live and has scheduled its next retry. Locked offline Cargo metadata confirmed both intended dependencies. The worker journal published the repaired planner source, and its content hash matched the live source. The targeted Cargo planner suite against the live checkout passed all 18 tests. The readiness supervisor was still live in its scheduled backoff, with the next attempt due at 05:42:43 local time. The shared Git stage remained current, and both worker and submit credentials still authenticated to the scheduler.

### Verified Planner Build and Replica Canary

The repaired planner entry was present in the group journal with the current source hash. The full targeted native planner suite passed all 18 tests. The follow-up Rust fixture test for the live native task-inputs selector passed. The automatic readiness retry started at 05:42:58, started capturing a consistent source snapshot, and remained alive in stage 2 while it waited for host capacity.

The replica's ordinary status again reported the shared Git stage. Fresh worker and group-server attestations agreed on HEAD and the index tree. The replica code verdict still diverged. The daemon's running code digest had no sealed copy locally or in the group store, and the live worktree digest was already different. The replica is following the configured canary order for newer code, so no recovery snapshot was created under the old running digest.

### Live Native Source Admission

The retry captured source snapshot `f49019bb4093` and passed the earlier source boundary. Its Cargo output recorded the catalogue and contract units, a fresh compilation of the native test-file planner, and a fresh compilation of the repository CLI library. By 05:53 it had produced 369 Cargo artifact records. This is the first live installer attempt to verify the repaired planner through the normal native installation build.

The remaining `repo` executable unit is alive and waiting for 1,585 MB of additional memory above its current 2,511 MB grant. At 05:54 the signed scheduler checks still listed `g1-m17`; the replica was live and its Git stage was shared. The readiness receipt remained false at stage 2, the completion marker was absent, and the original hostname remained in use.

### Shared Pack Applied and CLI Source Ownership

A new 4,719,548,491-byte Git pack and its index and reverse index materialised after the replica finished its 96,640-entry scan and restarted gracefully. Git read all four previously missing sample objects. Fresh attestations agreed with the group server on HEAD and the index tree. The new running replica code also had a valid local recovery seal. Full post-pack verification reported 14,641 drift entries across 715,791 checked paths, down from 41,256. All 50 sampled paths named valid local Git objects and the index verification reported no mismatch. Signed scheduler checks still listed the worker after a scheduler restart.

The native executable's reservation grew to 4,719 MB, but the compile still waited for physical headroom. The running installer then detected that a peer had changed an input and recaptured its sources. The recaptured CLI exceeded its source-count ceiling at 193 of 192 files. The existing native language expansion and the exact authored language protocol now have a Rust package in the runtime language domain. The CLI facade and its help and build-command readers consume that package. The production-style source-closure parser measured 180 authored files for the current CLI library, down from 182, and confirmed that neither language source is compiled into the CLI itself. Workspace and lockfile entries were checked. The targeted runtime-language test passed, and Bun's independent replacement produced the same output. A CLI library check using the corrected live source is running. The automatic installer remains in backoff until 06:25:52 local time.


### CLI Check and Readiness Supervisor

At 06:20 the standalone repository Cargo check exited before invoking the compiler. Its source planner reached the native CLI entrypoint and refused the build-script-generated `build-verbs.rs`. This check does not provide the deferred generated-input ownership that the declared native installer uses. The result leaves the CLI integration unverified. The readiness supervisor restarted with a fresh heartbeat and retained the existing retry time. Signed worker and submit requests both returned HTTP 200 and listed `g1-m17` among 16 workers. The replica heartbeat remained current while its publish scan was processing 184,259 entries.


### Cross-Platform CLI Source Budget

The production source parser counts 11 CLI library outputs owned by its build script. Including those outputs, the first check counted 191 files for macOS ARM64, 192 for Linux x64 and 194 for Windows x64, against the 192-file ceiling. The existing Rust lexer and authored-path and generator analysis now have a Rust package in the compiler syntax domain. The CLI build-limit command and compiler each consume the package. The package owns the existing shared Rust fixture tests. No parser or budget behavior was changed. The new production source-closure totals are 187 for macOS, 188 for Linux and 190 for Windows. These are source-admission checks using the three target configurations. The Windows and Linux binaries have not been built here. The matching TypeScript fixture suites passed 6 tests, including their independent installed Rust grammar comparison. The new native syntax package's Rust fixture test run is in progress.


### Automatic Installer Retry

At 06:25:52 the readiness supervisor launched the declared `repo-mcp:install` again. It captured snapshot `ed0996df9393` for 178,161 files and proceeded into the native build after its initial capacity wait. At 06:29 the stage remained active and the readiness marker was still absent. The worker's published replica records for both extracted package manifests, the workspace manifest and the lockfile all matched the SHA-256 digests of the local files.


At 06:30 the automatic installer had emitted 371 Cargo artifact records. It compiled the new runtime-language package, the new Rust syntax package and the CLI library from source, and reused the compiled test-file planner. The earlier CLI source-count failure did not recur in this build. At 06:33 the remaining `repo` executable was alive in the managed memory queue. Its current reservation was 1,606 MB and its predicted link reservation was 4,096 MB. The existing physical memory and lease thresholds stayed in effect.


At 06:39 the native Rust syntax package passed all four shared fixture tests. The live cross-platform source check still passed after intervening shared edits with 188 files counted on macOS, 189 on Linux and 191 on Windows. The installer recaptured its inputs four times after detected edits to the MCP installation-generation code and remained active at stage 2. The scheduler had restarted again and listed the worker among 17 workers in both signed checks. The final executable, readiness marker and pinned scheduler smoke job remain pending. The macOS hostname still requires the interactive fleet hostname command.


At 06:40 the executable's reservation reached 4,096 MB and later 4,653 MB. The broker continued to wait for physical headroom. It requested another source capture at 06:42 after a fresh dispatch source edit. At 06:42:48 the file modification time and readiness log agreed with that change, and the supervisor still reported the MCP stage running.


### Worker Replica Checkpoint Agreement

At 06:43 the worker and group server published fresh, matching replica code, HEAD and index-tree attestations. The supported replica status compared them at a shared checkpoint and rated both `ok`, with code, manifest, HEAD and stage tree in agreement. The local convergence record showed no items, and the sidecar code record was current. Other peers were lagging or used different code, so the overall fleet verdict still reported disagreement. The native readiness process and its build workers were alive when checked, and the completion marker was still absent.


### Guarded Bun Build Inputs

While the native installer recaptured the shared tree, it encountered a Rust reference to a guarded Bun module before that module was present. A concurrent change added the production Rust guard and its test-runner module declaration. The live CLI source count still passed at 188 files on macOS, 189 on Linux and 191 on Windows. The Bun operand and ceiling fixtures passed all 12 tests in a child with the wrapper's locale overrides cleared so the fixture could set English and German itself. In the first wrapper-inherited run, 10 passed and the two real-process cases emitted English where their German assertions expected German. The current native retry remains the verification for the complete Rust integration.


At 06:55 the active installer compiled the Rust test runner and CLI library after recapturing the guarded Bun source. The earlier unresolved-module error did not recur in that capture. The native executable and the remaining readiness stages were still pending.


### Native CLI Installed and MCP Verified

At 06:57:41 the declared installer built the native `repo` executable and installed it at `~/.local/bin/repo`. The readiness supervisor recorded stage 2 as successful, cleared its failure, and started dependency sync. The build reported that 117 live files changed relative to its captured snapshot, so the installed binary was verified directly. A Codex-profile MCP handshake initialized server `repo` version 1.0.0, listed 64 tools and 9 resources, and exposed `repo://goals`. The signed worker and submit checks each returned HTTP 200 after a scheduler restart and still listed `g1-m17`. At 06:58 the stage 3 dependency sync was active. The native completion marker and locally confirmed hostname change were still pending.


Dependency sync completed and the supervisor recorded stage 3 before entering tool setup. A macOS login shell and interactive login shell both resolved `repo` to the verified native binary under `~/.local/bin`. An explicit probe of `/usr/local/bin/repo` confirmed that path still serves the bootstrap launcher and directs MCP callers to install the native command. The enabled shell startup path selects the native installation.


At 07:11 tool setup was still running. Its live processes restored fleet dependency generations for multiple workspace scopes, including `mit-bestand`, `hub`, `teaching` and `semio-tech`, then continued source replay. The successful stage receipts remain native setup, repository MCP and dependency sync. Tool setup and the workspace build must still complete before the readiness receipt and scheduler smoke test can be checked.


### Fleet Preflight and Git Discovery

The first live preflight reached the shared NFS store and cache, but three checks that shared the replica status call timed out at 15 seconds. The Git guards also skipped. A parallel Git probe reproduced a race where an in-flight executable discovery returned a cached miss to other callers. The resolver now shares the in-flight probe and caches the result when it finishes. Its regression failed before the change and passed afterward against the real Git command's result. The full Git suite passed 83 tests.

The second fleet preflight used the supported 60-second timeout. The replica and file watcher passed. The Git guards ran and found one actual failing check, 11 shared index paths rejected for length. Every path is under the existing November 13 `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION` ticket. All 11 were confirmed directly against the live shared index and path rule. Warnings cover clock administration access, pending native readiness, spelling differences, tracked CRLF scripts and replica latency. The worker cannot rewrite the archivist's shared stage. The remaining setup stage continued processing dependency ownership.

All 11 rejected paths also exist in the committed HEAD. The following paths are relative to the November 13 ticket root.

```text
wave-1122-dist/L1-patched/new-files/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🌡️flavour-need/🐍️.py
wave-1122-dist/L1-patched/new-files/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🌡️flavour-need/🔣️.json
wave-1122-dist/L1-patched/new-files/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🌡️flavour-need/🟦️.ts
🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/💧️spill/🟦️.ts
🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts
🧰️scripts/R25/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🪟️publication-window/🟦️.ts
🧰️scripts/R30/payload/base/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧬️schema/🔣️.json
🧰️scripts/R30/payload/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧬️schema/🔣️.json
🧰️scripts/R45/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🌐️remote-exchange/🧪️tests/🧹️lost-leaves/🟦️.ts
🧰️scripts/R5/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🗓️scheduling/🧪️tests/🧭️boundary/🧬️schema/🔣️.json
🧰️scripts/R5/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🔌️provider-closures/🧪️tests/🪡️tool-cover/🟦️.ts
```
