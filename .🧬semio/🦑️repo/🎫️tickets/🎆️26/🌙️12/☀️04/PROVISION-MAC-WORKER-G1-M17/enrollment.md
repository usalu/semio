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


### Full Replica Recheck

At 07:26 the full verifier checked 719,567 shared paths and reported 164 differences, down from 14,641 in the previous full check. It still exited 1. Of the 50 reported examples, 39 were extra local loose Git objects and 10 had different raw bytes. Python independently decompressed and verified the expected Git SHA-1 for all 49. The remaining object was absent locally and ordinary Git could not read it. Neither the live shared index nor the recursive HEAD tree referenced it. The group journal recorded a recent put from `g1-m06`. The available 533-byte group-store blob matched both the journal SHA-256 and the Git SHA-1. The replica process was alive. The same nine local path refusals remain a separate condition from the 11 tracked preflight refusals. Tool setup remained in its live dependency processing stage.


By 07:30 the missing sampled object had arrived through normal replication. The local bytes matched the journal SHA-256, its decompressed content matched the expected Git SHA-1, and ordinary Git read it as a tree. The tool setup process was still alive and advancing through selected dependency ordering.


### Tool Setup Retirement Progress

At 07:35 the original stage 4 process was still alive and recorded one obsolete dependency generation retired. It began processing a second generation and was reading its selected payload. The workspace stage and bootstrap completion marker were still pending. The scheduler requires the readiness receipt before it accepts the worker-pinned smoke operation.


### Readiness Publication and macOS Consent

The tool setup child stayed alive while its readiness supervisor's heartbeat stalled. The launcher restarted the supervisor, which adopted the existing tool setup process. The new supervisor heartbeat is current. The worker's shared readiness, sidecar and replica receipts have stopped advancing, while the group server and peers continue publishing. The new supervisor logged a network-volume consent wait. The launcher access receipt also reports `waiting` for Documents under the repository launcher identity. The Mac operator must confirm any pending access prompts for `repo`.

A ticket-local observation process is running. It submits a read-only `doctor --json` request pinned to `g1-m17` only after a live supervisor publishes a ready receipt, all five local stage receipts exist and the native bootstrap marker appears. Its output file is created exclusively so the same watch cannot submit twice.


### Dependency Retirement Watchdog

The active tool setup logged advancing postorder retirement counters while its preparation watchdog kept showing 9,880,892 counted steps and an increasing quiet time. It completed three obsolete-generation retirements, began a fourth, and then the original process exited at the unchanged 1,800-second quiet bound. The local supervisor recorded the failure at 07:50:45 and scheduled the supported retry for 07:51:17.

The source now emits a bounded count keyed by the dependency generation being retired. The watchdog counts genuine advancement on that generation and rejects duplicate, decreasing, malformed, wrong-mode and out-of-bound events. The regression failed before the change. All 15 tool progress tests and all 25 selected retirement tests passed afterward. The Python oracle independently matched the shared fixture. No timeout or storage limit changed. The new stage run is required to verify the live result.

The macOS Documents consent remains pending for the launcher, and the worker's shared readiness receipt remains stale. Signed scheduler worker and submit status calls still returned HTTP 200 and listed `g1-m17`. The pinned test has not submitted.


### Local Tool Setup Recovery

The original tool setup process exited at its watchdog limit. The readiness supervisor then stopped responding and the launcher restarted it, while the shared receipt remained stale. No tool setup child was present when I started the same supported `repo tools setup all` command locally.

The first local retry verified the dependency store and reached pinned Bun provisioning, then failed the cache store's inherited-control check. The tool setup command now derives its store operation from the actual caller control and the provisioner's cancellation signal instead of creating a separate root control. This preserves the store's existing validation. Its 9 command tests passed. The second local retry passed the earlier Bun failure, continued through the pinned tools, and reported the WebAssembly tools and Rust target ready. At 08:02 it was compiling pinned Trunk 0.21.14. A successful local setup still needs confirmation through the official readiness stages and pinned scheduler test.


### Local Tool Setup Completed

At 08:10 the local `repo tools setup all` exited 0 after setting up the 21 pinned tools. It installed Trunk 0.21.14 and the pinned Chromium browser and headless shell. Bazel 8.4.2 reported its Darwin ARM64 binary and 156 module blobs ready. The shared receipt and local supervisor still recorded only the first three official stage completions. No official workspace child was present, so I started the exact declared workspace build from the checkout to verify and populate its outputs while the readiness service recovers. No bootstrap marker or stage receipt was written by hand.

