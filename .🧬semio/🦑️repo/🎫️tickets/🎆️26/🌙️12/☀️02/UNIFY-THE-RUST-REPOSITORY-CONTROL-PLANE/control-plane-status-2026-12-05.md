# Control plane status · 5 December 2026

## 06:10 CET · 5 December

The optimized macOS candidate from eaa152 passed all 11 planner groups and 18 public interface groups and was installed. The installed generation hashes to b46da09fb5dbdaf5d6debab3b10777f6e134e33bb3832a5b0d7e2c583ee3b6c3. Linux and Ubuntu qualification passed for this source. Its Windows executable was cross-compiled; Windows runtime remains unverified.

Nine launches of the frozen macOS executable gave median process wall time of 12.70 ms for MCP dry-run and 2.38 ms inside the required workspace initialization phase. The help/version benchmark on this executable gave 17.5/16.6 ms. On the installed launcher its corresponding nine-run profile warned at 26.8/25.9 ms against the 25 ms target with load per core 1.50. An independent rotated measurement of the actual installed launcher measured 17.30/18.66 ms. Load, executable path, and timing method differ between these measurements. The slower result remains part of the record.

The subsequent debug build passed the native public Stage default in English and German with no Cargo or script child. For successful positive changes, the preceding debug build's English and German public operations preserved live bytes and matched an independent pinned Cargo run. The two measured wall times were 141.64 s and 128.39 s, with about 0.1 s in each spent outside the registered Cargo command. The new optimized release is capturing its source, including Stage, placement, the MCP benchmark, cache observation and unit cache changes. It is separate from the generation just installed.

[Public qualification](🗑️generated/routes/eaa-macos-qualification.log) · [Installed generation](🗑️generated/routes/eaa-release-activation.log) · [Native Stage](native-stage-lock.md) · [Latency evidence](🗑️generated/routes/eaa-installed-rotated.json)


## 06:04 CET · 5 December

The native Stage lock public English route now passed against independent pinned Cargo, including identical staged lock bytes and an unchanged live manifest and lock. Of 141.638 s total, 141.535 s elapsed inside the registered Cargo command. The German public rerun is in progress. The optimized macOS build has reached its final repo compiler process. Live Windows execution is still outstanding.

The real public cache-status successor now correctly distinguishes a confirmed cache-protocol miss (404) from unavailable protocol probes (503). The live fleet can also identify an absent worker registration separately from a cache-health refusal. The integrated successor measured its Rust placement decision at 9.768 ms after reading scheduler status. [Cache status](cache-probe-authorization.md) · [Worker placement](worker-placement-diagnostics.md)

The build catalogue has 34 public families, of which 29 have a conditional native handler. The remaining effort must be measured per executable operation and option. A separate public-daemon restart restored the dashboard-owned terminal receipt and replayed the task output. [Migration inventory](public-command-migration-denominator.md) · [Dashboard restart](dashboard-owned-restart-verification.md)

Future agents can now inspect categorized Cargo cache misses. The physical regression recovered an older usable entry after a malformed newer one, and six actual Cargo builds verified cross-checkout reuse. [Cache diagnostics and measured overhead](cargo-cache-miss-diagnostics.md)


## 05:51 CET · 5 December

The successor debug binary passes the maintained public MCP startup benchmark. Five launches gave a median of 18.4 ms wall time and 10.3 ms for workspace initialization, both below the provisional 50 ms budgets. A successful process that printed a phase name without emitting the event correctly failed strict validation. The new native Stage command also passed four tests on physical APFS with real Cargo, including changed locks in English and German. The full public Stage route is retrying after its first admission timed out. These changes are newer than the optimized release candidate.

The macOS build has emitted 359 Cargo artifact events. A separate fleet client fix now explains seven distinct reasons a named worker cannot be selected. Its two suites passed 39 tests and 605 assertions. The exact reason for the earlier live refusal cannot be recovered from the old client. [Placement diagnostics](worker-placement-diagnostics.md)


## 05:48 CET · 5 December

