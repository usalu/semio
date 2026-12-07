# Control plane progress

## Latest status on 6 December

The first macOS release candidate is built. Its English and German root help medians were 4.84 ms and 4.53 ms across 13 samples per language. It passed all eleven planner cases and seventeen of eighteen public interface checks. Guarded tool execution still needs verification. A newer source snapshot, `406864338958`, contains the workspace help, signed cancellation and scheduler fixes. All 100 expected source observations matched. Its registered release build is in progress. No replacement release has been installed.

Linux built and passed disconnected public command and container smoke tests on ARM64. Testing installation of the actual native Ubuntu release still requires its binary and matching producer receipt. Windows produced an x64 executable, but the enrolled Windows machine reported that it was unavailable. Native Windows behavior and human dashboard interaction remain open.

## Current resource use and expected finish

The coordinator and three implementation agents occupy all four available slots. Earlier Terra agents performed the independent audits. The latest capacity reading during the Ubuntu wait showed three running reservations and 2,537 MiB spare against its 6,656 MiB request. CPU, memory and workers are separate constraints. Starting a second Ubuntu build would compete for the same memory. The macOS successor build and the focused CLI verification can proceed meanwhile.

The next milestone is public qualification of the newer macOS binary. Allow approximately one to three hours from source sealing for a planning window, based on the preceding build, remote link timeout and local recovery. Linux installation depends on memory admission and the guest producer. Windows depends on a native runner. There is no reliable whole-project completion date until the remaining script-backed commands are counted and the native platform gates run.

## Latest fixes and the next performance target

The public warm Inputs repair now passes in both languages with the earlier frozen executable and the repaired working source. Both returned the identical 20,097-byte document from the resident Rust worker. End-to-end time was 3.59 and 3.72 seconds. Graph planning accounted for 3.23 and 3.30 seconds, while native projection took 64 and 86 ms. The highest-return optimization for this command is to profile the planner’s repeated work and reuse it when the declared source inputs are unchanged. These observations are one run per language. [Public verification](🗑️generated/physical-graph-3295-live-work-schema.log)

A reproducible capacity bug left memory idle. A session already at its share held the front of the queue while another session had a job that fit. Both scheduler implementations now admit the eligible job while preserving the older job’s position and existing aging policy. The Rust suite passed all five tests, and the independent decision suite passed all 1,579 assertions. The frozen successor includes both implementation changes and the shared regression fixture. [Queue replay](🗑️generated/routes/queued-session-cap-repaired.json) · [Differential verification](🗑️generated/routes/session-head-rust-sqlite.log)

## Command coverage and release blockers

The frozen successor declares 25 workspace commands and 35 top-level build operations. Six build operations have no handler listed in the catalogue, though some have special Rust paths elsewhere. The new command-by-command inventory records both registries. It also records a reproducible failure in the ordering of the language flag before an explicit script path. The Rust planner and generated help table have been repaired in the working tree. The independent entrypoint suite passed 394 assertions. Public binary retesting of this change is pending. [Command inventory and verification](command-inventory-406864338958.md)

The focused macOS binary verified the sealed Rust toolchain in both languages using an isolated capacity directory initialized by the Rust product. The default host still uses a different transaction protocol. Qualifying the shared host requires proving that independent writers exclude one another and preserve outstanding grants. [Sealed-tool verification](🗑️generated/routes/focused-sealed-rust-verify-admitted-proof.jsonl)

## Resident graph planner

A repeatable graph projection benchmark with 4,096 dependency owners and 16,384 edges produced the same output digest before and after changing duplicate-edge lookup. The median of nine runs fell from 50.24 ms to 4.17 ms on this host. This measures the projection itself. The full warm command still needs a separate end-to-end measurement. The new regression suite also caught an undeclared project named `toString` entering the graph through an inherited object property. Legitimate projects named `__proto__` remain addressable. [Earlier measurements](🗑️generated/routes/resident-dependencies-before.json) · [Current measurements](🗑️generated/routes/resident-dependencies-after.json)

The previous planner exhausted its call stack on a 65,536-task dependency chain. It now produces the same leaf-first order as an independent SQLite recursive query, preserves ordering for cycles and shared dependencies, and processes cancellation during a long walk. Its memory estimate now samples at most 64 projects at all tested graph sizes. The previous implementation sampled 127 projects from a graph of 127. These working-tree changes postdate the current release candidate. [Planner and roster tests](🗑️generated/routes/resident-planner-limits-verified.log)

