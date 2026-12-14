# GIS runtime verification resumed

At 05:12 UTC the live TypeScript dependency manifest opened successfully and reported version 5.9.3. Managed Bun returned 1.4.2. The earlier recovery and test jobs were terminal, with no signed Studio, native publication, or named package verdict.

Managed run `20261213T051312648Z-53652-xocrxq` held source digest `5bbff0948c1a93fb88183108cd71e2618e3f19af8b1f285c61a1e0f243602b6c`, passed the recovered dependency and Bun probes, and admitted the signed supervisor with one job and 1536 MiB. Hub Cargo planning reached source admission. A separate local comparison found all 922 scoped GIS and MCP inference job source files byte-identical to the retained cut. The replica is converged. The fleet still had no verified ready worker.

Named package tests and managed native publication verification were started separately. This checkpoint records launch and source admission only.

## Managed cache retry

The first recovered Hub build passed the prior 543-artifact stop and completed at least 555 compiler artifacts. Successive wrappers spent substantial time before starting Rust, and the fleet status reader reported that the signed fleet cache could not be reached. The local scheduler and per-unit compiler admission were still functioning.

I independently retained the same source cut, cancelled only the task-owned first supervisor, and submitted replacement run `20261213T052354098Z-81797-lefktj` with `SEMIO_UNIT_CACHE_REMOTE=off`. This setting preserves the local unit cache and per-unit admission. The replacement re-held the exact cut before the temporary holder was released. The previously queued named TypeScript and native MCP warm jobs were admitted after the original grant was released. The signed replacement is waiting for its own regular capacity grant.

## Fleet fallback and active verification

Fleet test-file request `20261213T052858487Z-95648-xb1kpa` refused dispatch because there was no cut. Native fallback remains selected. Native recovery `20261213T051425743Z-55216-wvin04` began the owned MCP Cargo publication and has continued admitting compiler growth. Observer `20261213T051403218Z-55038-d4ttoa` waits to run the disposable smoke after current publication. Earlier output from the stale gateway still shows the known map-pin rejection, so it supplies no current verification.

The named TypeScript CLI run admitted its project-graph slice and is scanning source inventory. The signed replacement remains attached in the capacity queue. No live signed or native browser verdict has yet been reported.

## Coordinator restart check

This host is `g1-m07`, and `/Volumes/semio-store/v1/origins/g1-m07/supervisor-restart.json` still carries requester `heal-g1-m06`, sequence `1797136760` and a request timestamp of 04:39:20 UTC on December 13. Daemon PID `57578` started at 23:29:51 UTC on December 12 and remains the heartbeat owner. Its live attestation and installed gate identify native digest `5b809c526004…`. A new coordinator publication at 05:30 UTC identifies native digest `1bebf2ea050b…`. The installed boot gate only attempts store acquisition when its native executable is missing, so restarting the current PID alone has no verified upgrade path here.

The named tests, graph builder, native staging and signed queue are independent process trees. They remain active. I deferred daemon changes while these runs rely on shared infrastructure. The daemon audit found no local `result-sv.md` from which to verify the staged upgrade sequence.

## Signed retry admitted

The named TypeScript graph slice sealed and identified three stale targets. Its existing run is queued for a 3099 MiB execution grant. When the graph builder released its grant, the signed retry admitted 1536 MiB and launched Hub through `supervisor-1797140388413-27187-hub.log`. It reached 555 Cargo artifacts by 05:42:15 UTC. The queue admitted growth for `semio_framework_kernel` to finish and publish its result. At 05:44:31 UTC, the next Rust wrapper logged a 60-second `slot-wait` for broker headroom on `semio_framework_onboarding`; its native compiler had not started. The wrapper inherited the explicit fleet-cache disable setting. This directly identifies the resumed build's subsequent wait as compiler admission.

The supported native fleet updater accepts a canary-admitted worktree source digest and looks for a matching sealed snapshot or configured local build. The new standalone fleet publication has no source digest, and this host has no configured native builder. The available `repo replica run --handover` command transfers the lock but does not install a new native binary. No live workspace or daemon mutation was issued by this check.

## Progress after graph sealing

The retained Hub build reached 656 compiler artifacts at 06:02:48 UTC. Its managed wrapper continued admitting and running Rust units after the diagnosed headroom waits. Native MCP Cargo in the prototype lane also made fresh outputs for 22 distinct crates in a ten-minute observation ending at 06:00:53 UTC. The separate current-publication observer remains active. A fresh fleet read still had zero ready and zero idle workers, so local verification continues.

The named TypeScript CLI already uses `--parallel=1`. Its graph plan is valid and reports the three test targets pending on a 3099 MiB execution grant. There are no test verdicts from that run yet.

## Native publication grant resequenced

The native `cranelift_codegen` growth request of 1148 MiB reached approximately 891 seconds and restarted, then reached 870 seconds and restarted again. It was still the same required Cranelift unit. At 06:11:52 UTC the managed MCP prototype lane `qf3ff80` had 25 distinct crates with fresh `.rlib` writes over ten minutes. To release native staging reservations for the named TypeScript and signed Hub runs, I cancelled only task-owned warming run `20261213T051425743Z-55216-wvin04`. It completed cancellation with exit 130. The disposable probe and Cargo PIDs are gone, and the compiled lane remains. The application-owned MCP executable and other jobs were left running. Independent current-publication observer `20261213T051403218Z-55038-d4ttoa` is still active. The native publication result is pending.

## Named tests admitted after serialization

After native staging released its grants, the named test still could not admit alongside the signed Hub. Current exact-capture Hub run `20261213T052354098Z-81797-lefktj` had produced 709 compiler artifacts. Independent holder `20261213T061504187Z-91615-nqb3bv` verified and continues holding the identical source digest. I then gracefully ended the task-owned signed run with exit 130, preserving its log and build artifacts. The named CLI advanced from the 512 MiB planning reservation to a single execution job admitted at 2868 MiB after a 2126-second execution wait. Dependency generation verified and target execution started. The signed launch remains pending on the independently retained cut.

The native publication retry can use `CARGO_BUILD_JOBS=1` through the same managed recovery route. `openCargoJobPoolV1` applies the configured limit before it removes the Cargo variable from its child environment and suppresses adaptive jobserver expansion when limited. The publication observer remains live.

## Replica backlog and preserved work

A fresh `repo replica status` showed daemon `57578` live and synchronization enabled on `g1-m07`, alongside 737031 incoming paths behind the disk apply guard. Coordinator attestation later showed 737114 incoming. The local `converged` marker and the byte-identical GIS source comparison cover a narrower observation and cannot establish full replica convergence. The local status reported 219 existing preserved entries in `.cache/f/lost`.

Current daemon source checks free space against aggregate queued put bytes plus reserve. The status reporter drops the computed byte total from its disk verdict and its per-origin lag counts describe journal cursors, so the status cannot establish the required space or attribute the backlog. At 06:25 UTC the host had 27.10 GiB available and the local cache ledger indicated 3.80 GiB of idle-only reclaimable Rust image space. A clean stop saves the replica and can stop managed sidecars. It is not shown to clear the aggregate guard or install the standalone coordinator publication. No daemon restart, forced adopt, cache eviction, Git mutation or lost-file deletion was performed.

## Named TypeScript progress and refreshed fleet check

