# December 20 Install Terminal

The managed `repo run repo-mcp:install` run `20261220T012801879Z-8395-l5vpi9` ended with exit 1. Its existing `.cache/f/ready/repo-mcp.log` reports Cargo artifact build failure in `semio-framework-replica-daemon`: `error[E0432]: unresolved import semio_framework_replica_engine::stage::Hosted`. The native reinstall terminal `~/.local/share/semio/repo/reinstall-last.json` records `ok:false`, child exit 1, at 1797733496200 ms. Source admission reached 573/573 units; Cargo phase was 3164.846 seconds. No successful publication is recorded by that run.

At the 02:32 UTC read, installed `current.json` remained generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, with unchanged pointer SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`. Installed and canonical producer release receipts both hash to `d8352b9fd5e23b67fd4c0dc40b579338d4004c0695d00e0be287b56b1daad302` and declare source `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. Both copies of the frontend hash to `4a2c2ab903a7df2140a4be56dd3b09eaa830b55277ad8f3d541f3f935ddec02c`, and both dispatchers hash to `4d41d93d91e8b778e76b601c7fe3a25940bfccb41e99f48aff5b6164b90558f0`, matching their receipt. The installed pair receipt binds that frontend and release receipt. Prior strict signature verification is recorded in `dec20-install-owner-progress.md`; this observation rehashed bytes and did not rerun signature verification.

Capacity sample 1797733921420 recorded 6899 MB available, normal pressure and an empty queue, with no install grant. Read-only evidence runs: `20261220T023247796Z-14076-m9dcfo` and `20261220T023253915Z-14166-5kvfq9`. No build, promotion, restart or installation was started.

## New managed install observation, 02:50 UTC

A separate `repo run repo-mcp:install` run `20261220T024841137Z-39852-ml942e` was running, with pending terminal capture. Its log reported no compatible Darwin arm64 green generation and a live-tree source snapshot in progress, most recently 188,416 files and 1,801 MiB. No completed source digest, compiler result, signing or publication was visible in that bounded read. This is a new attempt, not the failed run described above.

Capacity sample at 1797735026535 ms recorded PID 41508 holding the install grant: four jobs, 2,048 MB reserved and 1,716 MB observed. Host availability was 7,298 MB, pressure normal, swap-out zero; other requests were waiting. The scheduler estimate is a projection, not a completion promise. The installed `current.json` still selected generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, with unchanged pointer SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`. Read-only evidence runs `20261220T025033881Z-44157-d7v2su` and `20261220T025039986Z-44386-gnmfsc`. No install, build, restart, promotion or cancellation was initiated for this observation.

## Revalidation, 02:51 UTC

Install `20261220T024841137Z-39852-ml942e` remained running with no terminal result. Its log now reports snapshot `2dcfd7fcafb4`, 188,380 files and 1,803 MiB captured in 65 seconds after three observations, under `/Users/ueli/.l/3f08/c/2dcfd7fcafb4`; the neutral build child was running. A separate snapshot `2ba8fb0af5ee` was reported removed. No full source digest, release receipt or signed publication was observed. Three selected live files (serve command, native supervisor journal and Warden checkpoint writer) matched their captured copies by SHA-256 at the read. This limited comparison does not establish that the full immutable cut includes every latest shared-tree change.

CLI test `20261220T023253176Z-14162-ll3adv` remained running with pending capture and its latest log waiting for Cargo capacity; it has no test verdict. The 1797735097520 ms capacity sample showed the installer grant held by PID 41508 at four jobs, 2,048 MB reserved and 1,863 MB observed; host availability 7,352 MB, normal pressure and zero swap-out. The queue included a 2,424 MB Cargo request blocked on memory and the installer among its blockers. Admission estimates are not completion guarantees. Read-only evidence runs `20261220T025144011Z-46895-mlp05g` and `20261220T025155205Z-47480-cxobv4`.

## Revalidation after source capture

Run `20261220T024841137Z-39852-ml942e` subsequently reported an active artifact build for the Repo CLI Cargo manifest and current compiler-artifact records. The install grant was still held by PID 41508 with 2,048 MB reserved and 1,774 MB observed in the later sample. The host reported normal pressure and negative effective admission headroom. The installed pointer hash remained `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`.

Both corrected production `Hosted` imports were present in source snapshot `2dcfd7fcafb4` and matched the live files by SHA-256. This checks the earlier compile failure's two consumers. The full compile, signing and publication still have no recorded terminal result. The later generation-bound serve query edits were made after this cut.

## Revalidation, 03:03 UTC

Install `20261220T024841137Z-39852-ml942e` remained running with pending terminal capture. Its log now contains release-profile Cargo compiler artifacts from retained source root `/Users/ueli/.l/3f08/c/2dcfd7fcafb4`; no final result or new release receipt was observed. CLI test `20261220T023253176Z-14162-ll3adv` remained running with pending capture, its latest output waiting for Cargo capacity for over 1,600 seconds; it has no test verdict.

At sample 1797735777338 ms, installer PID 41508 still held four jobs and 2,048 MB, with 1,784 MB observed. Host availability was 7,152 MB, normal pressure and zero swap-out; a 2,424 MB Cargo request remained queued for memory. Installed pointer SHA-256 remained `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`, selecting generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066` whose release-source receipt declares `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. Prior strict-signature evidence remains in `dec20-install-owner-progress.md`; this read did not repeat signing verification. Evidence run `20261220T030304258Z-72442-7ra7d7`. No admission was forced.

## Revalidation, 03:13 UTC

Install `20261220T024841137Z-39852-ml942e` remained running with pending terminal capture. Its log shows release Cargo artifacts from retained cut `2dcfd7fcafb4`, including `semio-framework-repo-test-file-contract`; the artifact build reported still running after 1,152 seconds. There is no terminal success, signing or new publication in the bounded tail. CLI test `20261220T023253176Z-14162-ll3adv` remained running with pending capture, waiting for Cargo capacity for at least 2,242 seconds and no verdict.

The 1797736358091 ms capacity sample showed the installer PID 41508 still holding four jobs and 2,048 MB, 1,829 MB observed; host availability 7,269 MB, normal pressure and zero swap-out. A 2,424 MB Cargo request remained queued for memory. Installed pointer SHA-256 remained `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`, selecting generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, whose receipt declares source `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. Signature verification was not repeated; the earlier strict verification remains recorded above. Read-only evidence run `20261220T031259229Z-95216-y1q005`. No workload or admission was started.