The optimized eaa152 candidate passed on real ARM64 Linux and in an Ubuntu 24.04 container. The Linux build took 16m07s. After resource admission, guest qualification took 11s and exercised MCP workspace negotiation, task discovery, and the dashboard task observer through completion. The Windows executable linked in 14m51s and passed PE inspection. Windows execution remains unverified. The macOS build had spent 36 minutes including admission and was still compiling. The installed Mac release remains the previously qualified build. [Linux evidence](release-eaa152-linux-qualification.md)

The next finish line is the macOS link followed by 11 planner groups and 18 interface groups. Allow tens of minutes for this milestone if admission and linking continue normally. A Windows execution date depends on a runnable Windows worker. Whole-project completion has no reliable date until the remaining script-owned commands are inventoried and routed through Rust. The Stage lock successor has reached the registered Cargo worker through the public English command. End-to-end publication is still being verified.

At 05:48 the Mac had 10 logical CPUs, 16 GiB RAM, a one-minute load average of 10.90, and 6.7 GiB of free disk. Four agent slots are allocated. Disk admission has limited the Go conformance run. One named fleet operation targeting a recently current Linux worker exited before acceptance. The remote cache returned HTTP 503. Local builds and targeted checks continued. These readings measure different constraints; load average alone cannot establish CPU saturation.

Recent fixes include stable snapshots across file/directory changes, coherent field values and hashes from one read, and rejection of incomplete Cargo build logs as proof of a release. The graph change removed 841 filesystem reads in a 100,000-entry test. Thirty-nine related tests passed. A whole-repository TypeScript run exhausted its resource loan; four scoped compiler checks passed. [Graph evidence](field-observation-coherence.md) · [Snapshot evidence](source-topology-during-release.md) · [Compiler checks](scoped-typescript-and-loan-audit.md)

For faster future work, prioritize a single command inventory with native ownership and conformance coverage, a continuously runnable worker per platform, and per-phase timings for queueing, startup, first fleet row, complete refresh and publication. Reuse artifacts by verified inputs and report cache miss causes. A maintained public MCP initialization benchmark is in development. It must observe actual workspace initialization on every timed launch.


## Windows successor linked; graph field observation corrected

The Windows x64 successor completed in 14m51s. Its 47,922,176-byte PE has SHA-256 `ea2fcfaf1cc374c384312f058310aa7d6ff840d83db53c0fdc904143dcc2224d`. Independent binary inspection and the Cargo log agree. All 376 first-party artifact events were rebuilt from the selected checkout; 41 registry artifact events were observed. Qualification now also rejects incomplete Cargo event logs, including a demonstration against this build before the linker finished. Native Windows execution remains open.

The four scoped TypeScript checks passed on 15 verified input files and configurations after correcting diagnostics in their shared dependencies. The repository-wide check still has no completed compiler result. Functional checks passed 39 tests and 2,258 assertions. During those tests a reproducible live edit exposed graph discovery returning data different from its recorded digest. Reading each field once fixed the inconsistency and eliminated 841 filesystem reads on the 160-owner probe. The public-process tests now traverse every page of the tool and resource catalogues across six invocation forms, with 139 passing assertions on the corrected executable and an observed failure on the older installed binary.

[Field regression and cost measurements](field-observation-coherence.md) · [Windows binary receipt](🗑️generated/routes/eaa152081db3-windows-subject.json)

The current debug executable reached a task-capable MCP initialize reply in 23.5 ms bare, 25.0 ms with an explicit language and 25.8 ms on the JSON route. These are medians of seven rotated launches per form during active builds. The optimized candidate needs its own measurements.

A fresh authenticated fleet-status read found six workers advertising checkout-test capability and headroom. The shared content host returned 503 on each of its three protocol probes. Its owned volume had 10,634,919,936 bytes free against a 10,641,746,165-byte reserve. A selected worker therefore still lacks verified end-to-end remote acceptance on this sample.