Managed CLI `20261213T051825818Z-66937-h0bny6` passed 13 tests in `@semio-tech/gis-gisterrain:test:prototype` and eight tests in `@semio-tech/gis-js:test:prototype`. The Terrain document contract matched six native snapshots and three committed diffs, and checked independent owner and child rejection vectors. The framework Editor and OS node-graph WASM prerequisites finished. The Map target still waits on further planned prerequisites.

Fleet cache status at 06:50 UTC returned a live `g1-server` report and cache counters. The workers view still had zero ready and zero idle workers, and a fresh targeted dispatch to `g1-server` failed with `no cut` in run `20261213T065036599Z-24555-2ltew7`. Signed offload remains unavailable for this source cut. Native tool execution remains the active route.

## Named TypeScript terminal results

CLI `20261213T051825818Z-66937-h0bny6` exited 0 after all 22 tasks. The three requested targets passed 30 tests in total: Terrain 13, shared GIS 8 and Map 9. The Map tests include independent SQLite probes, canonical foreign JSON, independent JSON Patch and Transport admission. The repository reported changes to eight of 185609 used live-tree files during execution, with generated Terrain `dist` as its first example. The verdict applies to the captured test snapshot.

A fresh independent comparison in `20261213T070507268Z-32783-32l5je` checked all 1423 authored Rust, TypeScript and JSON files in the GIS plugin and OS MCP scopes against the retained signed source. It found zero changed, added or removed files. Native managed retry `20261213T070430535Z-32357-1m9wwa` entered the original publication route, this time with one Cargo job. The observer remains attached for a current receipt and disposable smoke. The retained signed source holder remains active.

## Coordinator restart applied

After the named tests finished, run `20261213T070951635Z-36331-fhvwg8` matched coordinator sequence `1797136760` to live local daemon PID `57578` and sent one graceful `SIGTERM`. It did not adopt a replacement worktree. Run `20261213T071005870Z-36487-a0xt2j` verified new PID `36523`, start time `1797145809358` and two advancing fresh heartbeats. The signed source holder, capped MCP warm and independent observer remained live. The managed MCP compiler subsequently received growth for `semio_os_spr`.

The first post-start coordinator attestation at 07:10:35 UTC still reports native digest `5b809c526004…`, `disk-short` and 758430 incoming entries, with zero apply samples. The restart completed and the aggregate disk guard recurred. The newer standalone publication has not been installed through a supported source admission. No forced adopt, cache eviction or lost-file deletion was used.

## Current native compilation evidence

At 07:55:40 UTC, the native prototype lane had Rust libraries for 69 distinct crates written over ten minutes. The lane is shared, so the count describes on-disk activity. The current native retry specifically reported managed admission for Store engine units, followed by a growth request for Store replay. Neither the Cranelift output nor the current publication receipt had been observed. The active native retry and independent observer are still attached. A second post-restart source comparison, `20261213T074824838Z-57540-zqmic9`, again found all 1423 authored GIS and MCP files byte-identical to the independently pinned signed source.

## Native direct continuation

Single-job managed warming run `20261213T070430535Z-32357-1m9wwa` reached plugin reactor and tool-machine units. At 09:04:37 UTC its recovery watcher returned 124 at its two-hour deadline. Its owned Cargo PID and MCP lease were gone before restart. The diagnostic catalog still described the stale process at that point.

The continuation uses the same canonical managed probe and single Cargo job, with `--wait-fresh` on a new disposable directory beneath the ticket. Run `20261213T090532803Z-99424-ag5x6v` is active. The direct probe has no outer two-hour watcher deadline, and the separate current-publication and smoke observer remains active. The exact signed source cut stays independently held.

The two Rust assertions route through the GIS Map editor law crate `semio-s-artifact-gis-gismap-gis2d-unit-tests`. Repo dry-run recognized that root as a Cargo library test target. The authored feature/panel files are included by the root and are not directly runnable by file; use the exact test paths or the law root.

Direct Cargo resumed in prototype lane `qf3ff80` at `semio_plugin_tool_machine`, the incomplete unit when the earlier watcher timed out. It subsequently advanced to `semio_plugin_plugin_program`. The direct retry skipped a repeat of the long Store sequence. The current native receipt and smoke verdict remain pending.

## Cranelift completed

In the direct continuation, Cranelift initially needed 1148 MiB and was short by 599 MiB. `repo service host status --json` run `20261213T091747566Z-7094-nt96es` showed the idle host graph service with zero queued or in-flight requests. I stopped that idle service with the documented draining command in run `20261213T091754972Z-7193-gmft3s`. The application build kept its own native staging lease and the retained signed source holder stayed live.

The native log then admitted the Cranelift 1148 MiB request, and the managed prototype lane `qf3ff80` gained both `libcranelift_codegen-aeeddec688c23b69.rlib` and its `.rmeta` partner. The path was empty for that crate in the earlier observation. Cargo continued to other plugin units. No current MCP publication receipt or smoke verdict had been emitted at this checkpoint.

## Wasmtime and WASI completed

In prototype lane `qf3ff80`, run `20261213T102003617Z-41294-8wgwz8` observed fresh Wasmtime `.rlib` and `.rmeta` artifacts. Run `20261213T104527882Z-55525-ctnh8j` then observed fresh Wasmtime WASI and Semio plugin interpreter `.rlib` files, written at 10:39:47 and 10:42:52 UTC. Direct managed Cargo moved into the plugin host engine. The native MCP binary and current publication receipt remained pending at that observation.

## MCP runtime memory and signed relaunch

The direct native build compiled the MCP foundation, wire, schema, catalog and port families and advanced past plugin registration and Hub pairing into the inference Hub. At approximately 12:57 UTC, the `semio_os_mcp_plugin_runtime` unit requested 3763 MiB more memory. Its gate reported only 1151 MiB spare and a maximum reachable 2541 MiB after draining our runs. Matching compiler telemetry recorded approximately 3550 MiB peak in a previous prototype build, and the broker adds headroom. The managed policy identifies this unit for `split-families`.

The live Cargo, unit-wrapper, and scheduler environment all identified `542az0ihtvzoGMvRNbRFNg`, the 320 MiB MCP interactive-service grant. The process separately held the 1630 MiB exclusive staging grant `m9CZAm46bA9iDGrfNpSWvw`. MCP staging changes the process environment, but the Cargo invocation rereads its original capacity frame, which overlays the service grant. The grant binding needs correction before assessing the crate's remaining true resource requirement.

Run `20261213T090532803Z-99424-ag5x6v` was gracefully stopped at this unreachable wait with exit 130 before its unit started Rust. The owned MCP lease released, `qf3ff80` artifacts remained, and the independent current-publication observer remains attached. The installed application process was untouched.

A fresh scope check in `20261213T125847451Z-27011-1mcacw` confirmed the pinned signed cut still matches all 1423 authored GIS and MCP files. Exact signed successor `20261213T125855046Z-27113-8cp9yd` re-held the digest, entered regular 1536 MiB admission and launched Hub through `supervisor-1797166769387-28470-hub.log`. It reached 660 Cargo artifacts by 13:02:28 UTC. The fleet still had zero ready workers, and valid Rust law dispatch `20261213T112654244Z-78387-j3lxqg` refused. The cause and contract proposal are recorded in [fleet-cut-attestation-contract-proposal.md](fleet-cut-attestation-contract-proposal.md).

## Capacity binding and attestation regressions

