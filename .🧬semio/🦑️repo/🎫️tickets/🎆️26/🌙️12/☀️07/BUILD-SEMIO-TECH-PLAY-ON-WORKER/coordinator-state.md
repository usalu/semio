# Coordinator State

## December 16 at 20:10 Pacific

- Active serial native retry session `26587` and memory watch session `29838`. The watcher runs in `20261217T040952619Z-89436-dt42fh` and monitors exact install parent PID 89229. Initial sample was kernel-normal with 5,172 MiB immediately available, 1,889 MiB compressor use and no requested pages. The previous guarded installer reached Cargo planning and then failed on the stale retirement dependency, without a guard interruption. The latest live source removes precisely that orphaned declaration and preserves the existing canonical decoding dependency. [Source repair](job-context-retirement-owner-2026-12-17.md)
- The interactive worker profile and adaptive watchdog are active. Replica and spool stay enabled. Only automatic Ready, background graph and remote owner pool are off on this one worker. The watchdog acts on kernel warning and critical pressure or sustained low immediate memory with corroborating page demand, plus a small physical reserve. Do not start overlapping heavy work. [Worker containment](application-memory-pause-2026-12-16.md)
- The native publication used for now is still `602747ff004d1ac537c572758fa459c70c5e6f450a61a474b65d13fde5076ccb`. The corrected Darwin sampler is awaiting this rebuilt executable. The Play artifact is still pending. Follow the frozen-source and sequential verification steps below after native publication.

## December 16 at 20:08 Pacific

- The user reported macOS pausing Codex because the system ran out of application memory. The replica LaunchAgent is running with `SEMIO_READY=off`, `SEMIO_GRAPH_SERVER=off` and `SEMIO_OWNER_POOL=off` on this interactive worker. Replica and spool stay enabled. After the local reload, macOS sampled 7,111 MiB unused. The persistent environment-only change was verified in the job and plist. Use one heavy foreground operation at a time. [Memory incident and worker containment](application-memory-pause-2026-12-16.md)
- The Darwin sampler correction is in both TypeScript and Rust. TypeScript focused test and SQLite oracle passed. Native rebuild `20261217T040524894Z-86427-cv31ih` captured `2dc3aa8dae59` and failed in Cargo planning because the live `job-context-step` crate added a reference to the removed duplicate `semio-framework-value-native-decoding-retirement` manifest. The attached watchdog exited cleanly with no interruption. Toolchain and Entry are repairing and auditing the current owner. After repair, rebuild once with the local memory guard, then verify the installed executable and real sample. [Sampler change](macos-application-memory-2026-12-17.md)
- Native generation `602747ff004d1ac537c572758fa459c70c5e6f450a61a474b65d13fde5076ccb` is active. Its release-source receipt and six checked contracts match the then-pinned Play source. Writer Bridge, Framework, and the root Cargo lock have been settled through owned update and locked fetch under this native. APFS all-scope synchronization exited 0 and the live package bindings point into the APFS store. No full Play run is currently active. [Build verification](local-release-verification-2026-12-15.md)
- Play snapshot `c7533e9ca309` is ineligible. A standalone Cargo check from the held lane wrote two tracked schema indexes before compiler capacity admission. I stopped both the check and the old Play run. Re-run the focused Flow check from the live checkout first, with a matching installed native tool and the independent watchdog. Then capture the next Play source through `SEMIO_LAND_CACHE=/Users/ueli/.l`. The documented override uses `/Users/ueli/.l/o/3f08/s`, separate from the tainted default lane and on the same filesystem as the checkout for copy-on-write. Its Play lane was absent when checked. Keep the case-sensitive APFS machine state, WASM tool pin, `--parallel=1`, Cargo parallelism 1, graph cut concurrency 1, and a 4,608 MiB plan limit. Attach the guard to the actual new run PID. Verify every package link after capture and graph startup. [Held source write audit](held-snapshot-cargo-writes-2026-12-17.md)
- Remote-cache probes still returned HTTP 503 at 19:17. Continue using the APFS local state. A successful Play build, Products verification, official CDN export and matching independent cohort digest remain pending.

## December 16 at 19:18 Pacific