The same eaa152 source also produced a 48,378,120-byte ARM64 Linux executable in 16m07s. Independent ELF inspection and first-party build lineage passed. Its extended native guest and Ubuntu checks are queued; those results remain separate from compilation.

## Concurrent source capture corrected

Three physical reproductions showed that concurrent edits could omit a newly allowed root file, retain a deleted directory or make capture fail on a file becoming a directory. The working implementation reobserves the selected roots and reconciles changed paths while retaining verified copies. The maintained checkout suite passed 28 tests and 238 assertions, including a retry that preserves the same attempt number and a symlink-to-directory replacement that leaves the external target untouched. This fix follows the sealed eaa152 candidate. [Reproduction and verification](source-topology-during-release.md)

The public typecheck ended with exit 2 when its resource loan expired before the compiler could produce a result. The authenticated fleet still advertised execution but returned zero Windows workers. These are separate remaining checks.

## Successor release in qualification

The public release selected source `eaa152081db39558f5e6469f36169527032fa1eba727f4215b9dd17c5275ed3d`. All 320 designated materials matched their sealed source rows and physical bytes, including the dashboard activity and workspace-selection corrections. The prepared macOS interface test stage verified 4,230 files. The optimized macOS build and both cross-builds are underway. The release acceptance watcher requires both workspace-negotiation routes and matching dashboard activity on the optimized executable. The focused graph suite finished with 76 assertions in 17.21 seconds, including the actual interrupt under blocked stderr. The broader timeout remains recorded separately.

## Client-root negotiation and native Linux verified

The rebuilt macOS debug executable `f88b9d8b7437` passed the official SDK workspace suite in both bare and JSON-prefixed modes. From outside any checkout, both requested client roots once and read the expected ticket. The suite also exercised root changes, multiple repositories, inaccessible directories and explicit, environment and local workspace selection. All three dashboard activity paths, four held-open-pipe dry runs, six valid and three invalid port invocations passed again on this binary. The earlier red JSON invocation made zero root requests.

The 7665 executable now passed real ARM64 Linux 6.18.60 execution and two Ubuntu 24.04.3 container sessions after a 13m58s optimized build. Guest qualification took 7.55 seconds after admission. The newer source's macOS build has entered source capture. The graph cancellation check under a full 65,536-byte stderr pipe exited 130 in 20.22 ms, emitted zero stdout and settled the recorded run. Four issued graph query pairs also passed. The wider graph corruption and recovery suite timed out after 85 assertions in its fallback subprocesses. That wider suite remains open.

## 05:14 CET · Linux build finished; client-selected workspaces

The 7665 optimized Linux ARM64 build completed in 13m58s, yielding a verified 48,747,232-byte executable. Its native Linux and Ubuntu container runs are pending admission. Both Linux and Windows now have inspected binaries on that source. Only Linux has native guest coverage on the preceding checkpoint. The successor macOS build is queued and the installed macOS release remains the earlier qualified one.

An official SDK test launched from outside any checkout found a second difference in the JSON-prefixed MCP route. Bare MCP asked the client for its roots and returned its ticket. JSON-prefixed MCP never requested roots and returned no ticket. The working Rust source now preserves whether a user explicitly selected the repository and allows the shared MCP server to negotiate with the client when appropriate. The observed failure and source change are confirmed; verification on a freshly rebuilt executable is pending. This case is now part of optimized release qualification.

The next milestone is executable proof for workspace negotiation and graph cancellation, followed by optimized macOS qualification. The last integrated debug rebuild took 39 seconds after admission; optimized Linux and Windows builds took approximately 14 and 12 minutes respectively. Local memory admission can add tens of minutes. The full migration and native Windows acceptance have no reliable finish date.

## 05:10 CET · Dashboard activity verified

The corrected macOS debug executable `adcf3fdffa3e` passed three process-level dashboard receipt checks. Bare MCP, mixed global options and `--json mcp` all published running followed by finished with the same operation exit code seen by the client. Before the fix the JSON route silently omitted both events. All four combinations of client profile and dry-run route initialized and exited with the client pipe held open. All six valid startup forms exposed the required tools and tasks, and all three invalid forms failed correctly. These checks exercised the public executable and a headless activity listener. The installed release has not changed.