The MCP staging regression reproduced the incorrect resident grant in `20261213T130305432Z-37210-gq0044`. The fix scopes the admitted stage as the active invocation capacity frame for descendant projection and restores the original frame after completion or failure. Isolated managed Bun run `20261213T130636728Z-39681-1kete9` passed all four capacity tests and 16 assertions. See [MCP stage capacity frame fix](mcp-stage-capacity-frame-fix.md).

The shared attestation schema and TypeScript type now describe the current Rust publisher's optional nonnegative `publishCode`. The closed schema still rejects the old standalone `capabilities` field. The in-repository validator and Ajv agreed on eight shared fixtures. The normal focused test-file route automatically promoted the implementation entry and runtime snapshots before encountering a separate missing delete-ledger export. No manual promotion was invoked. See [publish-code contract validation](publish-code-contract-validation.md).

The resumed Hub recovered the prior 709-artifact checkpoint within four minutes and advanced past it. At 13:10:25 UTC it recorded 723 compiler artifacts. The independently held duplicate signed source lease was released after the successor confirmed custody of the same cut. The Hub's own source lease remains active. Native publication remains paused pending the verified normal route and available capacity.

## Signed release unit and native retry

The signed Hub advanced to 724 artifacts. Its waiting `semio_plugin_actor_input_wire` is release, opt-level 3, LTO off and one codegen unit. Three matching compiler telemetry peaks were about 4.9 GiB, and the broker forecast about 5890 MiB and sought 4354 MiB beyond the signed reservation. The registered private Hub route requires the release profile and has no prototype switch. I retained the same source independently in `20261213T131635040Z-47334-1cf40w` and gracefully stopped the task-owned stalled supervisor with exit 130. Its log and managed artifacts remain.

The release package policy has an established mechanism for targeted codegen-unit settings. Its actor-wire override is under test. Native publication is retrying on the normal canonical route with the staging grant-binding fix. The independent current-publication and smoke observer remains attached. The attestation and delete-ledger regressions, and the separate absent restart-directive producer, have their own linked ticket reports. The latter was not replaced with a protocol adapter.

## Release profile regression and native rebind trial

The actor input wire release package now requests eight codegen units through the existing authored profile schema. Managed focused run `20261213T131639275Z-47412-h3g8tg` was red before the override. Run `20261213T131748499Z-48213-0aozna` passed four tests and 129 assertions, including the native release projection, unchanged prototype and WASM cases, an independent TOML oracle and tamper refusal. A fresh signed Hub still needs to demonstrate the effective compiler arguments and memory behavior on the new source cut.

The corrected canonical native probe started in `20261213T131655987Z-47605-i12tg2`, using a fresh disposable directory and one job. Its root service and native command were admitted at 320 and 2048 MiB respectively. The live Cargo grant identity is the next required witness. The MCP observer remains independent.

## Fresh signed source and actual native grant

Full profile verification passed 24 cases and 1159 assertions in `20261213T131828271Z-48699-jye9uw`. Fresh signed run `20261213T132521620Z-52708-o2ztyg` sealed `d405cb8fa20eefa12fd01ad43df9449b11ecbad27bbd2457d2b5352fcb01e154` with 178,344 regular files, 323 links and 1,829,809,693 bytes. Cargo compiler artifacts refer to the sealed checkout under `/Users/ueli/.lv/o/3f08/c/d405cb8fa20e`. I released the task-owned duplicate old source keeper after confirming the distinct sealed successor. The signed compiler and acceptance checks continue on that immutable source.

The canonical native retry confirmed that the live Cargo unit-cache wrapper received the admitted command stage grant. Its former service-floor binding is fixed. Before any runtime compiler started, the monolithic unit still needed 3048 MiB beyond the grant and the host could supply only 2025 MiB. The task-owned retry stopped with exit 130. The installed bridge, independently running current-publication observer, and reusable native objects were preserved. The new crate boundary moves the already independent compiled-component family and its tests out of that unit. Workspace edits began after the signed source was sealed.

Source comparison `20261213T133142593Z-57270-qcjzos` found all 920 authored GIS Rust, TypeScript and JSON files byte-identical across the live tree, the fresh signed cut and the prior signed cut. The earlier cut's 503 MCP files show exactly the four grant/staging edits and the new capacity fixture in the fresh signed cut. The later native runtime extraction is a separate build input. An independent fleet worker query returned zero ready workers, one working, fifteen silent, two offline and one absent at 13:34 UTC. The native fallback remains in use. The observer process was independently confirmed alive, and the named-Rust result audit found no usable current result.

## Next signed release unit and native crate boundary

The fresh Hub reached 724 artifacts. Before it could test the wire override, Cargo needed to admit the distinct actor input decoder, still release with one codegen unit. Its forecast was 5729 MiB against a 1536 MiB grant. The 4193 MiB growth request remained unserviceable in live 30- and 60-second samples, during which no decoder compiler started. I gracefully stopped the owned supervisor with exit 130. The effective wire override and signed browser sequence still require execution.

The native extraction's first regression now passes 28 structural and TOML assertions. Managed `repo limits --strict --json` found no manifest or lock mismatch. It still reports the historical 3726 MiB limit violation for the remainder. The official source estimator reports 3075 lines after extraction versus 3698 in the comparable 3,722,055,880-byte telemetry row, so normal forecast policy still includes that row. The next seam under implementation is the pure frame/effect/fault projection, leaving actor ownership and dispatch in the runtime. No telemetry or capacity policy was changed.

Focused Map Rust verification started via registered exact-path run `20261213T133742936Z-61853-9qdp0w`. The two filters map to `features_tests::move_imported_polygon_groups_exterior_and_holes_for_undo_redo` and `panels_tests::inspection::selected_position_details_project_exact_payload_and_localized_labels` in the same companion test library.

The first exact-Rust invocation found an incorrect relative workspace pointer in the new compiled-components manifest. The nine-parent pointer now resolves to the repository root. Retry `20261213T133945627Z-62890-87weom` selected both exact tests in the companion library. It waited while the managed disk reclaimer ran, then received a one-job, 2329 MiB cargo grant and began consistent-source capture.

The signed decoder policy regression went red in `20261213T133734548Z-61774-m0h44q` and green in `20261213T133800428Z-62028-t7nk48` with 25 cases and 1195 assertions. The persisted signed Cargo plan confirmed three further host-release library units with eligible one-codegen-unit peaks over 6 GiB for the stdio SEMIO graph, BREP and model members. Their cross-platform policy regressions went red in `20261213T134249087Z-67468-7jnxma`, then green in `20261213T134305999Z-67784-vopike` with 26 tests and 1303 assertions. Four other high historical peaks differed too much in source size for trusted prediction. I stopped pre-compilation supervisor `20261213T134048836Z-63432-uxtv2u` with exit 130 once the verified extra selectors were identified, so the next capture can include the tested set together. Details are in [the release observation](hub-input-wire-live-observation.md).

## Consolidated signed run, named test routing and bounded admission

Consolidated signed run `20261213T134423014Z-68641-i5c324` sealed `b08a58899722b12729020eb5723524485c6467bb7577acf91dde15937e2a837b`. Its live Cargo command received release codegen units 8 for both actor input packages and all three stdio member packages. Cargo used that pinned source and lane `q23236d`. At only 13 artifacts, several small units including unicode-ident, proc-macro2 and quote each spent roughly 60 seconds in the preview, then received their ordinary incremental grant immediately. The sealed unit wrapper was on generation `17de43ed9ef1d213` and did not contain the new preview flag. I retained the cut in `20261213T135727743Z-94864-ugy69r` and gracefully stopped the owned supervisor with exit 130. The exact immutable input and lane remain available for retry.