- Active Play session `1416`, run `20261217T030426596Z-26863-g6b1nc`, holds cut `sha256:c7533e9ca3094067542d00d4840744a21e5c135810d3df51bf7fc4421c9463cc` in `/Users/ueli/.l/3f08/s/source-bf30dda1`. The graph worker restarted after a memory-growth request. The six-scope auditor passed after restart and again after the live root moved back to the default store. The snapshot package links stayed on APFS. Explicit `--snapshot=sha256:<digest>` uses the existing sealed lane without running the capture linker if its original lease can be reacquired. Omit the fresh-source override for that retry. [Release verification](local-release-verification-2026-12-15.md)
- Active native installer session `29259`, run `20261217T031230407Z-36470-26fzb0`, captured `/Users/ueli/.l/3f08/c/a5d67eb2ffc8`. It admitted 549 CLI compiler sources. The cut includes all previously repaired entry seams and the restored `partition_blocks_opening` helper. Its checked ingress, capacity, tool and dependency contracts match c753 byte for byte. Verify the actual installed generation after compilation. The previous `qd7d5b9` run exited 1 on that one missing probe after replaying 522 units. [Dependency partition probe](dependency-partition-probe-2026-12-17.md)
- The cold workspace Cargo sync failed again at Writer Bridge's stale `Cargo.lock`. After compatible native publication, use the authored scoped managed `update --workspace --manifest-path`, then `fetch --locked`, only for the bridge and needed Framework manifests. The root lock's archives were already available. Configured remote cache probes again returned HTTP 503 at 19:17. Continue using the APFS local state.
- After verified native publication, exercise the Flow component manifest with a genuine release-mode `repo cargo` check for `wasm32-unknown-unknown`, when capacity permits. Use the existing Play command's graph work until the old launcher's incompatible tool registry is reached. The scope-specific native recovery route and the active Play cut are independent. Delivery still requires a successful full Play build, verified Products receipt, official CDN export and matching independent cohort digest.

## December 16 at 19:05 Pacific

- Previous Play run `20261217T023634045Z-95213-aodtby` exited 130 in graph planning. Its graph reached 924 durable owner checkpoints. A restarted graph worker had replaced root projected package links from the live checkout after that checkout returned to the default store. The independently audited cut `58adffa97be4` is ineligible for delivery. [Snapshot custody](play-snapshot-binding-2026-12-17.md)
- Graph readers no longer write the snapshot projection. Fresh capture and retained-lane acquisition remain its owners. Focused red and green tests cover both construction paths and assert modern worker source wiring. The APFS all-scope rebind has restored the six live links. Fresh Play run `20261217T030426596Z-26863-g6b1nc` is active. Verify physical endpoints after capture and graph startup with `observe-play-snapshot-dependencies.py`. The checker rejected the previous drifted cut with 1,082 issues and passed a separate three-case fixture. [Projection repair](snapshot-projection-reader-2026-12-17.md)
- Installer cut `e39803274490` passed the graph reader then failed the CLI's stale stage-lock enum matches. Captured retry `6205c973034f` contains the live production corrections and updated ingress fixture, and Cargo is active in APFS lane `qd7d5b9`. The three installed CLI generations have incompatible registry schemas. Keep the newly sealed Play snapshot for reuse with the verified next CLI if the bootstrap reaches a compiler gate. [Installed CLI audit](installed-cli-capacity-schema-2026-12-17.md)
- APFS Products verification, Flow browser compile and CDN export remain pending. The authenticated producer still needs an independent selected-store projection to remove its reliance on a live link during the cut. For this worker, verify all projected endpoints before release execution. [Capture custody audit](snapshot-producer-store-guard-2026-12-17.md)

## December 16 at 18:46 Pacific

- Active Play release `20261217T023634045Z-95213-aodtby` is graph planning on immutable snapshot `58adffa97be4a03c4731537de4fa3b110837210245cf9034b034b0ea95729106`. The active lane is `/Users/ueli/.l/3f08/s/source-bf30dda1`. All six package scopes were scanned and 7,697 symlinks had no dangling or old-state paths. Ten source checks passed. The root lock's 709 registry archives are present. The Play build has no published receipt yet. [Snapshot custody](play-snapshot-binding-2026-12-17.md)
- Active native installer `20261217T024110081Z-99930-gpeo6b` sealed `/Users/ueli/.l/3f08/c/e39803274490` after an authorized private root lock refresh. The cut contains the repaired committed-prefix graph document reader. The previous compile reported one Rust error in that reader. New binary publication and focused Flow compilation are pending. [Graph document request custody](graph-document-request-custody-2026-12-17.md)
- The APFS JavaScript synchronization exited 0. A live Ready daemon periodically retries native setup using the default state. Its exact conflicting children were cancelled through its existing control immediately before capture. The eligible Play cut already has independent external links. The documented environment override remains the current run's state selector. [Checkout build-state routing](checkout-build-state-routing-2026-12-17.md)
- After the build receipt is available, verify Products against APFS and export through the declared Play task. Compare the verification scripts' cohort digests before delivering the CDN tree. [Release verification](local-release-verification-2026-12-15.md) · [Measured development speed](progress-and-build-speed-2026-12-16.md)