The older macOS release was stopped after the replacement passed its process and SDK tests. It lacked the confirmed dashboard fix and could not pass the new activation gate. The managed optimized build for the successor has started. The previous installed release remains available throughout. Linux and Windows evidence for 7665 remains useful for platform-specific regressions.

The maintained public-process suite also passed all five tests (68 assertions). The official MCP SDK discovered 82 tools and exercised three real Stage receiver cases, including a successful lock and two expected refusals. The activation gate now checks ordered dashboard events, workspace identity and operation result on the actual release binary. The earlier 7665 source predates that fix.

The integrated debug build took 39 seconds after admission. The 7665 Windows candidate compiled in 12m24s and passed static inspection. Linux ARM64 and the Ubuntu container passed on the preceding 95842 candidate; the 7665 Linux rebuild and macOS optimized qualification remain in progress. Native Windows has no available worker. A full Rust cutover and runtime verification on every platform still have no defensible completion date. The next local tests are measured in minutes once admitted; the previous Linux release required 15 minutes after admission. At the last sample the macOS release had been active for over 20 minutes and was waiting for a reservation. These are elapsed times, not delivery promises.

A 05:09 sample of the ten-core, 16 GiB Mac showed 61% CPU idle and 15 GiB physical memory in use, including 3.3 GiB compressed. The scheduler was holding a 751 MiB reservation request behind three others, including a 4 GiB typecheck. All four chat execution slots were allocated again after the compiler-cache auditor handed off to the public-process auditor. Starting duplicate Cargo jobs would add memory demand on this host. Windows execution and a remote content store below its free-space reserve also limit parallelism.

## Improving development speed

1. Preserve one Rust implementation for equivalent public command forms. Require shared language-neutral fixtures to verify visible effects as well as replies. The dashboard receipt regression passed ordinary command-result checks.
2. Instrument the existing Rust compiler unit cache with bounded miss reasons, publication outcomes and retention events. The two official release lanes used identical keys for six sampled registry units. Three were confirmed hits on the later lane. Identical output alone cannot establish duplicate compiler work. Measure wall time recovered before expanding caching.
3. Track queue wait, compilation, linking and qualification separately by source digest and host. Reuse verified registry inputs across snapshots while rebuilding project units when paths or source change. Schedule small public-process checks concurrently with platform builds and share one candidate per source.
4. Give platform tests an explicit eligibility result and a frozen executable digest. A cross-built Windows executable can be retained and tested as soon as a native worker recovers without repeating the build. Track remote storage headroom independently of worker liveness.

[Compiler-cache owner audit](release-registry-cache-owner-audit.md) · [Platform qualification](release-7665-native-ports.md) · [Headless receipt fixture](verify-mcp-activity-headless.ts)

## Windows build and current qualification

The 7665 Windows x64 cross-build finished in 12m24s after admission. The frozen 48,064,512-byte executable passed independent PE inspection and all 376 first-party artifact events were rebuilt from the selected source. The signed endpoint still returned zero available Windows workers, so native Windows runtime behavior remains open. macOS optimized acceptance, Linux guest execution for 7665, and the newly linked dashboard-observer regression are independent pending checks. The installed macOS release remains the earlier qualified generation.

The latest measured warm debug startup through receipt of a task-capable MCP initialize reply was 12.3–13.3 ms median, depending on option ordering. The release work identified a concrete development-speed opportunity: six sampled registry compilations emitted identical files in both macOS release lanes, totaling 20,546,336 bytes. The other sampled outputs differed. Any shared cache must key on actual compile inputs and prove artifact identity.

[Platform receipts and outstanding gates](release-7665-native-ports.md) · [Measured startup](launcher-global-language-audit.md) · [Compiler reuse](release-registry-reuse-opportunity.md)

## Release priority and dashboard receipts