### Workspace Verification And Pinned Smoke

The local workspace build completed the owner inventory scan at 08:20, with 631 checks and 202,542 source observations. Graph-record verification then progressed to 697 records by 08:22. The bounded pinned-smoke observation expired at 08:21 before job submission because the published readiness receipt was stale and its publisher was no longer alive. The launcher continued to restart the readiness supervisor and record the pending macOS network-volume consent.

At 08:26 the graph worker gave back its 2,693 MB reservation after reaching 3,288 MB, and the managed graph service queued its first larger retry. The minimum reported reservation was 4,110 MB. The host gate reported 0 MB available above its 2,048 MB floor while other operations held active grants. The workspace command remained active.

### Readiness Supervisor Store Access

At 08:27, a live macOS stack sample of readiness PID 91030 found its main thread in `openat$NOCANCEL` for all 83 samples. The heartbeat worker remained responsive while the main loop aged. The supervisor had already emitted the pending network-volume consent warning. The sample confirms a blocked open without identifying the file path.

Two synchronous readiness readers skipped the shared-store access gate. The herd port queried peers even for the local tools stage, which is outside the herd policy, and workspace plan funding queried worker and server receipts without checking the current verdict. Both now check the existing process gate before reading shared fleet records. The herd port skips peer I/O for stages outside the herd policy. The regression uses actual peer records and an open/closed fixture evaluated independently with SQLite. Before the fix a closed store still returned one peer and a wait verdict. After the fix the stage-plan, herd, plan-funding and store-writer suites passed all 31 tests. The main-thread stack is retained under the generated ticket output pending cleanup.

At 08:39 the replacement supervisor (PID 9702, current code digest `9718bdfdd79c`) reported a healthy loop heartbeat of about one second and started the official tools stage with three jobs. The launcher again reported pending network-volume consent, so the shared readiness receipt remained stale. An ordinary scheduler job, `0b537c72-b8cb-4c15-be05-09d81d155d6c.1`, finished with exit 0. This job was assigned by the scheduler independently and was not the pinned smoke. At 08:36 all four signed/discovered scheduler status checks had returned HTTP 200 and listed `g1-m17`. The workspace verification process was still alive and queued for the graph slice pool.

At 08:39:36 I restarted the 45-minute pinned-smoke observation after confirming the prior observer had exited and no job log existed. At 08:40 the new readiness process still had a subsecond loop age and a live official tools process tree. The observer remains gated on a current shared ready receipt, all five local receipts, and the bootstrap marker.

### Live Fleet Preflight Recheck

A fresh topology preflight with the 60-second timeout ended at 08:45 with exit 1, 23 checks, two failures and six warnings. The launcher Documents access check now explicitly reports `worktree-access-denied (waiting)` with the exact installed launcher path and consent prompt. The other failure is the same 11 shared-index paths. The actual macOS path length check passed its native 1,023 UTF-8-unit limit. The group NFS mount and required mount options, disposable store write, cache HTTP health, clock skew, replica service, watcher, compaction, Git and local symlinks passed. Replica status warned about lag on peers g1-m10 and g1-m13. Measured event visibility on this worker was 52,042 ms at p95 and 6,078 ms median. The fresh output is in the generated ticket folder.

An 08:41 sample of the running official tools command showed the main thread polling the event loop in `kevent64` and three Bun pool threads waiting in `openat$NOCANCEL`. The open paths were unavailable from the sample. At 08:44 the replacement supervisor still had a live loop and official tools process tree, but the tool command showed only periodic heartbeats after source materialization. The separate workspace build had a live root and was queued behind a graph slice worker using CPU. The pinned-smoke observation was still running. Neither official readiness nor a pinned job result was available.

At 08:47 the local workspace build regained a slice. It completed 631 owner checks, restored 11 checkpoints, verified 775,078 memo rows and started publishing the admission memo. At 08:49 the same build had verified 837 graph inventory and fleet records. The official tools child still emitted liveness lines, but had not passed source materialization. The readiness supervisor and pinned-smoke observation were live.

### Live Stage Follow-Up