The first planner trace against the frozen successor timed out during graph-service startup, before it measured the warm query. Its isolated workspace lacked 31 files present in the previously verified fixture. A second run is queued with the verified fixture roster. Files within the frozen source are always read from that source. [First trace](🗑️generated/physical-graph-4068-planner-trace.log)

## Evidence for faster release builds

Two consecutive macOS releases produced 34 registry libraries with the same Cargo output filenames. Cargo marked all 34 non-fresh. I compared both physical files for every pair. Twenty-six were byte-identical, totaling 20,459,320 bytes per release. Eight differed even though their filenames and lengths matched. The result identifies a concrete opportunity for reuse and a correctness constraint. Record the unit’s complete compiler inputs, generated-source digests, target and observed cache disposition alongside the artifact digest. Same-name substitution would have reused eight different artifacts. Cargo’s freshness flag alone cannot tell whether a local compiler ran or a remote cache supplied the result. [Release unit comparison](🗑️generated/routes/4068-registered-unit-reuse.json)

The standard workspace cleanup found no reclaimable units. I verified and compressed 22 idle historical test executables, then stopped when physical free space showed little change. Many had already been compressed by the filesystem. The archival check now compares allocated disk blocks before replacing an original. Each published archive was reopened and verified against its original digest. [Cleanup output](🗑️generated/routes/workspace-clean-under-release.log) · [Archive receipts](🗑️generated/routes/private-link-archives-for-4068.jsonl)

## Earlier checkpoints

6 December 2026, 11:34 CET

## Verified

The standard workspace router now serves help for 21 commands directly from Rust. All 42 English and German pages matched the maintained workspace renderer byte for byte. Four negative cases confirmed that the generated lookup declined unowned commands and unsupported languages. The neutral entrypoint suite passed both tests and all 377 assertions. The current CLI library and binary entry point passed an ARM64 Linux compiler check. Running the new public executable and measuring its startup are still pending.

The macOS producer compiled the formerly missing Print dependency from its declared manifest and recorded 444 compiler artifacts. Windows cross-compilation reached 294 artifacts. Linux cross-compilation is advancing on the same frozen source. These counts include dependencies and cannot be converted to a completion percentage. This release predates the newest workspace help and cancellation changes.

## Problems and fixes

The workspace router mishandled a language option placed before a command. The dispatch fix and bilingual acceptance cases now cover it. A retired dependency cache interrupted an ARM64 check. The refreshed dependency frame passed on retry. One local fallback still refuses the handoff to managed Rust inside a sealed checkout. A remote worker accepted all 407 source units and entered compilation. The local handoff repair and final public result remain open.

Two historical Linux boot images were removed before I confirmed their archives. Both have been recovered byte for byte, including their original embedded schemas. Independent verification matched the original whole-image digests and sizes.

## People and host capacity

All four chat slots are occupied by coordination and three implementation workers. Earlier read-only audits used Terra agents. The host reported ten logical CPUs, one-minute load 11.07, 16 GiB RAM, 56% free on the operating system’s memory-pressure indicator, and 22.08 GB free on the workspace volume. Load includes waiting work and the memory-pressure percentage is not an unused-RAM count. The scheduler reported five running reservations and one ahead of the waiting compile. Capacity admission, linker peaks and the disk floor constrain additional heavy work. The fleet is doing remote compilation alongside the local release activity.

## Finish forecast

The next deliverable is the frozen macOS binary, followed by its public interface and startup results. Allow roughly one to three hours from this update for that checkpoint if compilation and linking continue without a fresh failure. This is a planning estimate. The next source containing native workspace help, the dashboard cancellation interaction, actual Windows execution and the remaining script-backed command inventory have independent acceptance work. There is no defensible end-to-end completion date yet. A cross-compiled Windows artifact alone cannot establish Windows runtime behavior.

## Highest-return changes for future agents