The intermediate 95842 macOS build was stopped once the observed global-option regression had been reproduced and fixed on the integrated debug executable. Its Linux and devcontainer results remain recorded. The selected 7665 source owns the macOS, Windows and Linux release runs. Its corrected debug executable reached a usable MCP initialization reply in 12.3 ms median for bare MCP, 13.2 ms with leading language, and 13.3 ms with the JSON flag across seven rotated samples per form.

A separate headless receipt check then found that the JSON command form returned the correct local task result but omitted the dashboard activity event. The standard and mixed forms emitted running and terminal receipts. This gap is fixed in the working source by routing both commands to the same server and publisher. Locked compilation preflight passed. The new executable and a matching event still need verification. The practical distinction matters for this project: tools can be discoverable and their commands can succeed while a developer monitoring work sees no job.

[Receipt regression](mcp-domain-agent-observer-audit.md) · [Measured initialization](launcher-global-language-audit.md) · [Evidence for sharing compiler work across releases](release-registry-reuse-opportunity.md)

## Global-option candidate

The newest registered release has sealed source `7665cc278e8d`. All 296 selected materials match the receipt. The corrected debug binary passed six real MCP capability cases and three invalid invocations, both held-open dry-runs, five maintained public process tests (62 assertions), plus the official SDK Stage suite across four entry forms. The native server advertises all 78 tools exposed by the active connector and the four Stage tools. Its public release qualification starts automatically when that source's macOS executable is published. The optimized Linux and Windows qualification requests are also bound to the same source.

The earlier 95842 Linux build took 15m03s after admission. The actual ARM64 Linux guest passed all five workloads, including discovery of both corrected Stage tools, plus two Ubuntu devcontainer public CLI and MCP runs. For Windows the intermediate 95842 cross-link was stopped during its first dependency to prioritize the fully corrected source. Its predecessor b9 passed Windows cross-link and independent PE verification. Native Windows runtime coverage remains open.

The signed scheduler now exposes eligible-looking macOS workers, but the live content endpoint returned HTTP 503 with physical free space 79,755,509 bytes below its reserve. No remote task was submitted on that observation. Local platform qualification continued. The installed macOS executable was rehashed and is still the accepted `31151c26` generation.

[296-file sealed receipt](🗑️generated/routes/7665cc278e8d-global-port-sealed.json) · [Global-option public evidence](launcher-global-language-audit.md) · [Fleet availability](global-port-live-worker-audit.md) · [Windows build](release-b9-windows-qualification.md)

## Platform and public-interface qualification at 04:32 CET

The b9 Windows recovery finished in 17m23s and both PE inspections passed. All 376 first-party artifact events were rebuilt from the selected source. Its actual Linux ARM64 guest reproduced exactly the two missing MCP commands, after the updater and fleet scheduler passed. The signed endpoint still listed no Windows workers. The newer 95842 release is compiling on macOS and for Linux; its Windows build is queued.

The sealed corrected policy compiler has now rejected both omissions in the old documents and generated tables for the repaired documents. The integrated debug binary initialized both MCP profiles with the client pipe held open and passed 10 official SDK Stage schema cases, a successful no-op lock and two localized failures across 82 discovered tools. A second defect appeared only with global option ordering. The Rust fix and six public invocation cases are in the checkout. The next integrated debugger and optimized acceptance must still pass them. Installation now requires three additional public interface groups, for 16 total alongside the 11 planner groups. The installed binary remains the prior accepted release.

The cross-platform selector resolved a named Linux x64 worker from macOS in a live read-only scheduler observation. The controlled submission intercepted the exact target and did not start a fleet job. The Stage lock owner now uses one workspace member enumerator shared with limits; real Cargo metadata validated membership and a real lock regeneration updated the edited member without altering its live lock. This follow-on work postdates sealed 95842.

On the ordinary installed runtime, 33 public invocations exercised 11 modes. Of 34 catalogue operations five advertise no early Rust handler. Several other operations conditionally hand off and require mode-level proof. Queue pressure has also extended elapsed release time beyond 20 minutes during compilation. A wall-clock installation deadline would be misleading until the additional release gates pass.