## December 16 at 18:09 Pacific

The worker's direct local build commands use `SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state` on a case-sensitive internal APFS volume. Preflight ran successfully with the pinned Rust toolchain, and the fresh state has all 709 archives named by the root Cargo lock. The configured remote-cache probes returned HTTP 503. Cargo is running locally with a one-job ceiling under memory admission on this 16 GiB worker.

- The native installer is compiling sealed source `eb2a12ebaa4e` in APFS lane `q691b2f`. Check its actual output and the exact installed frontend contract before beginning the Play release. The native toolchain audit verified the earlier ten source guards on that cut.
- JavaScript dependency sync is in the binding and provider verification phases. The live root `node_modules` link now resolves to the new state's managed generation. Wait for the owner's terminal receipt before taking the next Play source snapshot.
- The snapshot overlay uses the selected machine state. A focused macOS test covers the declared Products alias even when the owner creates the physical partition after capture. Confirm the green result in the latest audited source before starting Play.
- The previous Play run passed 29 tasks and stopped during final assembly on unresolved Rust ownership imports in Flow browser WASM. The repairs have passed structural checks. Run the focused compile and verify the full release from a new cut.
- Complete Play release and export, validate the Build receipt against the physical Products state and compare its cohort digest with the CDN export independent verification. Then close the ticket. [Verification log](local-release-verification-2026-12-15.md) · [Measured development speed](progress-and-build-speed-2026-12-16.md)

## December 15 checkpoint

The following notes record the earlier disk-image incident and the recovery plan in effect at 06:20 Pacific.

### Goal

Build `@semio-tech/semio-tech-play:build` (release) on this worker and return the build. Every fix must work for the whole fleet.

### Temporary I/O Limit During the Disk-Image Incident

Run no heavy I/O on this host: no release build and no parallel test runs. The host wedges behind userspace disk images ([root cause](worker-wedge-root-cause-2026-12-15.md)). The release LaunchAgent `tech.semio.worker.play-release` has `RunAtLoad=false`.

### Work Streams

| Stream | Doc | State |
|---|---|---|
| Memory gate over-grant and growth stall | [graph-growth-overgrant.md](graph-growth-overgrant.md) | Code is in source (TS and Rust `settleGraphPlanDecisionV1`, slice-pool `plan-grant-unfundable`). Tests have not run |
| Storage steps 1, 2, 6, 7 (directory backend, fold-safe, CAS, budget) | storage-directory-backend.md | Agent running |
| Storage steps 3, 4 (lanes on `~/.l`, delete overlay volume and hot-volume) | snapshot-lanes-on-worktree-volume.md | Agent running |
| Storage step 5 (delete the image stack, deny-list law) | [design](storage-without-disk-images-design.md) | After steps 1–4 |
| Root liveness watchdog in provisioning | worker-liveness-watchdog.md | Agent running. Needs one `sudo` provisioning run per worker |
| Stale-snapshot test verdicts: test-file silently ran a 2026-12-14 09:59 snapshot when a peer half-edit blocked promotion, so every pass is suspect | stale-snapshot-verdicts.md | Agent running. The blocking peer edit (unexported port delegators in `🧾️custody/🟦️.ts`) was fixed by the coordinator on 12-15 06:40 |
| Concurrent test admission. Four agents testing at once drove compressed memory to the Warden danger ceiling. The Warden killed live-tree promotions, so tests fell back to a snapshot 21 h old | — | Interim: every agent tests through the host-wide lock `scratchpad/serial-test.sh`. Long-term: the host-capacity gate should admit test runs against compressor and swap headroom, not just free memory, so concurrency is safe without an external lock |
| `hdiutil`/`diskutil` probe storm | — | Largely superseded by step 5. Re-check after it |

### Planned Steps at That Checkpoint

1. Run the switchover on this worker, following the design.
2. Run the affected tests serially.
3. `release-job.py arm-retry` on the last attempt, then `launchctl kickstart gui/$UID/tech.semio.worker.play-release`.
4. Monitor the attempt log and fix source-churn failures.
5. `release-export` gives the build in `dist/cdn`.
6. Close the ticket.