The growth preview now identifies a parent booking that needs to grow. The preview remains read-only. The wrapper enters the existing real broker admission without bearing the compile slot, which preserves the queue and capacity guard. Ordinary headroom waits remain bounded at 60 seconds. A language-neutral fixture and independent Ajv agreement were red before the change in `20261213T135443064Z-88302-kg1zsw`. A live broker producer test was red in `20261213T135539019Z-90409-sy3rsz`. Combined actual Unix broker, growth, headroom, wedge and overhead verification passed 43 tests and 1053 assertions in `20261213T135639566Z-92916-3cvs8f`. The final cross-platform socket adapter rerun passed in `20261213T135716698Z-94373-cbzkt5`.

The exact Rust retry reached the registered test runner but its nested cargo selected the versioned seed launcher and routed to a native-only command refusal. Scoped launcher selection now requires a native binary for the nested test route, while legitimate bootstrap callers preserve their existing behavior. The machine selector now finds `/Users/ueli/.local/bin/repo`. Red and green evidence is in [the exact test launcher report](test-rust-native-launcher-routing.md). Registered `--no-merge` attempt `20261213T134808486Z-72294-yvuouv` reached the native discovery route and exhausted the 300-second light metadata admission bound without compiling. Both exact tests still need actual harness evidence.

The incoming canonical native warm remains `20261213T134752538Z-71834-8pmd3x`. Its first stdio initialization was on the old catalog, which had zero GIS candidates. The fresh MCP stage needs 2048 MiB and was queued behind signed work. The native runtime now measures 2795 active source lines versus 3698 in the prior observation, outside the registered 25 percent forecast tolerance. Its independent projection oracle passed `20261213T134720567Z-71440-573h1p`. The separate current-publication and real smoke observer remains attached.

The signed shell now asserts the exact authored Map position before export, after reload and after reload redo. It also checks the canonically described Map Viewer catalog row. Archive import already checks a distinct live session and exact values and history. The production ephemeral imported tab exposes no persisted document ID and the existing archive paths have no established Keep action. The scope and mechanism are in [the signed assertion report](signed-gis-acceptance-assertions.md).

The native warm admitted after the signed grant was released. Locked Cargo fetch succeeded, then Cargo started the prototype `semio-os-mcp` build and emitted new `syn` and `serde_derive` cache entries in `qf3ff80`. Their fleet cache misses took 1 and 16 milliseconds. The unit ledger recorded the precise headroom waits at 60006 and 60004 milliseconds. Its compiler wrapper had picked up seal `ee04508b0a7fb9fd`, and I verified this seal contains the new sender and receiver code. The running broker socket belonged to MCP PID 71843, which started before the fix and had loaded the old producer. Both compiled units remain in managed storage. A same-cut signed retry `20261213T135823874Z-96069-ghttrj` and a host-reservation-gated no-merge Map retry `20261213T140029205Z-806-vfcnwg` are already queued through the registered CLI.

The old native warm stopped cleanly once its pre-fix broker owner was confirmed. Replacement `20261213T140357713Z-23031-wnrb0s` admitted and began the owned publication worker. The exact signed resume `20261213T135823874Z-96069-ghttrj` reached the deliberate broker-protocol guard before compiling: live broker fingerprint `16c31c45db1b` differs from the older retained source fingerprint `85301744de4f`. I left that guard intact and queued a new same-route signed capture `20261213T140425677Z-23319-kkpw68` to align the source contract. The previous cut remains retained in the meantime.

The reservation-gated native `--no-merge` Map retry finished metadata but only described the repository root workspace, so it rejected the known Map companion package in its nested manifest. Direct single-job managed Cargo with the explicit Map workspace and both exact libtest filters is queued independently of that discovery defect. The Rust suite still requires test-binary output.

The fresh native warm proved the revised path in process `29140`. Its sealed wrapper `ee04508b0a7fb9fd` started the actual serde_core scheduler within about one second. Later real memory deferrals still appeared with the ordinary capacity messages. A later batch of value units compiled back to back. This distinguishes the removed preview delay from genuine host pressure.

The first new signed capture after the protocol edit also refused correctly. Its actual selected scheduler manifest still declared `85301744de4f…`. Protocol and scheduler-selection suite `20261213T140800794Z-42176-jhdvro` reproduced the manifest error in three cases. I updated the manifest to the schema's independently checked digest `16c31c45db1ba3f5a1097aa3f38e242bd2df95b3da3121c9a083600efb4df7c4`. Rerun `20261213T140817548Z-42813-j4tr05` passed 22 tests and 57 assertions, including rejection of an incompatible prepared scheduler. Fresh signed supervisor `20261213T140820725Z-42975-vk6vc8` was queued after that verification.

Direct managed Cargo run `20261213T140432617Z-23575-7s55pe` admitted with 2329 MiB and began compiling the exact Map test library from the nested workspace. This route uses one Cargo job and both exact libtest filters. Terminal harness evidence remains pending.

The protocol-aligned signed supervisor `20261213T140820725Z-42975-vk6vc8` was admitted at 14:26 UTC. It sealed `0e26db18107595c305a1d52897b66cab8db32cb6033efc551e7588679c091f8b` with 178,358 regular files. I read its sealed declaration and confirmed it matches the new schema fingerprint. It passed the live protocol gate and entered unit planning, and the previous duplicate keeper was released. Source comparison `20261213T142813902Z-91383-mdis8t` checked all 920 authored GIS Rust, TypeScript and JSON files, with no changed, additional or missing file. The fleet inventory still had zero ready workers in `20261213T141303260Z-75568-ofrddx`, while the local `g1-m07` heartbeat was one second old and the last readiness record remained an older `repo-mcp` backoff.

The signed compiler reached 185 artifacts on lane `qcd22a5` within roughly four minutes of Cargo build. Its unit ledger directly recorded sub-millisecond `parent grant needs growth` previews in `20261213T143134568Z-17365-grflw1`. Meanwhile the exact Map test had reached `semio_s_artifact_gis_gismap_snapshot` and spent over five minutes awaiting 67 MiB. I retained the exact signed cut in `20261213T143421571Z-38491-0pterq`, gracefully ended the owned signed supervisor with exit 130, and preserved its artifacts. The Map compiler received the requested 67 MiB immediately afterward. The independent canonical MCP build continues. The signed retry will reopen the same protocol-compatible digest after the Map compiler settles.

The direct exact Map run reached its companion test library and exited 101 with E0433. The polygon history law still imported the GeoJSON decoder from an obsolete editor module path. The law now calls the existing public decoder in the GIS Map mutations crate through a scoped dev dependency and nested lock edge. The law library is explicitly `cfg(test)`, and the companion package is absent from both repository and Hub locks. The production GIS scope for the retained signed run is therefore independent of this test-only change. Actual rerun `20261213T143816986Z-45250-oh1zqr` is queued. Same-cut signed successor `20261213T143947731Z-48797-z200xl` is queued through the regular supervisor. Independent static Terrain history review found the current public fixture types and imports in the declared dependencies. It remains to execute that integration target.

The retained signed retry recovered 182 cached artifacts within its first 40 seconds on the same cut, then reached 494 artifacts in `20261213T145134532Z-32656-vl3cj6`. The current broker admitted the release Store space compiler at 3817 MiB. The native worker passed Cranelift and reached Wasmtime, whose genuine 246 MiB growth request was granted after roughly seven minutes. The exact Map recompile is waiting for its initial full grant and the independent native publication observer was confirmed alive at 14:41 UTC in `20261213T144114901Z-59070-uufqi6`.