1. Generate dispatch, localized help and a machine-readable ownership inventory from the same command registry. Track every public route as native, delegated or unverified. Use the count and measured migration rate to forecast the remainder.
2. Make the release producer publish one immutable record containing the source digest, target, toolchain, dependency frame, artifact digest and test receipts. Let every worker and local fallback resume from that record. Reopen and hash archived evidence before cache reclamation.
3. Run affected package tests and neutral public-command fixtures first. Reuse matching results across workers. Reserve native platform execution for the behaviors that depend on that platform, including terminal input, process cancellation and checkout handoff.
4. Record queue delay, compilation, linking, startup and first interactive response separately. Measure median and tail latency on the same source and machine class. This distinguishes a slow command from a fast command waiting for a reservation.
5. Exercise the local fallback continuously with a sealed checkout, an unavailable peer and a resource limit. Give human and agent entry points the same job identity, cancellation operation and progress stream so either can resume supervision.

[Workspace page comparison](🗑️generated/routes/workspace-pages-qualified.json) · [Neutral tests](🗑️generated/routes/native-workspace-help-fixtures.log) · [ARM64 check](🗑️generated/routes/native-workspace-help-arm64.log) · [Linux archive verification](🗑️generated/routes/3295-guest-independent-restoration.json)

## Release and public-command checkpoint

The macOS release producer published the 41,592,912-byte executable for source 3295c7fcadc4. English and German public root help took 4.84 and 4.53 ms median across 13 launches per language. Public partial test planning and suite overlap passed. An independent planner acceptance run passed two of eleven cases. Nine compact workspaces fell back at the managed-source binding, and the Print fixture reported a missing physical capacity-ledger writer. The installed generation remains unchanged while these are investigated. [Startup measurements](🗑️generated/routes/3295c7fcadc4-public-startup.json) · [Planner run](🗑️generated/routes/3295-public-acceptance.log)

The 3295 Linux ARM64 build succeeded in 10m 18s. The same executable passed public checks in a Linux VM and in Ubuntu OCI, including fleet placement, output, MCP and graph requests. The separate Ubuntu installation attempt failed because the older probe omitted the canonical release receipt. The harness now accepts a genuine native Linux publication pair for the Ubuntu layer and keeps the independently observed musl binary for the outer Linux checks. Native production and installation of that pair are pending. Windows x64 cross-compilation succeeded in 16m 27s. The PE verifier matched 54,679,040 bytes and 295 named imports. The enrolled Windows machine still declined checkout execution. [Linux public run](🗑️generated/routes/3295c7fcadc4-linux-public-without-install.log) · [Windows build verification](🗑️generated/routes/3295c7fcadc4-windows-rebuild-verified.json) · [Windows execution attempt](🗑️generated/routes/3295c7fcadc4-windows-public-current.log)

The newer focused public binary served all 42 ordinary bilingual workspace help pages through Rust. The explicit root-script spelling previously started the script runtime and took 65.4 ms internally on one profiled run. Its successor served English and German directly in 1.3 and 1.2 ms on single profiled runs. Tests also reproduced an incorrect native response for a modified workspace router. The fix verifies the physical router and registry before serving compiled help. Both command spellings delegated correctly when either file changed. The synthetic checkout then refused the runtime handoff, so this verifies dispatch ownership only. [All public routes](🗑️generated/routes/focused-workspace-help-all.json) · [Modified-workspace results](🗑️generated/routes/workspace-public-help-boundaries.json)

Public signed cancellation on the focused binary stopped an executing fleet operation. The original and reattached subscribers received the same terminal result. The no-op cancellation median fell from 7,481 ms to 59.8 ms in five focused runs. Public release installation of this newer source remains pending.

The corrected independent planner fixture now passes all eleven cases. Its earlier reference binaries passed the wrong managed-workspace identity to the current checkout. Seventeen of eighteen separate interface checks passed. Guarded tool execution against the current workspace still delegates. The release remains available as a frozen candidate.

The public workspace matrix also found a broken nested build command. Both English and German `repo repo --help` previously exited 1. The new Rust path renders the existing build catalogue. Eight public checks compared root and tool help byte for byte for both workspace spellings and both languages. [Nested help verification](🗑️generated/routes/workspace-nested-build-result.log)

The graph source roster omitted the work-class schema read by graph inference. The new regression check finds every exported target-policy schema and verifies that the graph producer declares it. The check reproduced the missing input and passed after repair. Restoring the schema to the public fixture exposed a second regression. The current-plan reader retained the authenticated worker input, but its caller discarded it. The public command produced the correct 20,097-byte document through the slow path. The working tree now passes the selected slice into the existing Rust projector under the scheduled invocation. End-to-end verification of this repair is running. [Schema regression check](🗑️generated/routes/graph-work-schema-qualify.log) · [Public reproduction](🗑️generated/routes/3295-resident-inputs-work-schema.log)