The local workspace command remained in the same live run and advanced from 1,157 verified records to its first project-owner read at 08:54. The capacity service showed its graph plan with a 4,110 MB reservation. The earlier smaller reservation was handed back through the normal capacity service before this retry.

The official tools wrapper remained PID 9927, and its supervisor PID 9702 continued to update the heartbeat. At 08:54 the watchdog's last reported activity was still the 11,648-entry Nx source verification. The local state still lacked tools and workspace completion receipts. The second ordinary scheduled job from 08:39, `ab8e3336-21c3-46f5-b524-2a97166c9f7b.1`, also finished with exit 0. No pinned smoke was submitted.

At 08:57 the graph service handed back its second under-sized reservation after observing 4,982 MB against 4,110 MB. The existing command remained alive and queued its next attempt with a 6,228 MB minimum. No duplicate command was launched. The official tools phase still had its original stage wrapper and last reported source-verification work.

### Fleet Graph Offload Eligibility

At 09:03, the local composition host answered its supported service status with one request in flight. The workspace run and pinned-smoke observation were both live. A remote graph operation requires the chosen fleet worker to pass its own readiness check and hold the requested replica cut before execution. The fresh scan of the group origins found zero published ready receipts: thirteen workers reported workspace, two reported tools, one reported dependencies, one reported repo-mcp, and two origins had no readiness record. The local run therefore remained in the capacity queue. No duplicate graph request was submitted.

At 09:07 the broker admitted the live workspace request with 4,396 MB reserved under its existing isolated-slice policy. The planner reported that its previous 4,982 MB observation was beyond the reservation for its smallest slice, so it runs one slice at a time under the memory warden. It passed 3,309 verified graph records in this attempt. Earlier that morning the fleet's published records showed active workspace builders on g1-m01, g1-m07 and g1-m08. No peer had a ready receipt for a remote graph operation.

At 09:11 the retried graph slice reached project-owner reads, then the host warden suspended its worker while it waited for a 5,340 MB capacity decision. The official tools command had run over 30 minutes and still emitted periodic liveness lines, but had reported no work beyond Nx source verification. The original workspace command, tools wrapper and pinned-smoke observation were live. No new readiness receipt had appeared.

### Launcher Consent Receipt Collision

At 09:12, launchd reported the previous consent probe had exited 0, yet the launcher still had a waiting receipt and no valid proof. The code used `launcher.json` for two atomically written documents with incompatible schemas. Calling the normal launcher-status writer after a successful probe overwrote its proof. A regression reproduced the overwrite with a language-independent fixture. A second regression reproduced preflight reporting a wait despite a valid current proof.

The proof continues to use the original file that the boot shim reads. Launcher status now goes to `launcher.status.json` and preflight checks any pending launcher receipt against the actual proof for the current launcher bytes and worktree. Independent Ajv validation and the resident consent, launchd, topology and replica boot suites passed all 109 tests. The boot fixture now uses an isolated repo command and allows enough time for its two bounded runs. The production boot shim and its file format required no edit.

At 09:16 the supported launchd probe helper started a new probe under the actual launcher. The helper exited 4 after its observation window, with the probe still active as PID 92613. The new status receipt says waiting and the probe has not written a proof. The corrected topology preflight at 09:19 verified that the two actual failures are launcher Documents consent and the 11 shared-index paths. The old waiting row no longer supplies the preflight failure. The separate readiness service still reports pending shared network-volume access.

The original workspace command passed planning and started the three declared build targets with eight prerequisites. All eight prerequisites and `@semio-tech/norm-din4108:build:prototype` completed. The Rust norm implementation and repo-mcp build have not produced completion lines. The official tools supervisor and the observer for the pinned scheduler smoke remained active.

By 09:21 the workspace run also reported `repo-mcp:build:prototype` completed. Only the Rust norm build lacked a completion line. At 09:22 launchd still listed the actual consent probe PID 92613 as running. The workspace command and pinned observer remained live. Scoped Git whitespace checks passed.

At 09:24 the second pinned-smoke observation expired without submission. No valid ready receipt or pinned job log existed. The Rust norm build was still advancing through real Cargo compiler invocations in the original workspace run. The readiness supervisor had detached its tools wrapper during the normal source-change handover, preserving the existing child for adoption. The launcher consent job remained live.