The retained signed release emitted both previously blocked actors in actual run `20261213T143947731Z-48797-z200xl`, lane `qcd22a5`. The decoder's rustc PID 61114 ran with opt-level 3 and eight codegen units. Its independent RSS samples were 935248 KiB at 33 seconds and 900176 KiB at 78 seconds, and its artifact appeared by 15:11:48 UTC. The wire's rustc PID 74603 used the same release settings. It sampled at 1025328 KiB at 51 seconds and 1022624 KiB at 95 seconds, and its artifact appeared by 15:14 UTC. Each RSS sample represents a single point in the compilation. The signed run reached 737 compiler artifacts. The separate prototype MCP worker completed its decoder with a recorded 1,020,067,840-byte peak, then advanced through the plugin host, MCP bridge codec and plugin builder. The corrected Map tests remain queued for an initial grant.

The current native worker reached the extracted compiled-components crate. Rustc reported E0433 for a former module-relative `pub(super)` item at the new crate root. I had the item corrected to `pub(crate)`, which keeps it internal. The two extracted root files were checked for further parent-relative visibility or paths, and the structural fixture passed 31 assertions. Corrected canonical warm `20261213T151741766Z-11547-nf89u4` admitted both stage commands and entered publication preparation. The independent smoke observer remains attached. The active signed plan has 1439 distinct package names and excludes both extracted MCP crates, the prior MCP runtime facade and the Map test companion, so it remains on its original signed cut.

The corrected Map test's artificial 2329 MiB pre-reservation waited almost 42 minutes without starting Cargo. I released that pending request and submitted the same explicit nested-manifest single-job test through native Cargo ingress in `20261213T152044732Z-29825-qkuudt`. Its own estimate is 1736 MiB. The active signed build passed both binary editor and binary I/O registry and reached 756 artifacts by 15:22 UTC.

The signed Hub resumed productive release builds after the actor units, and its production TXT library completed on the retained cut by 15:40 UTC. The actual TXT grow request reached 4782 MiB after 31 seconds and then 5656 MiB immediately. No TXT source change was needed. The corrected native MCP run uses the same `qf3ff80` lane and has explicit broker replay hits for cached units alongside distinct recompiled keys. It has advanced into OS directory schema. The working fleet still showed zero ready workers at 15:26 UTC. Local `g1-m07` retained a live heartbeat with an older readiness-stage failure.

In corrected native run `20261213T151741766Z-11547-nf89u4`, the shared lane `qf3ff80` compiled and wrote cache entries for both new crates. Compiled-components key `67a2ea38…` peaked at 474,382,336 bytes, frame-projection key `956b0084…` at 344,391,680 bytes, and the remaining runtime key `e489ff51…` at 2,630,647,808 bytes. The runtime took 107.1 seconds and continued into the Hub remote class after completion. This proves native codegen for all three crates. The executable, catalog receipt and disposable smoke remain pending. The corrected Map run also admitted with its native one-job estimate and progressed through the stdio registry and graphics dependencies.

### 17:20–17:27 CET native and signed checkpoints

- Native OS MCP finished compiling and installed the replacement child. The independent ordinary CLI smoke saw the source-current publication, 28 exposed tools, both canonical GIS artifact kinds and the declared Map inference through the generated catalog. The first Map creation request reached the 75-second client deadline while an owned publication build was also active. No artifact body or inference result was established. Run `20261213T162703488Z-22263-t24w7o` opened a new disposable attempt after the executable publication.
- The Map native inspector law passed. The first real polygon archive reload failed because the mounted Map Editor had no original producer for bounded replay. The editor now delegates its store owner and replay demand to the existing shared cold-replay implementation, as the Terrain Editor and Viewer already do. The exact Map law is recompiling with that change.
- The exact Terrain history law is compiling through its nested artifact manifest in run `20261213T162108150Z-13691-xh9n9j`. Cargo proceeded past its initial capacity preparation.
- The previous signed run stopped after 1,000 successful artifacts to free capacity for the completed native MCP executable. Its retained cut remains held during native verification. The next signed capture must include the Map editor’s production replay fix.


### 17:29 CET native catalog and capacity evidence

The second independent disposable run `20261213T162703488Z-22263-t24w7o` again exposed both GIS kinds and the Map inference. Its create request timed out while a 2,048 MB managed command remained queued, with a reported shortfall of 2,642 MB near the 75-second deadline. That timing does not identify the create phase or establish a runtime stall. The acceptance harness now requests JSON-RPC cancellation at the deadline and gives artifact create/open and inference calls a bounded ten minutes for cold work. Its two regressions and syntax check passed.

The ordinary launcher without catalog binding exposes workspace gateway tools by design. Its warmed child executed the published source-receipt sibling directly, as recorded in the native extraction report. That read-only observer was stopped after its final poll. The disposable acceptance binds the generated catalog explicitly. The latest fleet query still found no ready worker. The local daemon heartbeat was six seconds old, with its last saved repo-MCP backoff still stale.


### 17:33 CET native GIS schema-owner refusal

The instrumented disposable smoke `20261213T163105887Z-32890-z1a1gt` observed the actual Map create progressing through component resolution, file read and hashing, compiled-code load, guest opening and document read. It then returned the terminal product error `PRECONDITION_FAILED: schema gis.map has multiple installed owners`, before a canonical pair or inference result was verified. The managed command wait happened concurrently. This attempt established a concrete schema-owner refusal through the existing native gateway.

The Map Viewer now uses the same bounded cold-replay owner as the editor. The native polygon law was extended to assert exact Viewer archive geometry and reject an editor mutation. Its active Cargo run resolved the companion manifest before the Viewer edge was added, so the new Viewer law still needs a current Cargo invocation. Fresh signed supervisor run `20261213T162940975Z-28046-2eb4po` was queued after both production fixes and is waiting for its initial managed memory grant.


### 17:36 CET owner trace and native build ordering

The GIS descriptor deliberately lists Map support for the Terrain editor and exposes the Map input port. The Map editor owns `gis.map` and the Terrain editor owns `gis.terrain`. Native folder MCP had indexed every supported kind on each editor as an ownership claim. The correction selects the editor's dialect and I/O schema, plus aliases of its owned kind, and applies the same boundary to export formats. Initial-pair creation and bound export both use the strict resolver. The neutral fixture and independent Ajv oracle passed eight assertions. The native runtime fix still requires a current publication and artifact smoke. The signed Shell focused-app archive load uses a different path.

The obsolete Map Rust rerun `20261213T162156931Z-14401-2y5tlu` was stopped with exit 130 after confirming its dependency graph predated the new Viewer law's direct dependency. Its compiled intermediates were left in the managed store. The exact updated Map tests still need a clean Cargo resolution. The running Terrain test is intact and the fresh signed request retains its queue position. The host cache dry-run identified no substantial unheld target and proposed whole-image retirement, so no cache removal was performed.


### 17:40 CET acceptance scheduling and source audit

Native warm run `20261213T163722466Z-55949-gu5efa` advanced to its owned executable publication after the scheduler admitted 1,098 MB of the initial 2,048 MB request. The independent disposable smoke observer `20261213T163712315Z-55732-qbnae2` is waiting for the refreshed source receipt. The owner fixture and independent oracle now pass three cases with 18 assertions, including the actual GIS descriptor, genuine same-plugin editor ambiguity and repeated identical registration.