## Revalidation, 03:29 UTC

Install `20261220T024841137Z-39852-ml942e` remained running; the bounded output showed a new `semio-framework-repo-disk-admission` Cargo artifact and no terminal or final frontend link flags. CLI test `20261220T023253176Z-14162-ll3adv` remained waiting for Cargo capacity beyond 3,233 seconds without a verdict. The 1797737365714 ms host sample recorded 7,124 MB available, normal pressure and zero swap-out; installer PID 41508 held four jobs and 2,048 MB, 1,954 MB observed. Installed pointer remained generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`. Signature verification was not repeated. Evidence `20261220T032932235Z-33263-0axmhw`. No new workload was started.

## Revalidation, 03:35 UTC

Install `20261220T024841137Z-39852-ml942e` remained running; the bounded output showed a `semio-framework-repo-tool-report` Cargo artifact, no terminal or final link error, and the artifact build still running after 2,542 seconds. CLI test `20261220T023253176Z-14162-ll3adv` remained waiting for Cargo capacity beyond 3,612 seconds without a verdict. The 1797737753752 ms host sample recorded 5,218 MB available, normal pressure and zero swap-out; installer PID 41508 held four jobs and 2,048 MB, 1,962 MB observed. Installed pointer remained generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`. Evidence `20261220T033558998Z-48726-lnmht1`. No new workload was started.

## Queued CLI test source authority

The bounded output for `20261220T023253176Z-14162-ll3adv` records generated-source preparation and warm Cargo lane `p13b26`, followed by the capacity wait. It does not record a snapshot root or digest. Current native `test-rust` source (`🦀️test-rust/⌨️command/🦀️.rs:59-70,192-193`) declines snapshot environment, resolves the canonical workspace and launches public Repo Cargo there. Current native Cargo source resolution (`⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs:106-131`) defaults to the workspace unless a valid held snapshot receipt or declared overlay applies. The running invocation earlier reported a TypeScript kernel fallback, so these current-source rules alone do not prove which authority that already-running child inherited. The run record truncates its command and gives no source receipt.

Consequently its eventual verdict is evidence only for the test filters and source actually selected by that run. It cannot be cited as proof of the latest serve changes until a source-root/digest receipt and exact test list establish that binding. Reads `20261220T033733675Z-52435-7gfeve`, `20261220T033813847Z-54128-jz09ll`, and `20261220T033830850Z-54771-70k7sp`. No process environment was dumped and no toolchain started.

## Native frontend compiler observed