At 09:25 the replacement readiness supervisor reported that it adopted the existing tools stage without starting it again. Its source digest matched disk. Its shared-store probe again timed out waiting for network-volume access. The scheduler briefly refused connections at 09:26. After its new start at 09:26:40, all four signed/discovered status checks returned HTTP 200 at 09:27 and included g1-m17 among 15 workers. The Rust norm Cargo job advanced through additional compiler units. The live launcher probe remained blocked in an open syscall; the sample did not identify the path.

### Local Workspace Build Completed

At 09:35 the exact local workspace build command exited 0 in its original run. Nx reported all three declared targets and all eight prerequisites successful, including `@semio-tech/norm-din4108-rs:build:prototype`. The command reported that 50 of the 178,215 input files changed on the live tree during the run, starting with the DIN 4108 Cargo lockfile. The success therefore proves the admitted snapshot and its artifacts. The official tools and workspace receipts remain necessary to attest the current tree. The official tools wrapper and the authentic launcher consent probe were still alive. The shared receipt continued to say unready.

With the local build finished, I started the supported, read-only full replica verifier against the canonical NFS store to recheck the previously measured drift. It does not publish an attestation or produce readiness.

### Post-Build Replica Audit

The fresh full verifier completed at 09:37 with exit 1. It checked 720,077 paths and found 5,422 byte-level differences and nine path-policy refusals. The earlier full verification had found 164 differences. The new verifier returned its first 1,000 entries, all under the loose Git object directory. Git could not resolve the 941 objects whose loose files were missing. None of those 941 was referenced by the live HEAD tree or Git index. Python independently decompressed and verified the expected Git SHA-1 of all 59 extra local loose objects. The remaining 4,422 differences were outside the verifier's returned sample.

The subsequent replica status reached the NFS store, recognized the running daemon PID 64443, and reported a shared Git stage. Its health and published worker head were still more than two hours old, so these checks do not prove current replica convergence. Its aggregate incoming queue reported ten events. I started a read-only Git connectivity check for the current references and index. No objects were modified.

The official readiness watchdog reported that it stopped the tools process tree at 09:35:39 after ten minutes without recorded progress. It scheduled a retry after 30 seconds. At 09:38 the supervisor heartbeat was current, and no new stage child had been recorded. The installed native repo still completed MCP initialization with 64 tools, nine resources and the goals resource.

The read-only Git connectivity check exited 0 with no diagnostics. This verifies connectivity of the current reachable Git objects while leaving the replica byte differences and unsampled entries unresolved. At 09:39 the official readiness supervisor still had a current heartbeat, the bootstrap marker was absent, and no new tools stage child had appeared.

### Worker Readiness Blocked Audit

At 09:43 the signed worker and submit checks all returned HTTP 200 after the latest scheduler restart at 09:41:28 CET. The scheduler listed g1-m17 among 16 workers. Native MCP and local tool setup passed. All three local workspace targets and eight prerequisites passed on the admitted snapshot. Git connectivity passed. The post-build fidelity audit still found 5,422 replica byte differences. The local doctor command exited 0 with a degraded verdict, five warnings and three informational findings. It reported a replica backlog of 18,120 events (77 percent VCS), no whole-workspace graph, an idle holder from a separate MCP process, and Docker and FFmpeg absent from the foreground PATH. Docker and FFmpeg are outside the declared worker tool setup. The origin-filtered scheduler findings section returned no findings; the doctor and replica checks remain the evidence for local backlog. The replica status `lost` field counts 3,319 retained files in its local recovery area and is not an event-loss counter.

The official tools attempt was stopped by its own watchdog at 09:35. At 09:43 its wrapper and the local workspace process had terminated. The readiness supervisor and replica daemon were alive, with no new readiness stage child. The local supervisor had only the native, repo-mcp and dependencies receipts and no bootstrap completion marker. The shared receipt still reported false at tools and was more than two hours old. Neither smoke observation submitted a job.

The corrected, live launchd consent probe (PID 92613) still has no completion receipt. macOS approval for the repo launcher in Documents and network-volume access for the fleet service remain required. The Mac still uses its original hostname, and the supported hostname operation requires interactive confirmation. Preflight also requires the archivist to correct the 11 shared-index paths documented above. This worker cannot rewrite the shared index. Until those external conditions change, no further in-scope operation can establish authoritative readiness, current replica convergence or the pinned scheduler smoke result. The enrollment ticket remains open.