## 12:46 CET checkpoint, 6 December

### Delivered and measured

The macOS compiler finished and produced a diagnostic executable. Publication correctly rejected its source snapshot after two diagnostic commands wrote four log files into it. The verifier found no changed source file. Removing those diagnostic records restored verification. Run records now go outside sealed source trees. The corrected release is queued for a fresh build and verification.

The workspace graph optimization reduced the measured median for the deep dependency case from 50.24 ms to 4.17 ms. A broader bilingual command on the diagnostic setup still took 4.52 seconds in English and 4.31 seconds in German and returned identical 20,097-byte projections. Fast interactive performance remains to be demonstrated on the shipping binary.

Cargo metadata discovered 747 workspace packages, 886 targets and 123 integration-test targets in one batch. Target selection now recognizes nested tests and excludes hidden source files. Two real packages declare the same test target name. The test runner now associates results with package and executable identity and can retry unresolved packages separately. The focused suite passed 11 tests with 55 assertions, including schema validation and comparison with a Python implementation. A real two-package Cargo run is awaiting disk admission. This command still has a TypeScript owner.

A real Bun-held capacity reservation and native Rust observation coexisted in an isolated shared ledger. On the default host the German command reached native admission and reported the wait in German. Cancellation returned 130 and removed its waiter. The default-host positive path is still being checked.

### Resources and sequence

All four chat execution slots are assigned. Three Sol workers cover release publication, shared capacity and native platform verification. Terra agents supplied earlier read-only audits. At the latest sample the load average was 7.82, and the filesystem had 15.57 GiB available against a 17.5 GiB floor for the queued Cargo tests. Compaction already recovered 625,999,872 bytes. Host memory headroom fluctuated below several queued reservations. An unadmitted Linux guest was withdrawn so that it can resume from its verified seed after macOS admission. Additional compiler processes would increase that contention.

### What will finish next

The next deliverable is a verified, published macOS release, followed by public command timings and tests against its exact digest. Ubuntu native GNU installation and Windows-host execution are separate acceptance steps. The earlier Linux musl binary ran disconnected and under OCI. Windows cross-compilation is verified, while an enrolled Windows host remains unavailable. There is no defensible calendar ETA for end-to-end acceptance while disk admission and Windows execution are outstanding. A queued build has already waited over eight minutes, which is queue time alone.

### Development speed priorities

1. Give each build a sealed, read-only input directory and a separate writable output directory. Validate both at admission, before paying the compiler cost.
2. Share one Cargo-derived target inventory per source digest across CLI, dashboard and agents. Key results by package, target and executable so parallel tests cannot borrow another package’s pass.
3. Expose the specific reservation, available headroom, waiting time and limiting resource in every queued task. Schedule work that fits during long waits while preserving a bounded wait for larger jobs.
4. Record cold startup, first dashboard frame, warm command latency and cancellation latency for each published digest. Budget end-to-end timings separately from component benchmarks.
5. Reuse published binaries across native-host acceptance jobs and record the binary digest in every result. Keep native Windows, native GNU Linux and cross-compilation visible as distinct outcomes.

**12:49 CET update.** The corrected macOS producer has been admitted with seven build jobs and 3,434 MB. Ubuntu was requeued after that admission. The target-selection suite now passes 12 tests and 60 assertions, including the public command handler retrying both unresolved packages and reporting the failure. The physical Cargo run still awaits disk admission.

## 12:59 CET release and native execution

The registered macOS build captured source digest `af79bc6be5d439f16c6aac603d709d06f55094eef9c9fbdc628b9c2e9b046bde`. The independent source check found the 127 required files and all nine intended removals. Cargo is compiling that snapshot. It includes the 12-test target selection and collision changes. Subsequent live work adds a Rust handler for explicit `test-rust --no-merge` requests. It uses the registered Cargo metadata and execution commands, validates exact test names under the matching harness, isolates identically named targets by package, and relays cancellation. The Rust build and tests of this newer handler are pending. Concurrent merged requests still use the existing scheduler implementation.

The public test-file handoff passed its real Rust CLI law under Cargo (one test passed, 97 unrelated tests filtered). The older diagnostic executable also reached its actual Cargo continuation and both worker processes exited on user-equivalent SIGINT with status 130 during disk admission. Cancellation during active harness execution remains outstanding.