The managed cut reached the `semio_framework_repo_cli` artifact. The live process chain for the final `repo` frontend included PIDs 57424, 58755 and 59397 with `-C lto=thin` and `-C codegen-units=1`. This establishes the actual managed frontend arguments and explains the difference from the standalone Apple-linker probe that omitted ThinLTO. It does not record a completed link. At the nearby capacity sample the install grant had 1,295 MB reserved, the CLI test remained queued, and the installed pointer hash was unchanged.

At the later sample 1797738085814 ms, the install remained active with normal macOS pressure, 797 MB of effective admission headroom, 1,295 MB reserved and 2,466 MB observed for the install grant. The frontend artifact remained in flight and the source receipt pointer hash was unchanged. The separate CLI test was still waiting for Cargo capacity.

## Revalidation, 03:43 UTC

Install `20261220T024841137Z-39852-ml942e` remained running with pending terminal capture; its artifact build heartbeat passed 3,005 seconds. The existing watchdog emitted wait-state samples for Bun PIDs 42528, 42529 and 42832; these samples alone do not establish failure. CLI test `20261220T023253176Z-14162-ll3adv` remained waiting for Cargo capacity past 4,042 seconds without a verdict.

At host sample 1797738207477 ms, installer PID 41508 held four jobs, phase `plan`, 1,295 MB reserved and 2,466 MB observed; host availability was 4,207 MB, normal pressure and zero swap-out. The 2,424 MB Cargo waiter was reported 4,468 MB short. Installed pointer remained generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`; its receipt still declares source `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. No new publication or terminal failure was observed. Evidence `20261220T034334708Z-68050-2aoz41`, `20261220T034339850Z-68266-9bsuoz`. No workload or admission was started.

## Revalidation, 03:57 UTC

Install `20261220T024841137Z-39852-ml942e` remained running with no terminal result. The latest output reported `repo_dispatch` needs approximately 4,096 MB with a 1,295 MB grant; its wait for 2,801 MB growth was cancelled after 120 seconds. The parent continued reporting its artifact build running, so that message is not a terminal install verdict. CLI test `20261220T023253176Z-14162-ll3adv` remained waiting for Cargo capacity past 4,891 seconds without a verdict.

At host sample 1797739020258 ms, 7,589 MB was available, pressure normal and swap-out zero. Installer PID 41508 held four jobs, phase `plan`, 1,295 MB reserved and 1,869 MB observed; the 2,424 MB Cargo waiter was 1,015 MB short. Installed pointer remained generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, SHA-256 `4a97ba06c062927dcf1224b55c3fcc1591d1d3ae531e7e5d47f3f4b74c12b4d2`; installed release receipt SHA-256 `d8352b9fd5e23b67fd4c0dc40b579338d4004c0695d00e0be287b56b1daad302` still declares source `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. Signature verification was not repeated. Evidence `20261220T035707661Z-2197-6rpjek`. No build, promotion or force admission was started.


## Revalidation, 04:14 UTC

The exact install `20261220T024841137Z-39852-ml942e` run record remains `running`, both supervisor captures pending; its recent output continues to report Cargo artifacts from retained cut `2dcfd7fcafb4`. Its last recorded tempfail in the bounded run output is `repo_dispatch`: parent growth cancelled after 120 seconds, wrapper gave up after 140 seconds, and production retried after 30 seconds (run 4, four runs without new finished units). A later attempt is producing artifacts; that tempfail is not the final install result. The separate `reinstall-last.json` still reports the older failure and does not establish a terminal result for this run.

Installed `current.json` still names generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`; its release source receipt remains `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`. Signature verification was not repeated.

Current worktree owners are `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts` and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🦀️.rs`; the shared authenticated client remains `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-client/🦀️.rs`. The output inspected does not expose waiter IDs, so it cannot prove the identity transition empirically. Current client source calls `hold(ask, &new_id(), remaining)` on each worker attempt, hence a restarted growth worker gets a new ID; this is source behavior, not an observed pair of IDs in the retained cut. Read-only evidence runs `20261220T041326482Z-42397-qc5ggt`, `20261220T041352975Z-43647-o15m6i`, `20261220T041358526Z-44080-upzeqr`, and `20261220T041420800Z-44937-f8lmwb`.


## Terminal revalidation, 04:42 UTC

Install `20261220T024841137Z-39852-ml942e` finished failed, exit 1, at 1797741682874 ms after 6,761,737 ms; both supervisor captures are complete. Its final actionable output says `semio-framework-repo-cli` exceeded the source limit after generated `u/l/qfd5be1/release/build/semio-framework-repo-cli/51f4c26e90a2ab0e/out/build-help.rs`: **18,653/18,500 active lines, 112/212 files, 2,163,190/3,145,728 bytes**. The first-failure summary names `repo-dispatch` could not compile; the source-limit message supplies the concrete cause. The managed `reinstall-last.json` independently reports failure at 1797741682903 ms, and progress file is absent. No new release was observed.

The installed pointer still selects generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`, whose earlier verified source receipt is `02d516af92d3cee0d0a0ac2e45f36d1741131ef886d877f55b689b8d37156448`; no signature verification was repeated here. CLI test `20261220T023253176Z-14162-ll3adv` remains running with captures pending, awaiting Cargo admission and no test verdict.