### Resumed Enrollment

At 10:35 the launcher probe had exited 0 and written a current Documents proof. The worker's shared readiness, memory and attestation records were all fresh. The official tools stage had produced its completion receipt and the supervisor was running the declared workspace stage as PID 6429. Scheduler status authenticated both worker and submit roles and listed `g1-m17`. The current hostname was still `Uelis-Mac-mini.fritz.box`. A new bounded observer verified the live workspace stage and will submit the worker-pinned doctor only after an authoritative ready receipt, five local stage receipts and the bootstrap marker exist.

The resumed fleet preflight ran 23 checks and found one failure. Worktree access now passed, and the same 11 shared-index paths remained refused. At 10:38 the workspace process had reached graph owner intake, with 110 of 628 taken. The new readiness supervisor PID 10749 continued publishing fresh state. The original workspace wrapper PID 6429 remained active across the supervisor restart.

After access was restored, replica status found the running daemon PID 9805, a healthy store and 0 behind events and bytes for g1-m17 and g1-server in that status snapshot. The resumed full verifier exited 1 after checking 727,055 paths, down to five differences from 5,422. All five returned paths were in other active tickets, with three state differences, one content difference and one extra local file. No loose Git object appeared in the difference list. The nine path-policy refusals remained separate. Fresh worker and server attestations still had different checkpoint, code, manifest and index values, so the latest independent attestations do not establish convergence at the same checkpoint.

By 10:50 the official workspace command had repeatedly verified and published the selected graph. The subsequent build launch detected a loader edit after its source snapshot and then another source change while building, and the command started its documented retry. The supervisor still reports the same live workspace wrapper and has retained the first four stage receipts.

### Workspace Retry and Graph Handover

By 11:03 the workspace retry still retained its original official wrapper. It had recaptured its graph after concurrent loader edits, and its newer resident graph service was waiting for the earlier service to hand over one in-flight graph slice. The earlier graph worker resumed and used CPU after the capacity broker increased the reservation. The readiness supervisor and pinned-smoke observation were live.

The worker's fresh attestation advanced to shared index tree `24d81dd9c5d58862099c0c00a4d258c8e7b8c006`. A read-only check after the index changed confirmed the same 11 refused paths in the live index and in HEAD `ee3a328d0bc5560752ef483d92e678b37c1338c7`. The current fleet comparison still exited 1. It compared fresh settled receipts and reported a code mismatch for g1-m17 at its checkpoint. The group server also differed on code and HEAD relative to the reference used by the report. The hostname remained unchanged.

At 11:07 the prior resident graph service exited through its normal superseded-service handover after its final in-flight slice. The new service then opened the workspace retry's graph inventory and started validating the saved memo against the live tree. The official workspace wrapper and supervisor stayed active. No process was signalled manually.

By 11:16 the workspace retry had finished the new graph service's selected plan and passed its plan verification. It moved through tool-index loading into build implementation source admission and graph cache access. The command detected three concurrent build implementation edits, admitted their current source and continued. The supervisor still reports workspace running and the pinned observer has not submitted a job.

By 11:21 the official workspace command had passed six of its eight prerequisite tasks, including schema generation, UI generation, the asset build and framework actor type generation. Its supervisor published fresh workspace status and retained four local receipts. The 45-minute smoke observation expired before readiness and submitted no job. A new observation was started after the prerequisite builds advanced.

By 11:24 all eight prerequisites and the DIN 4108 build had passed. By 11:27 the official Rust DIN 4108 build was compiling its Rust prerequisites. The fourth local stage receipt and current supervisor were healthy, with the final workspace receipt and pinned job still pending.

### Fleet and Replica Recheck

In the 11:27 fleet comparison, g1-m17 was fresh and settled at the selected checkpoint, with verdict `ok` and no differing fields. The fleet comparison exited 1 because three peers differed on code and other peers, including the group server, were lagging. The independent replica verifier checked 728,134 paths and found nine differences plus nine separate path-policy refusals. The 60-second preflight again reported 23 checks, one failure and five warnings. The failure is still the same 11 shared-index paths. The most recent event visibility sample reported 59,466 ms at the 95th percentile, compared with a 5,000 ms warning threshold. The hostname remained unchanged.