[Windows build](release-b9-windows-qualification.md) · [Linux VM outcome](release-b9a28-linux-qualification.md) · [MCP dry-run](mcp-dry-run-qualification.md) · [Global option correction](launcher-global-language-audit.md) · [Installed route measurements](installed-a0b74-route-measurements.md) · [Stage membership](stage-lock-membership.md)

## Corrected release update

The installed macOS executable remains the accepted a0b74 generation. Its help and version medians were 14.3 and 11.4 ms. That source also passed Linux ARM64 guest and devcontainer qualification. The b9 successor passed 11 planner groups but failed real MCP initialization because two stage operations lacked policy decisions. It was withheld. The corrected 95842e957d47 source is sealed, and its receipt matches all 279 selected files, including the two MCP tools, compile-time coverage check, dry-run initialization and replay handling. It still needs an optimized binary and fresh public acceptance.

The b9 Linux cross-build recovered after stale first-party Cargo fingerprints were isolated by source and target. Its optimized build took 16 minutes 40 seconds after admission. The Windows cross-link was still compiling. Native Windows execution needs an eligible enrolled worker. The original source already had a verified Windows cross-link, which only establishes build coverage.

A ten-core Mac with 16 GiB RAM reported a one-minute load of 9.90 and 12.2 GiB free disk. Six managed jobs were running. One job waited for a 1,180 MB reservation with 1,170 MB available above the reserve. All four agent slots were assigned. Adding local compilers at this point would increase memory contention. Based on recent builds, allow roughly 15–30 minutes after sustained build admission for the next platform artifact, plus public tests. This is a planning estimate, not an installation deadline. Whole-project completion has no evidence-based date until the remaining script-owned routes are enumerated and native Windows acceptance is available.

The highest-value investments are a generated route-to-runtime ownership inventory, compile-time catalogue coverage, source-safe Cargo reuse, and readiness-aware cross-platform scheduling. Track queue wait and execution separately for each platform. Publish cold and warm budgets for actual human interactions, especially the first fleet row. The measured native tool launch improved from 254.4 to 19.5 ms median and the isolated fleet history calculation improved from 49–58 to about 1.1 ms. Mounted fleet data reads still took seconds under load.

[Sealed release receipt](🗑️generated/routes/95842e957d47-mcp-stage-sealed-verified.json) · [MCP qualification](mcp-release-coverage.md) · [Linux build recovery](release-b9a28-linux-qualification.md) · [Named worker selection](dashboard-named-worker-platform-audit.md)


## 04:00 CET release update

The optimized b9a28 macOS successor was built and its executable and source receipt were frozen. All eleven planner groups passed. The official MCP SDK then found that the server exited at startup because stage lock and stage cargo had no exposure decision. The previously accepted release is still installed. We fixed the policy, introduced a native build-time coverage check shared with the runtime, and queued the corrected production release (run 20261205T025916353Z-11359-fs3fyx). The new native build check and a separate SQLite checker both find the two omissions in the old cut and zero in the updated policy. The frozen b9a28 executable independently passed all sixteen bilingual HTTP fault observations. [MCP qualification](mcp-release-coverage.md) · [Cache checks](cache-status-capacity-and-latency.md)

A cross-target Cargo cache also reused a first-party library belonging to the previous immutable checkout. The new qualification cache isolates the external compiler inputs and rebuilds checkout-owned packages across source changes. The ARM64 Linux retry advanced beyond the previous failing crate and the Windows retry obtained its own namespace. [Cross-target source identity](successor-cross-target-lineage.md)

A full integrated debug executable served ordinary no-admission tool execution in Rust, preserving argv, streams, status and cancellation. The tar median over seven alternating pairs fell from 254.4 to 19.5 ms. The same executable planned a nested Cargo test in a single-package workspace through Rust in both languages. The two samples took 55 and 40 ms. Fleet chart folding CPU time fell from approximately 51 to 1.1 ms for fifty folds of 4,000 ordered buckets. This measures the chart algorithm only. [Tool execution](native-capacity-free-tools.md) · [Cargo test ownership](single-member-cargo-ownership.md) · [Chart measurements](dashboard-fleet-column-fold.md)