The earlier signed startup reservations were cancelled before the supervisor could start. The current request is `20261213T163948427Z-64274-l4qmvp` at the supervisor's declared 1,024 MiB floor. The native unit broker still manages per-unit admission and growth. Automatic reclaim restored host free space above 21 GiB after briefly falling below 16 GiB. No manual cache deletion was made.

Run `20261213T164044469Z-67381-zi8reo` compared 953 GIS Rust, TypeScript, data, manifest and lock files against the prior retained cut. It found no authored TypeScript changes and six differences: the five scoped Map archive files and one independent GIS bridge lock change, preserved in the shared tree.


### 17:52 CET isolated admission and active acceptance routes

The native Terrain run compiled more than 765 units and then waited 221 seconds for a 1,918 MiB growth on its 2,371 MiB reservation. The still-unstarted unit was `semio_s_artifact_stdio_txt_tests`, a production host dependency despite its package name. Its 4,289 MiB admitted-size forecast remained beyond the observed managed budget when Terrain was the only grant. The 7,372 MiB quoted as reserved denotes the memory floor and interactive reserve, with a second managed-budget decision also applying. The run ended with task-owned exit 130 before the history law, and no policy was bypassed. The direct dependency is the real Terrain editor's TXT composition; the current investigation is a production compile-unit split that keeps that composition.

The native MCP warm briefly yielded capacity and was restarted as run `20261213T165119546Z-85065-0hxxb8`. The current receipt has 3,313 sources, including the native ownership module, and no GIS/TXT artifact sources. The independent smoke continues to wait for a fresh receipt. This separates OS MCP executable publication from GIS components loaded through the generated catalog.

The 1,024 MiB signed request's evaluated decision was an exact `light-lane` admission while the requester kept printing `Waiting for full reservation`. Current native source accepts that decision. The installed frontend generation could not be tied to the terminated request, so source-age attribution remains open. Signed run `20261213T165144637Z-85623-b4ugah` returned to the established 1,536 MiB reservation and is waiting on the same managed host. The last Map retry was deferred before Cargo compiled any unit, to give the Terrain dependency an isolated turn.

The local fleet daemon remains running with a current heartbeat, but its health reported a timed-out prior store call, no verified trust and more than 726,000 queued incoming entries. The supported status report exposed no native coordinator source attestation. No replica data, source or history was removed.


### 17:57 CET immutable signed input

The signed supervisor was admitted at 1,536 MiB and started Hub compilation in managed lane `q508b67`. Its sealed cut is `47111de260f9f8ab1914d4fd10c49b3032462452761d076bc71bdd8545699038`. Both Map production surfaces match the corrected live editor and viewer byte for byte. All 104 retained TXT Rust, manifest and lock files equal the earlier cut, so this run captured a complete pre-carve TXT implementation. Catalog preflight accepted the two committed descriptors. Real compiler artifacts and ordinary unit growth are visible.

The current lane index reports that the old lane image is unavailable. At the trace checkpoint the new lane had 104 compiler misses and seven build-script hits. At least 25 misses used exact keys recorded by the prior lane, which confirms poor object availability and leaves the precise cause open. No manual cache copying or memory bypass was used.


### 18:25 CET process and convergence checkpoint

The signed compile reached 672 compiler artifacts on its immutable cut. The native MCP rebuild reached 546 compiler misses and 48 hits in its current warm lane, with no executable receipt yet. The disposable acceptance observer remains attached. The prior source keeper expired normally after the successor was sealed and verified.

The TXT split now has two green structural tests and 103 assertions, including the consuming locks. Direct light Cargo metadata ran into the installed frontend's exact-reservation mismatch. The current managed metadata request `20261213T170733985Z-26170-gqmlv8` uses the ordinary funded route and remains queued. Rust dependency resolution, the scoped native history tests and a measured post-split memory peak are still pending.

A read-only replica verify request refused to take the lock from the running local daemon. The separate read-only conflict ledger succeeded. Run `20261213T172540384Z-56437-obgxp0` reported 189 preserved local versions, all retrievable, with the newest conflict on December 10. The six records on paths relevant to this ticket are from December 3, 8 and 10 local time. No conflict was acknowledged, restored over a live file or discarded. This checks recoverability of the recorded versions, while daemon trust and full convergence remain unverified.


### 18:47 CET actual locked Terrain graph

The full offline, locked Cargo metadata command through the enforcing `repo cargo` entry point exited zero in run `20261213T173416910Z-12956-fjh7pz`. Follow-up `20261213T174637992Z-96079-nxrmj1` parsed 947 resolved packages and seven workspace members. It verified the normal dependency path from Terrain Editor through TXT and its aggregate to both individually owned TXT surfaces. It establishes Cargo lock acceptance for the real Terrain workspace on the local Darwin arm64 host. The next actual native history test is queued in `20261213T174708225Z-96596-t4yc8r`.

The fresh signed run compiled the actor input decoder and passed the binary I/O registry dependency after the real growth request was granted. The fresh binary I/O registry's admitted envelope reached 5,451 MB. The measured samples of older generations are not attributed to this cut. Native MCP is still compiling source-current dependencies and has not produced the receipt needed to trigger the independent smoke.


### 19:06 CET native publication takes the memory turn

The native publication had completed 983 compiler misses and 57 hits and then waited more than ten minutes for its real plugin-runtime unit. A dedicated verified keeper `20261213T180611635Z-50025-bvfka7` retained signed cut `47111de260f9f8ab1914d4fd10c49b3032462452761d076bc71bdd8545699038`. The signed supervisor stopped cleanly with exit 130 after 832 compiler artifacts, including the production release TXT dependency. The two native test waiters were stopped before either compiled, with inputs and cached data left in place.

The native runtime's 1,512 MB growth was admitted immediately after the signed reservation was released, followed by another 687 MB growth. The independent current-receipt smoke remains attached. The signed run will resume with the exact retained digest after the native executable publication.


### 19:25 CET native executable and owner-only route

The native runtime and its owner-containing workspace compiled on the isolated turn. The final executable then waited 628 seconds for a 3,561 MB growth on a 1,374 MB base. The previous successful executable recorded a 4,499,357,696-byte peak and used two admitted growth requests. The current single wait showed transient headroom above the threshold in one status sample, with no admission. The task-owned warm was stopped with exit 130. The independent disposable smoke remains attached.

The registered standalone target reached a cold graph scan and was stopped before the artifact action. The direct package router rejected a missing original parent invitation. The registered owner-only form still issues the normal invocation and enforcing store receipt. Its first two attempts reused a failed resident request. The idle graph service had zero active or queued requests, so it was drained and stopped through `repo service host stop`. Fresh owner-only run `20261213T182432227Z-64012-20zcex` now has an admitted graph slice and is scanning source inventory. The standalone command automatically promoted the tool's sealed implementation. No manual promotion or source rewrite was used.

Both inactive Cargo lane directories were absent by the read-only 19:24 CET check. Their compiler traces and the signed source snapshot remain. The logs do not establish which collector removed the directories or which objects will restore from the shared cache. The source keeper only protects the immutable source cut.

The local replica's heartbeat, lock, tree epoch and checkpoint are advancing. This provides no evidence of a hung daemon and does not establish store convergence. There was no second replica restart.


### 19:48 CET native executable publication was verified