At 11:40 the Rust DIN 4108 target passed. By 11:43 the same readiness wrapper was building the final `repo-mcp` target through the native CLI Rust manifest. The supervisor still reported workspace running with no refusal, and the pinned observer was active. `nfsstat -m` confirmed the required NFS mount options remained in effect during the replication visibility warning.

At 11:56 the last workspace target reached the `repo` executable. At 12:03 a process sample placed its native compiler scheduler in the broker admission wait. At 12:04 capacity status showed normal memory pressure and 402 MB of spare headroom above the configured 2,048 MB floor while the official `run-many` grant and a separate graph plan were active. The official wrapper retained the completed prerequisites and both DIN 4108 targets. At 12:06 the second smoke observer expired without submitting a job, and I restarted the observation after confirming the publisher remained live and the pinned log was absent.

At 12:00 replica status was reachable with `sync: true`, running daemon PID 55896, the shared index and healthy store. The daemon heartbeat stayed fresh at 12:05, while the last shared attestation was about 13 minutes old. The earlier settled comparison therefore applies to its 11:27 checkpoint.

### First Official Workspace Build Passed

At 12:11:41 the official workspace wrapper exited 0 after 5,792 seconds. The archived workspace output verified all three targets and eight prerequisites and reported 760 of 178,250 inputs changed since its snapshot. The supervisor kept the successful timing under the previous launch digest `715f9348cfd8`. It reran the native prerequisite in five seconds under current digest `80d6796bb61a`, then started a fresh workspace verification as PID 68339 at 12:11:48 with launch digest `782895e929fc`. The Unix native bootstrap input had been edited at 10:35:41, after the successful workspace wrapper started. Completion validation requires a match with the current launch and prerequisite digests, so the previous result did not create an authoritative workspace receipt. The pinned observation remained active.

The scheduler restarted at 12:01:48 and authenticated the discovered and signed worker and submit checks at 12:10. All four requests returned HTTP 200 and listed g1-m17 among 12 workers. The shared replica attestation refreshed around 12:11:04.

After the native prerequisite was reapplied, the installed `~/.local/bin/repo` passed a fresh MCP handshake at 12:13 with version 1.0.0, protocol 2024-11-05, 64 tools, nine resources and `repo://goals`. At 12:23 the new workspace graph had taken 82 of 627 owners. Its supervisor, shared readiness snapshot and shared attestation were fresh, with the original new wrapper still running.

### Official Readiness and Scheduler Execution

At 12:36:51 CET the replacement workspace run recorded exit 0, with all three declared targets and eight prerequisites passed. The supervisor applied the fifth local stage receipt, wrote `.cache/f/native-bootstrap.done` and published `ready: true` for `g1-m17`. `repo fleet status` independently displayed ready liveness for the worker and a fresh heartbeat.

The observer then tried `repo fleet run --on g1-m17 doctor --json` from this worker. It exited 2 with `no worker could take the operation: g1-m17`. The fleet command selects candidates before opening a scheduler session, and the checkout replica candidate reader excludes the submitting origin. No pinned doctor job was created. A separate enrolled origin must issue that particular named command. The worker subsequently completed real scheduler assignments: by 12:39:49 its local agent log showed 53 matching start and successful terminal lines for assignments that both started and ended after readiness. For example, `bfa16bda-c2da-4f37-9e67-521350087a42.1` started at 12:39:00 and returned completed exit 0 at 12:39:04. This verifies scheduler dispatch and worker execution independently of the named doctor check.

### Post-readiness Preflight and Replica

The 60-second preflight ran 23 checks, with one failure and four warnings. Identity, macOS worktree access, native bootstrap and the required NFS mount options passed. The failure is the same 11 overlong paths in the shared Git index. The latest preflight also warned about event visibility at 181,290 ms at p95. The independent replica verifier passed after checking 729,276 paths with zero differences. It reported nine path refusals separately. The fleet comparison marked `g1-m17` fresh and settled with no differences at the chosen checkpoint. It exited 1 because other origins differed, including the group server on code. The running replica reported `sync: true` and used shared index `24d81dd9c5d58862099c0c00a4d258c8e7b8c006`.

The fleet report marks this Mac hostname as duplicate with `g1-m01`, `g1-m07` and `g1-m15`. The supported interactive `repo fleet hostname apply` operation proposes `semio-g1-m17` and requires terminal confirmation and sudo. Applying the hostname requires the Mac operator. The shared-index path cleanup requires an archivist with permission to publish the index. The enrollment ticket remains open.