The fleet showed a working Windows worker and a ready Linux worker. Actual named dispatch on the newer executable reported no ready checkout for those workers. On another Mac, dispatch reached the content store, received HTTP 503 and, on retry, found no scheduler registration. Worker heartbeats alone cannot qualify platform execution. Current headroom is 15.20 GiB against a 17.5 GiB prototype floor. Comparison of two ended Linux input views found 169,952 identical entries and one changed configuration. A verified archive of the superseded view is in progress. No reclaimed space from that view has been counted.

### Build-cache evidence at 13:06 CET

The last two macOS builds reported 29 identical full local cache keys among unambiguously paired compiler units in the current journals. The new build missed 28 of those keys. That identifies a concrete development-speed opportunity even before changing any fingerprint algorithm. Retain the most recent verified release's reusable units while a successor is compiling, record which keys retention displaced, and measure local hits and elapsed build time on the next unchanged-unit build. The miss journal cannot establish why an individual key was absent. [Paired unit evidence](🗑️generated/routes/af79-cache-key-comparison.json)

At 13:06 CET the portable test-output regression went from two failing cases to all 12 tests passing with 61 assertions. It exercises an executable with a Unicode name, a hyphen, an uppercase Windows extension and a source path containing spaces. A failure stays attached to its exact test even when a later line claims a pass. The TypeScript and Python implementations agree on all vectors, and Ajv accepts the updated schema. [Focused suite](🗑️generated/routes/test-rust-portable-harness-green.log)

### Verified disk recovery at 13:10 CET

The old Linux guest source view and the ended source-retry view now have independently verified archives. The verifier checked 313,608 and 29 directory entries respectively, including regular-file bytes, symlink targets and permissions. The current guest seed and its newer source view were retained. Compaction returned 1,264,586,752 allocated bytes to the host. The mounted volume UUID, backing-file identity and three witness checksums matched after remounting. The Rust comparison suite now resolves its Cargo reference through the registered Rustup tool and passes 12 tests with 63 assertions. [Disk receipt](🗑️generated/routes/af79-archived-input-proof-compaction.log) · [Test receipt](🗑️generated/routes/test-rust-registered-oracle-green.log)

### Native Rust execution and isolation at 13:22 CET

The pinned Rust compiler built the actual target-selection and streaming result modules. All three Rust laws passed, including chunk boundaries through Unicode, fixture comparisons across package/library/integration selections, and more than 64 MiB of output before a verdict. The runner reads one ordered OS pipe and retains only the bounded current line and results for the requested tests. Metadata decoding now projects only Cargo fields needed for selection. The physical CLI build-script executable from the sealed release successfully generated a live public dispatch entry for the new Rust handler. Whole-binary linkage and public execution of that handler remain pending. [Native test run](🗑️generated/routes/native-test-rust-typed-laws.log)

A failing two-client test reproduced the shared scheduler accepting test runs with different declared runtime environment values into one merge group. The merge key now includes those values. Missing or malformed declarations disable merging. The focused suite passed 13 tests and 69 assertions, including an independent Python comparison. Nine scheduler contract tests passed with 138 assertions. [Merge-group tests](🗑️generated/routes/test-rust-merge-environment-green.log) · [Scheduler contract](🗑️generated/routes/test-rust-scheduler-fingerprint-contract.log)

Host disk admission recovered and the public Cargo probes advanced to memory admission. Current free disk is 22.72 GiB. The previous compiled headless dashboard passed 126 tests with one ignored. The current source also exposes the configured Stop key in focused Pending and Running tasks. Its new Rust behavior test and default-host verification are tracked separately. [Dashboard task control](dashboard-task-stop-discoverability.md)

## Published macOS release at 13:27 CET

The producer exited 0. The published source receipt identifies af79 and the 41,963,152-byte binary with SHA-256 `072b7210fab003e78b688223e8d06bf89dffb522d6696770ea38be232de675f0`. English and German workspace help passed all 52 invocations, covering 48 distinct command/language pairs. Each matched the sealed registry byte for byte and emitted the native handler profile event. [Help results](🗑️generated/routes/af79-public-workspace-language.log)

Cold process launches under the current host load, with filesystem caches warm, measured as follows. Each row uses 13 timed samples per binary after the first invocation. Values are milliseconds.