The standalone registered MCP build `20261213T182432227Z-64012-20zcex` exited zero. The Cargo phase restored 704 local compiler units, compiled and published 351, and staged the two declared deliverables. The runner saw one concurrent change to `📋️build-owners.json` while it ran. The executable's binary source receipt lists the native ownership module, with its source modification time preceding the fresh receipt boundary.

The independent smoke `20261213T163712315Z-55732-qbnae2` triggered when it saw `semio-os-mcp.sources.json` with `builtAtMs=1797186705776`. The real disposable child uses a staged executable copy. Witness `20261213T184753884Z-82140-4lsop9` hashed both the published binary and the executing copy. They matched at SHA-256 `69778e939bccc7c0fe9403dfa26ee0574e6e7cae5a291dbade350a2c9267df6c`. Both GIS kinds were discoverable and the new Map create reached guest opening. The artifact and inference results remained pending.

The signed continuation `20261213T184759560Z-82204-1n7574` uses the full retained digest from the earlier signed run. Managed admission and the normal signed-session gate still apply.


### 19:52 CET native Map round trip reached canonical validation

The smoke using the byte-verified new executable passed the ordinary Map create and open API calls, the opened revision checks, and the snapshot checks for the component sizes and combined SHA-256. The next ordinary call, `artifact_validate`, returned a retryable `BUDGET_EXCEEDED` from the guest document codec after the new owner resolution passed. This attempt established a real saved Map round trip through the native gateway. Semantic validation, Terrain and inference were not reached successfully.

The actual binary receipt lists both the headless codec Rust source and budget JSON as source-current. GIS Map and Terrain publish bare native snapshot codecs. The gateway requires a native semantic reference for validation and correctly falls back to the installed guest when no such reference is available. The ticket also records the current investigation of a duration passed to a runtime that expects an absolute original-clock deadline.

The resumed signed Hub is compiling its held digest under the normal capacity governor and had emitted 122 compiler artifacts by the checkpoint.


### 19:58 CET headless codec deadline correction

The headless codec helper had passed a duration as the original-clock absolute deadline. The owned runtime interprets that field as an absolute timestamp. The fix issues the absolute deadline once with the existing job clock and clamps observed validation to its remaining activation time. It preserves the configured 150-second class, budget checks and cancellation. The independent language-neutral fixture and Ajv oracle went from red to 1 passing test with seven assertions. The native Rust test still needs execution.

The same standalone owner build is queued in `20261213T185417376Z-91594-aptb6g`, and the renewed source-current observer is `20261213T185417367Z-91593-m9lg3y`. The launcher takes a live source action and the stage receipt will be checked against the final codec source mtime. The last native Map test attempt `20261213T185346635Z-90626-0qemva` exited 2 before compiling when the host could not admit its 1,738 MB floor.

The exact signed continuation reached 377 compiler artifacts, with actual unit growth accepted. No browser result has been emitted.


### 20:09 CET graph service lifetime fix and direct native progress

The queued standalone codec build gained its startup memory, then the resident graph service returned the same stale-requester refusal before the artifact action. The service had no in-flight or queued requests and was drained through its documented stop command. The only active native replacement is the ordinary direct `repo dev mcp stdio os` warm route `20261213T190457462Z-2145-acbjzr`. It obtained its contained build invocation and began compiling. The source-current disposable observer is still attached.

The graph-service source passed the transient requester's identity into long-lived direct and launchd processes. The corrected service birth excludes that variable while retaining real per-request cancellation and requester checks. The regression reproduced two red cases and then passed 12 tests with 25 assertions. The independent Ajv requester check and the dead-requester queue-removal law remain green. The exact stale historical process environment was not recovered. A fresh resident-service runtime witness remains pending.

The signed continuation still holds the exact retained source. Its additional keeper expired normally. The Hub and native MCP were both compiling at the checkpoint.


### 20:25 CET signed compile grant and probe verification

The retained signed Hub reached 750 compiler artifacts. Its registry unit received its 4,557 MB grant after 414 seconds and then reached a 5,380 MB grant immediately. The native codec replacement continued compiling in parallel. The successful combined probe regression run `20261213T192540338Z-56505-tc8h9r` passed all 28 laws, including requiring both signed archive imports, checking the native publication and verifying the canonical pair. The smoke probe now gives validation the existing bounded progressive deadline and retains exact JSON-RPC cancellation. This checkpoint does not represent a signed browser or native smoke acceptance.

### 20:45 CET retained Hub beyond interruption checkpoint

The original signed attempt was intentionally stopped at 832 compiler artifacts. The uninterrupted continuation produced `semio-s-artifact-stdio-pdf-model-graphics` after growth to 5,072 MB and advanced beyond that checkpoint to 834 artifacts. The separate native codec rebuild reached 622 compiler misses and 131 hits. Both were still running, and the receipt observer had not yet run the disposable smoke.

### 21:30 CET Hub grant progress and native runtime queue rollover

The exact retained Hub continuation has advanced to 1,145 artifacts and remains active. The native MCP rebuild reached 1,040 compiler units with 903 misses and 137 hits, then queued `semio_os_mcp_plugin_runtime` library growth. It requested 1,758 MB of physical supplemental reservation. After logging 895 seconds in the same queue, the same running owner logged a new queue wait at zero and six seconds for 1,758 MB. No stage failure, new publication or subprocess smoke result was observed at the checkpoint. The old publication audit `20261213T194904589Z-19925-ee13so` found all 3,313 recorded inputs and only the deliberate codec clock source newer than its build. No native replacement or signed browser result is claimed yet.

The rollover was an inner unit-cache retry in the existing Cargo action. Queue ID `hUZl31...` was replaced by `HBrFjK...`, while requester PID 2161, crate, requested MiB and parent staging grant all stayed the same. In the executing sealed wrapper, scheduler exit 75 releases the unit compiler slot, waits 15 seconds and retries while within the 45-minute unit budget. An already-started growth attempt can settle later. The enclosing Cargo staging lane stayed active. This is separate from the one-shot interactive publication refresh and preserves its compiled work during the wait.

### 21:47 CET sequential build admission

At 1,401 signed compiler artifacts, both the signed IFC catalog entity crate and the native plugin-runtime crate were queued. The native compiler unit had retried twice and remained in a third attempt after more than 30 minutes. System maintenance had finished. At the final pre-action sample the signed queue asked for 2,020 MB, the native queue asked for 1,758 MB and the physical spare was 597 MB. I sent Ctrl-C only to the task-owned native warm probe, whose two reservations totaled 1,548 MB. It ended with status 130 before compiling the changed runtime or publishing a replacement. The independent currentness observer and retained signed supervisor remained running. The native product lane has ordinary 12-hour retention subject to emergency reclamation. An immediate sample confirmed that the native reservations were gone. Signed growth was still pending and had recycled once through the capacity deadlock breaker. The next native continuation must use the supported owner with the same product and current inputs.

The signed IFC `entities_05` reservation then grew from 1,536 to 5,029 MB after 363 seconds and immediately to 5,820 MB. The exact immutable-source, non-fresh compiler artifact was emitted. The same signed run advanced to `entities_06`, which entered its own growth queue. No signed process was restarted.

### 22:04 CET GIS Map snapshot compiled in the retained Hub