Capacity status host sample 1797741773830 ms reports 6,996 MB available, normal pressure, zero swap-out, 777 MB effective admission headroom, and no installer PID 41508 grant. The Cargo request associated with PID 16887 remains queued behind the tooling freshness check, nominal request 2,424 MB; queue estimates are not completion guarantees. Read-only run `20261220T044250485Z-6413-iw2j2h`; capacity status returned exit 0. No install or build was started.


## New managed release submission, 04:53 UTC

The coordinator submitted `repo-mcp:install:release` through a pending MCP call. A bounded scan of existing 04 UTC `.cache/f/runs/*/run.json` found no matching command or capture receipt at 04:52:46; the capacity snapshot showed no install grant, `reinstall-progress.json` was absent, and `reinstall-last.json` still referred to the prior failed attempt. These observations do not prove the MCP request failed or was never delivered: no run ID, owner, immutable cut or source authority for the new call was visible in the inspected records. Await its actual receipt before attributing a source or result.

The prior CLI test `20261220T023253176Z-14162-ll3adv` remains running with both captures pending; output reports more than 8,192 seconds waiting for Cargo capacity. Installed pointer remains `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`; no signature check was repeated. Capacity sample at 1797742370249 ms had 7,182 MB available, normal pressure and zero swap-out; the existing test's Cargo waiter PID 16887 was in queue. Evidence runs `20261220T045246777Z-25540-dplpqr` and `20261220T045256709Z-25856-grqsqw`, plus read-only capacity status. No build, test or install was started for this check.


The existing readiness state separately records dependency-stage failure at 1797741881057 ms, attempt 54: `.cache/b/d/m` measured 31,566 MiB against a 27,826 MiB directory cap, with next attempt 1797743081057 ms. The recorded repo-mcp readiness stage still names the old generation, and its log ends at the previous install failure. This does not establish whether the new pending MCP call reached dispatch. Read-only evidence `20261220T045338743Z-27488-jqgm4n` and `20261220T045343003Z-27674-sf7o77`.


## MCP submission terminal after cancellation

A subsequent single acceptance check found the new run had in fact been accepted: `20261220T045301119Z-26137-k8wi3j`, command `repo run repo-mcp:install --configuration=release --output=stream --source=live`. Both captures are complete and the run ended exit 130 at 1797742457697 ms; the managed reinstall terminal also reports exit 130 and the progress file is absent. Its live source snapshot reached 90,112 files and 430 MiB before the recorded cancellation; no completed source-cut receipt was found. The output reports SIGINT/SIGTERM cancellation and lease release. Capacity status returned no install-labelled grant or waiter at sample 1797742472765 ms; this is a bounded status observation, not an exhaustive independent process-tree proof. The earlier 04:52 scan predates the newly recorded run and must not be read as non-acceptance. Evidence `20261220T045432741Z-29469-4qi8k1` and `20261220T045442998Z-29730-7s2t0r`.


## CLI fallback accepted, 04:55 UTC

The coordinator's single CLI fallback is `20261220T045512975Z-30576-y0icxd`, PID 30576, `repo --language=en run repo-mcp:install --configuration=release --output=stream --source=live`. The run record is running with both captures pending; `reinstall-progress.json` identifies PID 29897 and `waitingForCapacity:true`. The output is promoting the preflight **implementation seal** and waiting to grow a command reservation from 399 to 1,843 MB. This is not a completed compiler-source capture or producer receipt. The installed pointer still names generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`.

The previously cancelled MCP attempt's “Snapshot copy” was a whole-source copy interrupted at 90,112 files; it must not be conflated with the native install flight's bounded quiet-source census documented in [reinstall planning admission](reinstall-planning-admission-audit.md), or with the current preflight implementation seal. No completed retained source identity or evidence binding the new generated-help crate to this fallback was visible at this checkpoint. Await the actual captured source receipt and inspect its contents before asserting inclusion. Evidence `20261220T045522183Z-30902-qbs23x`. No additional run was started.