## Delivered and measured

The installed ARM64 macOS release passed all 11 public planner groups and 13 CLI/MCP groups covering 34 routes. Installed help and version measured 14.3 ms and 11.4 ms. Linux ARM64 and the Ubuntu devcontainer exercised the optimized binary from the same source cut, including German CLI output, update, MCP discovery and the fleet scheduler. The Windows optimized executable was produced and its imports independently checked. Native Windows execution remains open.

The next macOS dashboard executable passed six workspace-retirement cases and four English/German endpoint-custody checks. These cover a moved checkout, an unrelated successor daemon and draining a running terminal task. The next registered optimized release is compiling against a sealed roster of 127 files. Linux and Windows successor requests are queued. Normal public qualification and installation still follow the build.

On the working tree, an address or memory record update used to reread the worker’s unchanged metrics. The regression test failed before the change. The new reader reuses the metrics independently and invalidates on platform, physical ring or time-window changes. All 30 ordinary fleet tests passed, including six sequential edits checked against a cold read. This change came after the successor was sealed.

The mounted-store test subsequently completed three cold/warm pairs on 19 origins, with 17 ready and 17 reporting metrics throughout. First-row latency ranged from 46 ms to 1.00 s. Full cold reads took 13.1–20.6 s and warm reads 3.64–16.46 s during this run. Full refresh remains a performance issue. The SQLite oracle separately reproduced all six row invalidation decisions. [Fleet measurements and regression](dashboard-fleet-row-reuse.md)

## Forecast and risks

Recent optimized Linux and Windows compilations took about 12 minutes each after admission. The next deliverable is an optimized successor and public command qualification. A queue reservation, the compilation and the tests all contribute to its wall time. The Windows fleet has yet to supply a runnable checkout. The full Rust migration has outstanding script-owned paths, so a completion date for the whole goal would be speculative.

## Resource use

All four agent slots were running at this check. On the ten-core, 16 GiB Mac the one-minute load average was 5.70. The scheduler reported four requests ahead of one Windows reservation and briefly lacked 451 MB under its managed budget. Physical free space was approximately 9.2 GiB and the public cache comparison requires 12 GiB. Work continued on release builds, dashboard validation and a narrow Windows file-publication primitive while the team identified reclaimable private build output.

## Long-term improvements in priority order

1. Publish one machine-readable command inventory with the execution owner, supported platforms and a real public conformance case per route. Derive CLI help, MCP discovery and the migration backlog from it. Count commands that actually execute in Rust.
2. Key reusable Cargo artifacts by sealed source inputs, toolchain, target, flags and dependency fingerprints. A dashboard-only native link using the resolved dependency archive took 1.79 seconds. Preserve reproducible receipts and evict regenerable artifacts by active lease and size.
3. Give each platform a small continuously enrolled qualification worker. Publish its checkout readiness, available disk, last successful execution and current queue delay. Run the same bilingual task-start, observation, cancellation and reconnection vectors across workers.
4. Bind performance budgets to public operations: process startup, first visible fleet row, complete refresh and task-start acknowledgment. Report cold and warm runs with fleet size, sample count and host load. Track waiting for admission separately from execution.
5. Keep portable fixtures with each contract. For cached reads compare every mutation against a cold read, and for native ports compare output against an independent implementation. This shortens iteration while catching defects that compilation alone misses.

[Linux execution](release-a0b74-linux-qualification.md) · [Daemon endpoint coverage](dashboard-daemon-endpoint-custody.md) · [Workspace retirement](dashboard-daemon-workspace-retirement.md) · [Successor release](dashboard-cache-release-candidate.md) · [Fleet regression suite](🗑️generated/routes/fleet-row-parts-expanded.log)