| Command | af79 median | af79 p95 | Previous median |
|---|---:|---:|---:|
| `en --version` | 7.77 | 15.96 | 6.70 |
| `en --help` | 5.94 | 8.39 | 6.07 |
| `en absent-command` | 7.98 | 15.97 | 8.66 |
| `en implicit-help` | 6.81 | 8.37 | 7.53 |
| `de --version` | 7.20 | 9.55 | 6.81 |
| `de --help` | 6.51 | 9.13 | 6.26 |
| `de absent-command` | 6.35 | 7.66 | 7.04 |
| `de implicit-help` | 6.02 | 7.24 | 6.83 |

[Raw samples and both binary identities](🗑️generated/routes/af79-public-startup.json)

The 4068 diagnostic public launcher also completed the named Cargo library test with an actual test pass and an exit-zero JSON result. Its total duration was about 52 minutes, dominated by provisioning and admission. The separate native test-rust handler was authored after af79 and is still in integration. [Physical public test receipt](🗑️generated/routes/test-rust-4068-public-target.jsonl)

## 13:35 CET · Release qualification and development throughput

The macOS candidate passed 16 of 18 public acceptance checks and all 52 bilingual workspace-help invocations. Its retained comparison exposed two concrete issues. The affected-build check cannot resolve Vite from the sealed implementation. The guarded Bun fixture passes via fallback because native classification misses the managed neutral dependency directory. Both need a correction and a fresh candidate. English automatic test-file execution on the separate 4068 diagnostic passed all seven tests. German execution and cancellation of a live harness are being tested separately.

The full CLI test build stopped at 20,015 active source lines against a 20,000 limit. Cargo selection and streamed test evidence now belong to the existing test-runner library. The CLI owns process launch, cancellation and presentation. The standalone planner passed three Rust laws before the move, and the neutral suite passed 13 tests with 69 assertions. Registered tests and a fresh executable are running against the extracted source. An earlier diagnostic compiled the CLI library but the platform linker could not read LLVM 22 bitcode. The replacement build requests Rust thin LTO. The default merged test path still needs native integration.

All four available chat slots are occupied. The latest scheduler sample showed two running jobs, five requests ahead of the diagnostic compiler, 7,247 MB available memory and a 2,048 MB operating-system reserve. Admission changes as jobs finish. Extra compilers would compete with the waiting 6,656 MB native Linux job. Fleet Linux dispatch returned HTTP 503 from content storage. Windows advertised a working node with a diverged checkout. Native Windows execution remains unverified.

Allow roughly one to three hours for the next local integration checkpoint, based on the previous 52-minute public test cycle and the present queue. This is a planning estimate, conditional on acquiring memory and successful linking. An end-to-end finish date needs a successful merged Rust test run, a fresh release pass, measurements of dashboard interaction, and reproducible native platform results.

### Development speed priorities

1. Pin the preceding verified release and in-flight dependency closures until all consuming builds finish. Record per-key eviction reasons. Across two releases, 28 of 29 matching cache keys missed. The comparison establishes the opportunity, while the eviction records would establish the cause.
2. Provide a supported affected-unit command that builds the smallest coherent Rust closure using the release toolchain and linker settings. It should report source budgets, generator inputs and missing artifacts before the expensive build begins. This would replace the custom diagnostic reconstruction used here.
3. Use the same neutral cases for planner implementations, headless dashboard behavior and scheduler outcomes. Run those first, then reserve full release and native-machine tests for behaviors that need a real process or OS.
4. Include ready checkout, content-store access and scheduler registration in fleet readiness. Record elapsed queue, preparation, compile and harness time separately so an agent can choose a working executor and estimate a checkpoint from comparable runs.

## 13:40 CET · Rust merge planning

The native test-runner library now constructs Cargo arguments from the same neutral vectors used by the TypeScript implementation. It preserves filter order, deduplicates identical filters, and requests Cargo artifact identities when two packages share a harness name. The public native direct handler now uses that planner. The library also produces canonical merge-group material from Cargo flags and declared runtime inputs. Five compiled Rust tests passed in 0.14 seconds, including environment isolation and a streamed diagnostic larger than 65 MiB. [Rust law results](🗑️generated/routes/extracted-planner-environment.log)

The native test-runner library compiled against the retained macOS release dependency closure. Merged-ticket execution through the public command is still under development. A separate registered two-package Cargo integration run stopped before launching Cargo because its sealed process-routing import was absent. [Registered run diagnostic](🗑️generated/routes/registered-retirement-harness.stderr)