At the next checkpoint the fallback had entered its own whole-source snapshot, reaching 188,416 files and 1,801 MiB; it was still running without a completed cut receipt (`20261220T045627870Z-33405-mswhre`, `20261220T045641676Z-33907-7feudm`). The live help-data crate manifest is `⌨️cli/🧭️repo-cli/📖️help/🗃️data/📦️packages/🦀️rust/Cargo.toml`, but its presence in this in-progress capture and its admission are not yet proven. The prior CLI test remains queued, last reported 8,416 seconds; no test verdict or new installed pointer was observed.


The fallback then completed snapshot `90735431aeaf`: 188,407 files, 1,804 MiB, 77 seconds, three observations; retained root `/Users/ueli/.l/3f08/c/90735431aeaf`. The new help-data crate's manifest, `build.rs` and `🦀️.rs` exist in that retained root and each SHA-256 matched the live file at the read (`20261220T045718241Z-35273-nej3qg`). This proves those three files are in the captured cut; it does not prove complete source identity, actual compiler admission or a signed producer receipt. Snapshot output evidence `20261220T045711120Z-35067-9eqtse`.


## Install and test checkpoint, 05:15 UTC

Fallback `20261220T045512975Z-30576-y0icxd` remains running with both captures pending. Output records source-admission completion for `semio-framework-repo-cli-help-data` units 248–250 of 581, but no matching help-data or main CLI compiler-artifact record was found in the capture; source admission is not a compiled verdict. The last bounded output reports waiting for supplemental Cargo growth and artifact build still running after 940 seconds. No terminal failure or signed producer receipt was observed.

The prior Cargo test `20261220T023253176Z-14162-ll3adv` remains running with captures pending and reports waiting for capacity beyond 9,601 seconds. Its PID 16887 queue request was still waiting. Installed pointer remains generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`; signature verification was not repeated.

At host sample 1797743738464 ms, 7,171 MB available, normal pressure, zero swap-out, 999 MB effective admission headroom and 3,276 MB floor were reported. Installer grant PID 31350 held 2,048 MB, 1,920 MB observed; reinstalI progress owner PID 29897 reported waiting for capacity. Queue ETA is a projection. Evidence `20261220T051539635Z-75713-drb08k`, `20261220T051545022Z-75911-wru95m`, and read-only capacity status. No build or test was started.


## Install and test checkpoint, 05:18 UTC

Release `20261220T045512975Z-30576-y0icxd` remains running with captures pending; recent output waits on supplemental Cargo growth. Of 270 compiler-artifact events recorded at this read, none named a help or CLI target. The previously recorded help-data source-admission completion is not a compiled artifact or generated-source budget verdict. No final release result was recorded. Prior Cargo test `20261220T023253176Z-14162-ll3adv` remains running and waiting beyond 9,790 seconds. The installed pointer remains generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`; no signature verification was repeated.

At host sample 1797743916235 ms, 7,060 MB were available, effective admission headroom 901 MB, pressure normal and swap-out zero. Installer PID 31350 held 2,048 MB, 1,930 MB observed; test Cargo PID 16887 remained queued. Evidence `20261220T051836693Z-82690-1w6a0y`, `20261220T051843002Z-82937-s6ld3d` and read-only capacity status. No build, test or install was started.


## Install and incident checkpoint, 05:29 UTC

Release `20261220T045512975Z-30576-y0icxd` remains running; its latest recorded compiler artifact was `semio_framework_repo_graph_tree_epoch`, with a recent 512 MB Cargo growth wait. The prior CLI test `20261220T023253176Z-14162-ll3adv` remains pending; its queue had waited 10,437,709 ms. Installed pointer remains generation `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066`; no signature verification was repeated. At sample 1797744562630 ms, the host had 6,999 MB available, 827 MB effective admission headroom, normal pressure and zero swap-out; installer PID 31350 reserved 2,048 MB, 1,979 MB observed. Warden's latest reported level was calm, trigger null. Evidence `20261220T052923045Z-7620-6ra4km` and read-only capacity status.

The available [macOS incident report](macos-application-memory-incident.md) documents a December 17 application-memory pause and recovery samples, plus independently evidenced Repo startup captures before admission; its timed kernel query produced no usable event-time record. It therefore supports a possible pressure-amplifying workload, not a causal attribution to a specific process or Repo. The [Warden replay boundary](dec20-warden-incident-replay.md) records bounded sampled pressure and cancellation-intent evidence and explicitly describes missing event-time identity associations. Current calm samples cannot reconstruct the historical peak. No workload was started or cancelled for this checkpoint.