At 12:40 the read-only Git connectivity check passed. All four signed and discovered scheduler role checks returned HTTP 200 and listed `g1-m17` among 14 workers. The published readiness, local supervisor heartbeat and shared attestation were all under five seconds old. The hostname still resolved locally as `Uelis-Mac-mini.fritz.box`.

### Shared-index Cleanup Evidence

The 12:42 CET preflight still failed only on the 11 tracked paths. Native bootstrap passed. The fleet table showed `g1-m17` ready with a one-second heartbeat and the duplicate hostname `uelis-mac-mini`. The worker log showed 86 scheduler assignments with both start and exit 0 after readiness by 12:41:17.

A read-only check at commit `c7d39e7de9493bf026c64ab1d3e87e4c04b03a98` found all 11 paths in the current Git index and committed tree with identical object IDs between the two views. The 329–381 byte paths are numbered in the order of the list under Fleet Preflight and Git Discovery. The current canonical worktree paths have three identical blobs, seven different blobs and one path absent from the index. Git can read every archived blob in the table.

| Path | Path bytes | Archived blob | Content bytes | Canonical indexed blob | Comparison |
| --- | ---: | --- | ---: | --- | --- |
| 1 | 346 | `6cadac2aa3fa628e9cfdb163a5619b0ba5a22b8d` | 1207 | `6cadac2aa3fa628e9cfdb163a5619b0ba5a22b8d` | Identical |
| 2 | 348 | `5d45d3f72255b85dbaba8d55810eb6c402a8df0f` | 2066 | `5d45d3f72255b85dbaba8d55810eb6c402a8df0f` | Identical |
| 3 | 346 | `bb9cc91a8bc22228ff15496c87f4a24b8accc18c` | 6202 | `bb9cc91a8bc22228ff15496c87f4a24b8accc18c` | Identical |
| 4 | 339 | `5a8248002b39e98b96596d126aa23e3b1e78a110` | 3956 | `d96e5a199335805d626261d7b11d92394d3d335c` | Different |
| 5 | 329 | `783d2779f3be6485c2fbec204087ad370a9e8270` | 29994 | `f42d1578300e986a545b8e2549a4706b080812e1` | Different |
| 6 | 378 | `c026f97696430a6082d989f909f264c8ef71ff3a` | 17813 | Absent | Canonical path absent from index |
| 7 | 381 | `9c3bfff821fca52ccb54a91a2d9cd0a72dadcef6` | 10754 | `c497ef6eca37ca31af4f3734ce0c2280d5a10d81` | Different |
| 8 | 380 | `bb76939206eb313d63853a338563d402df95f150` | 10754 | `c497ef6eca37ca31af4f3734ce0c2280d5a10d81` | Different |
| 9 | 331 | `98c7187a00c8491606a9297ff9ed222396a2dffa` | 4196 | `87a7e96af0e9eb950b9d2225490b19eb6a56b8ae` | Different |
| 10 | 335 | `aa7cf314e203886a7f86740de3790de0b9b03380` | 1311 | `2d76b053cb9dd3e96b2a7f88f73aa5bac77cf5e1` | Different |
| 11 | 350 | `df533c89c391c16542f068de47764fc8b65d230b` | 8219 | `2a242fb5e2118bd35e72a98827e7c71b245c1434` | Different |

The November ticket contains references to `wave-1122-dist`, `stage4-uploader-spill` and `R30/payload`. The archivist can use the referenced commit and blob IDs for provenance and check those references when removing the tracked copies. The three identical blobs also exist at their canonical indexed paths. Review the eight historical payloads separately before any cleanup. No copied source, Git mutations or changes to the November ticket were made on this worker.

At 12:44 CET, the third consecutive enrollment audit after the worker became ready confirmed the same external blockers. Live preflight again reported 23 checks, one failure on the same 11 shared-index paths and four warnings. The fleet table showed `g1-m17` ready with a fresh heartbeat and the duplicate hostname `uelis-mac-mini`. The readiness publisher was live and the bootstrap marker was present. A successful named `doctor` check from another enrolled origin remains unverified. The goal is blocked on the Mac operator and archivist, and the enrollment ticket remains open.