The signed Hub emitted the IFC aggregate and reached the GIS Map snapshot. That exact snapshot unit received an 8,887 MB logical grant, finished in 257,612 ms of measured compiler work and published with measured peak RSS 4,231,348,224 bytes. The local native-target lane directory was present immediately after warm teardown but absent by 22:01 CET. The read-only audit `20261213T210119316Z-90079-bfax16` found 634 content-addressed unit entry directories for the 1,040 exact completed native unit keys. Directory existence is a cache-availability observation rather than a guarantee of matching restored bytes on the next run. The signed target lane remains present. The 21:59 CET fleet sample showed no eligible peer and no tests were dispatched.

### 22:39 CET signed compiler failure and native continuation

Signed run `20261213T184759560Z-82204-1n7574` exited 1 before Hub readiness after 1,587 compiler artifacts. The retained Map Viewer's app owner declared both cold-replay methods inside `ArtifactOwnedToolJobFactory`, whose trait defines neither those methods nor the snapshot and mutation types they reference. The compiler reported E0407 for both methods and eight E0220 errors in that block. Exact diagnostics were retained from `20261213T214008256Z-21087-zbsi1p`. The repair must use the viewer's actual document-owner trait and preserve installed producer restamping. The exact old source cut was re-pinned by run `20261213T214016169Z-21231-2p3uq5` for comparison. No signed browser check ran. The source-current native owner resumed through its registered target in `20261213T213948495Z-20848-670obf`; the independent disposable observer remained active.

### 22:45 CET corrected Map source retained and named Rust run admitted

The Map Viewer cold-replay methods now belong to `impl ArtifactViewer for GisMapViewer`. Both existing helper calls were preserved, and the Map Editor already placed its own calls in `ArtifactEditor`. The viewer ownership test failed before the correction and passed afterward with 11 assertions and independent Ajv validation. See `gis-viewer-cold-replay-owner.md` for exact runs.

The supported snapshot helper captured corrected digest `eff588b20c2314b8ee023842de4878ba10a5f3b07c6786ea13be3c651f5e19ff` in `20261213T214118036Z-21909-g9y28e`. A read-only hash witness `20261213T214447561Z-26268-dk2c26` proved the Viewer source is byte-equal to live and contains the correct trait owner. Corrected cut keeper `20261213T214505580Z-26502-gmfuhk` confirmed its hold before the capture process ended. Snapshot repair affected only the captured lock copies. The native named Map test run `20261213T214221191Z-22015-tlsw0z` received its 1,740 MB startup grant and began compiling.

The registered native owner under run `20261213T213948495Z-20848-670obf` reached a fresh graph-service request but the graph slice could not receive its 2,048 MB minimum. It exited 1 before the owner build. This refusal was for memory and differs from the earlier dead-requester error. Its idle task-created graph service had zero queued and active requests and was drained in `20261213T214531119Z-26806-3m021e`. The fresh binary observer remains active.

### 23:12 CET final Map test compilation and storage recovery

The named Map run reached its exact Rust unit-test target after 835 compilation starts, with no Rust source error observed. The final unit requested 2,766 MB supplemental capacity and remained queued. The signed restart remains anchored to the corrected source cut. The old broken-cut keeper was released after the byte comparison and the independent corrected keeper was confirmed. No live source was deleted.

When host storage fell near the 13.5 GiB hard mark, the Warden's automatic reclaim continued alongside Map and later restored about 19 GiB free. A scoped audit showed the 2.81 GiB local CAS entirely referenced and found no verified additional 5 GiB disposable cache. The unused-package `uv cache prune` route was unexpectedly classified as a 3,584 MB dependency build and its waiting attempt ended 130 before execution. The canonical registry now selects the existing 512 MB tool-query policy only for `uv cache prune`. The focused regression reproduced the prior classification, and independent Ajv and SQLite checks now accept all six policy vectors without changing the existing behavior of install, sync or cache clean. See `uv-cache-maintenance-admission.md`. The managed installer was queued after it noticed the registry revision. No UV cache was pruned.

### 23:22 CET named Rust capacity verdict and corrected signed start

The Map named run reached its two-test binary after compiling the corrected production Viewer. Its final compiler unit never received the requested 2,766 MB supplementary grant after the 15-minute wait. The inner Cargo status was 101 and the repository wrapper returned status 3 with `NOT RUN (capacity, retry later)`. Neither test ran. This is separate from the earlier emitted Rust errors in the old immutable cut. The Warden subsequently reported 26.78 GiB free with the Map reservation gone.

The corrected signed supervisor is now `20261213T222201499Z-69376-8i49l3`, using digest `eff588b20c2314b8ee023842de4878ba10a5f3b07c6786ea13be3c651f5e19ff`. The earlier broken source is excluded from that invocation. The automatic local installer was still compiling the repo CLI itself, with no external worker slot. The native disposable smoke observer remains attached to the current publication rule.

### 23:46 CET corrected signed progress and local installer repair

The corrected Hub continuation is compiling in lane `qc27f68`. A read-only audit found identical old and new compiler keys for unchanged `unicode_ident`, `proc_macro2` and `quote`. The old lane published them, but the new lookup recorded the old entries as absent and republished them. A separate `serde` key differed only in its `serde_core` extern digest. Aggregate eviction records cannot establish which process evicted specific keys. The signed build continued through about 500 emitted artifacts, using the corrected Viewer. Its additional keeper expired normally while its active Hub retained the source.

The named Map families now build as separate integration test binaries with the original exact laws and the same shared fixture. The full artifact test router includes the companion package. The prior successful compile of the combined unit measured 4,388,962,304 bytes peak RSS. The current scheduler's 4,814 MiB estimate follows its 15% learned margin. Independent TOML, Ajv and Rust syntax checks covered the split. Runtime verification and measured peaks remain open. The signed product closure and its corrected source cut remain valid because only Map test sources and routing changed.

The first automatic installer captured a separate replica split whose crate root omitted its existing `loose` implementation. It failed E0432. The root now exports that module. Installer retry cut `5f2aec5f93b5` contains the exact export, and the runtime log audit `20261213T224633525Z-94018-k568hx` shows compiled packgate, replica-engine, and repo-CLI library artifacts from that cut. The installer was still waiting for its final compiler growth, and its installed generation was still `d34d0a137e57`. Complete signed owner admission has no dependency on either of those replica packages, so the active signed build remained intact.

### 23:55 CET repo install passed and independent staging observation

The repaired install run `20261213T223059446Z-77282-1vq079` exited 0 and installed native local generation `c84fabb57b412`. The focused registered checks passed for UV (230 assertions) and Map split routing (16 assertions). The actual `uv cache prune --help` reached the tool under a 512 MB metered `tool-query` grant and exited 0. No prune ran. The installed local CLI is distinct from the running replica daemon, which was left alone.

The corrected signed Hub reached 595 compiler artifacts. Local capacity also showed an independent application process running `repo dev mcp stdio os` with a catalog and waiting for build capacity. The process ancestry report `20261213T225507278Z-6148-v7deoa` distinguished it from the ticket's disposable observer. I left the application process intact and did not add a competing refresh. The independent observer still requires a source-current publication before testing canonical Map, Terrain and inference.

### December 14 00:15 CET both managed builds compiling

The corrected signed Hub is at 750 units. Its Binary I/O registry received 4,557 MB logical grant after 8 seconds, then 5,347 MB immediately. The independent app's native MCP stage was admitted and is compiling in the expected product lane `qf3ff80`. The read-only trace audit `20261213T231542800Z-57266-mko69b` counted 87 completed native compiler misses and no native hits so far, alongside 740 signed misses and 10 signed hits. The native disposable observer still has not received a source-current publication. Both active owners stayed in place.
