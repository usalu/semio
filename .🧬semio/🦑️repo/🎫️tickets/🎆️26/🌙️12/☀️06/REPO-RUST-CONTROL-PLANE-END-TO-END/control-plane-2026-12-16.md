# Control Plane Work on December 16

- [Native root hygiene](native-root-hygiene.md) records the Rust route, bilingual diagnostics, policy parity, and lockfile qualification.
- [CLI help startup](help-startup.md) records the generated Rust help pages, byte-for-byte oracle and isolated timings. The first release also passed three paired process measurements with identical stdout.
- [Dashboard task status filter](dashboard-task-status-filter.md) records the filter and SQLite oracle. [Dashboard launch confirmation](dashboard-launch-confirmation.md) records keyboard and pointer access when a warning leaves one row for controls.
- [Cache GC scope](CACHE-GC-SCOPE.md) records scoped collection, cleanup of the verified stale staging tree, and the test for the live relink branch.
- [Fleet readiness JSON](fleet-readiness-json.md) records the machine-readable output repair and the live fleet's lack of a ready worker.
- [Tool-declarations Rust law](TOOL-DECLARATIONS-RUST-LAW.md) records Python parity for the native command and policy classifier.
- [Scheduler log replay](SCHEDULER-LOG-REPLAY.md) records the verified hardlink feedback loop and the guard in both scheduler readers.
- [Task plan manifest](TASK-PLAN-MANIFEST.md) records how current task plans keep the same authenticated graph manifest across dependency reads.
- [Dry-run parity](dry-run-parity-audit.md) and [MCP task plan contract](mcp-task-plan-contract.md) record the new read-only MCP schema resource and identify where fresh planning still uses the script runtime.
- [Relink path audit](relink-path-audit.md) traces the stale duplicate cache that filled the local disk.
- [Installed startup audit](installed-startup-audit.md) measures the installed dispatcher and specifies the release evidence a smaller binary needs. Its private macOS release passed ordinary command, MCP, process, and SQLite checks. The unstripped dispatcher measured 1.74 MB against 66.69 MB for the installed entry. The production attestation and publication wiring is in progress.
- [Native fresh selected planning audit](native-fresh-selected-planning-audit.md) identifies current shared graph writes and the private producer-to-planner seam. [Private task overlay](private-task-overlay-implementation.md) records the first private producer and reader cut with explicit authority, its fixture, and the remaining CLI source-admission work.
- [Host disk placement refresh](HOST-DISK-PLACEMENT-REFRESH.md) records the stale reading found during a release retry and the exact Rust and SQLite checks for six placement and cancellation cases. [Empty disk reclaim fingerprints](DISK-EMPTY-FINGERPRINT.md) records a second cause of unnecessary reclaim scans and the regression tests.
- [Native tool-spawns cut](TOOL-SPAWNS-NATIVE-CUT.md) records the remaining law scope and its TypeScript, Python and SQLite baseline.
- [Native serve status and list](serve-native-status.md) records the Rust journal query, the authored registration and the isolated command. [Serve custody audit](serve-native-custody-audit.md) describes the remaining supervisor verbs.
- [Dispatcher release attestation](dispatcher-release-attestation.md) and [platform qualification](dispatcher-platform-qualification.md) record the signed two-artifact release, three-member fleet bundle, and private output path.

The first full release build resolved the scheduler dependency graph before the log-replay fix added its internal filesystem dependency. Cargo stopped on that import. The retry picked up the matching manifest and lockfile. The second release uses a held artifact receipt and retains a copy under the ticket before releasing its lane.

The warm release built successfully. Its root-hygiene and MCP schema smoke tests passed. The paired help benchmark matched stdout byte for byte in all three measured cases. The two named dashboard terminal laws passed. The quota controller subsequently retired the temporary candidate lane. The goal and the existing umbrella ticket remain open. The remaining migration includes fresh and multi-target plans, script-owned workspace commands, and cross-platform qualification.

The typed task-planning tool passed seven Rust build-surface tests, the production MCP runner fixture, and Ajv validation of its wire schema. The live Rust tool-declarations scanner produced byte-for-byte identical output to TypeScript. The release retry also exposed stale disk observations in Cargo lane placement. The lane fix passed six changing-space, expiry and cancellation vectors in the exact-source probe with SQLite as the independent oracle.

The isolated native fleet command passed all nine status, store selection and notice-language cases using the release lane’s dependencies. The private task-overlay test passed all 12 authority cases using the matching graph projection archive.

## Release qualification still in progress

- Complete the combined macOS build and exercise root hygiene, tool declarations, fleet readiness, the MCP report schema, and MCP task planning through the retained public executable.
- Produce and verify one signed release containing the frontend and dispatcher. Exercise private activation and interrupted promotion recovery before machine publication.
- Drive the private task plan from authenticated live declarations and compare public fresh plans across Semio, Nx, and Bazel without launching a task or advancing the graph head.
- Connect the native tool-spawn consultation to both scanners with exact JSON, report and strict behavior. Qualify ledger mutation at its existing command boundary.
- Qualify public entrypoints and installer behavior on macOS, Windows, Linux, and the devcontainer. Fleet readiness found zero available workers on this host during the initial qualification.

The combined live build reached the CLI and failed with E0603 for two graph registry imports. Rust reported the columns of the old private imports in the previously compiled graph archive. The live generation reader uses public re-exports, and a scoped exact-source build linked them successfully. The warm retry (`20261216T040131993Z-76434-8ol2d2`) resolves the current sources together. The private frozen release path supplies a sealed source boundary for the paired frontend and dispatcher.

The warm build’s first attempt compiled the updated graph, MCP and replica dependencies before six compiler wrappers reached the local admission wait bound. Cargo released the locks and started its automatic retry in the same lane. The next 2724 MiB booking is queued behind the running graph service and planner. Capacity status showed active reservations on the same service PID, with an observed graph-plan footprint of 2405 MiB. No confirmed stale grant was available to reclaim. The private frozen runner now accepts a one-job cap with dynamic growth disabled for subsequent qualification.

The private install qualification exercised the signed outer and inner receipts and used the actual Rust installer with an independently linked thin dispatcher. It preserved the previous stable activation across termination at both sides of replacement, recovered the new signed generation on retry and returned identical help/version through the stable file. This fixture precedes a full frozen build of the combined source cut. See [private frozen install qualification](private-frozen-install-qualification.md).

The MCP runner now checks complete task-plan results against the same authored definition advertised on the wire. Exact linked Rust and Ajv proofs cover a backend returning an invalid graph with exit zero. See [MCP task plan contract](mcp-task-plan-contract.md).

An independently installed generation (`7e7fa210c824…`) passed the root-hygiene and both MCP discovery smokes from its immutable binary (`20261216T042427062Z-8007-h5ah3k`). Its fleet route emitted native JSON and reported 21 workers with zero ready, but failed the fixture’s single-language text case. This generation also used the runtime fallback for serve and lacked the native fresh-direct marker. It is partial deployment evidence outside the held release pipeline.

The warm retry regained its 2724 MiB booking around 04:22 UTC. Its lane journal confirmed six local failures were specifically compile-slot waits. The broker wake trace did not record those denied units as broker waiters. The qualification runner now waits for the recorded terminal outcome and verifies the retained executable’s private path and SHA-256 before exercising public commands. The digest and destination guards passed the focused negative tests (`20261216T042329917Z-6713-kj6xfy`).

## Combined frontend runtime proof

Cargo successfully linked the warm combined frontend. The holder consumed its capture while handling an earlier temporary admission failure, so this run supplied no successful release receipt. The recovery read the two matching outputs and retained their exact bytes before quota retired the lane. The verified hash and the hold-session fix are in [Held Release Smoke](held-release-smoke.md).

The retained warm frontend passed root hygiene, fleet readiness JSON and all language cases, and both MCP stdio discovery suites (`20261216T043750773Z-34093-plhuqg`). It passed native serve list, status, wait and logs (`20261216T043955866Z-43813-ixjsnq`), public native tool declarations (`20261216T043758171Z-35227-lb20y4`), and native fresh direct Semio planning for prototype and release with unchanged graph heads (`20261216T044200268Z-47535-fml0rm`). The serve smoke initially misclassified profiler headers as diagnostics. Its corrected parser requires the real native-served marker and checks diagnostics separately. Fresh planning's launcher preflight requires a top-level run context. The fixture removes the inherited managed-run variables before invoking the candidate.

Fifteen-run macOS startup checks returned identical help bytes for root English, English benchmark help and German cache help. Installed versus warm medians respectively were 17.464 and 13.850 ms, 13.718 and 14.314 ms, and 11.560 and 11.711 ms. The internal fast selection phase measured 0.100 ms for all six groups (`20261216T044120685Z-46799-npkfu8`). The host was serving other managed work, so the startup report treats this comparison as byte parity and observed timings.

The private signed frozen pair started with a one-job cap (`20261216T043656348Z-32232-sp0m0k`). Its declared source cut `a7be83fc35a4` sealed 184,576 files. Build planning is running against the frozen cut, with private installer verification to follow. This is separate from the recovered mutable-source executable.

The repository gate wiring for both bootstraps and the development-container lifecycle passed static checks. [Bootstrap and Development Container Wiring](bootstrap-platform-wiring.md) records the remaining platform runtime checks.

The frozen cut matches the live bytes for fleet readiness, native serve, the MCP plan validator, fresh direct planning, Stage short-parent placement and the Cargo held-retry decision (`20261216T044923432Z-57412-obei3p`). Its lock includes the MCP validator dependency and predates the later CLI ECMAScript scanner edge (`20261216T044931195Z-57603-wn7iqs`). The frozen-output watcher now recognizes failed as well as successful managed terminal states, verified against the actual earlier failed run (`20261216T044557503Z-52419-2eyrhd`).

The externally updated stable entry on this Mac is a 1,279,456-byte regular executable with SHA-256 `2b742728bb96b9f0f2f9ca3631ee8a968491295e83b716161e396a8c280daf60`. The PATH resolved generation `57769a7d2812…` during the check. Invoking the actual stable entry passed root hygiene, both MCP discovery suites, fleet readiness, and serve list/status/wait/logs (`20261216T045436620Z-65721-hg0fnf`). This installation was observed independently of the private frozen release. The smoke did not publish or select a generation.

The actual MCP tool planned a real Semio release target through the current graph from both the installed stable entry and the recovered warm frontend. Each invocation returned a single typed dry-run task and preserved both public graph pointers. [MCP Task Plan Contract](mcp-task-plan-contract.md) records the stdio run identifiers.

### Active signed installation and frozen source recovery

The stable entry authenticated the independently installed pair for generation `53ec74f0dde0e4a1aa487e766fa29c5c2200d27a77b893897e322d99678559ab`. Its release receipt binds source digest `e801932df5e9258b14144f6bd29efa7b966d6ed7c358967238bcd2d17d9d015e`, frontend `4646064a77882c6ef2e23236aaf54b55e1d70abb4654c429f0ad8247a3272b67` and dispatcher `2b742728bb96b9f0f2f9ca3631ee8a968491295e83b716161e396a8c280daf60`. The stable binary matched the attested dispatcher in digest and byte length `20261216T062259524Z-7601-yqftwc`. Seven tests passed through that stable entry, including MCP schema, MCP dry-run contract, a real current-graph task plan, root hygiene, fleet readiness, serve journal operations and Stage no-op in both languages. The two binaries and both activation records retained their original identity and bytes throughout the procedures `20261216T062420358Z-11401-sckizu`.

The separately held release from cut `a7be83fc35a4` ended before final linkage. Earlier attempts were interrupted by the Warden and the third stopped at the normal 4.00 GiB compiler gate with 3.98 GiB free `20261216T043656348Z-32232-sp0m0k`. The exact source cut was subsequently retired by its manager. Current recovery prepares a held current cut while retaining the authenticated local compiler cache. The older cut and active installed cut lack common retained provenance for an ordering claim.

[Native Stage](native-stage-coverage.md) now records exact offline Cargo, shared placement, atomic tree publication, repeat and cancellation results. [Native graph publication](native-graph-publication-boundary.md) records stream, language and report custody boundaries. [Native report publication](native-report-publication.md) records cancellation, caller behavior and shared writer evidence. [Native capacity shard admission](NATIVE-CAPACITY-SHARD-ADMISSION.md) records the source cause of observed capacity-trampoline promotions.

## Runtime adoption and CLI source boundaries

Managed release `20261216T063429738Z-20340-wd1vik` refused cut `4b5bf3683536` after disk admission because the CLI closure had 18,948 active lines, above its existing 18,500-line limit. Archive receipt verification, bounded transport, and executable publication now belong to `semio-framework-repo-runtime-adoption`. The library's callers pass typed cache installation and ZIP contracts using standard-library types. Selection, registry interpretation, localization, and progress remain at the CLI boundary. The original delivery transport and the existing fixtures remain under the same source owner.

The replacement capture `3e96b667587b30a658c63f3f394c81a5e002879443fee5a943eb5961d8d8bd45` sealed 184,662 files. Its Cargo resolver matched the CLI and adoption lock entries and independently repaired two missing test dependency entries for `semio-os-mcp-workspace` in the private cut. The same two entries were restored surgically in the live lock `20261216T064943667Z-40907-ss0xr1`. The replacement release `20261216T065039725Z-42009-0slbu7` admitted all 555 authored units and reported the exact CLI closure at 18,294 active lines. The normal compiler lane is `q0571dd`, with one job. The public verification waiter is `20261216T065122018Z-42788-p91w2c`.

The exact Rust download module passed five tests on macOS, with the locked serde dependency and its existing neutral URL fixture `20261216T065059732Z-42330-6gs7j7`. Cases cover loopback redirects, refusal of other cleartext hops, byte ceilings, cancellation of a stalled transfer, and the actual Python bootstrap transport. The independently evaluated Bun fixture suite passed 24 assertions. The installed frontend's public Cargo ingress declined focused package execution because its embedded contract predates the checkout. The managed frozen build verifies workspace integration.

After that cut sealed, the combined read-only process-spawn policy moved from an inlined CLI module to its own library. The typed facade owns policy validation, selected pathspecs, and verdict rendering. The CLI continues to own the registered Git process and progress handling. The real source census put live CLI at 15,209 lines across 88 Rust files, leaving 3,291 lines of headroom. It measured the separate policy at 3,224 lines across 28 files. Both binary entrypoint closures are unchanged `20261216T065437607Z-46705-zy5hui`. This refactoring is later than the current immutable candidate.

[Runtime adoption audit](CLI-RUNTIME-ADOPTION-BOUNDARY.md) · [CLI census](cli-source-boundary-census.md) · [Release recovery](signed-frozen-recovery.md)

## Launcher run-record checks

Native Go launcher run records now create each run directory exclusively with POSIX mode 0700, create the initial output file exclusively with mode 0600, and publish the record through a private temporary file in the same directory. The shared fixture checks permissions on POSIX and refuses to reuse an existing run identifier. Ticket references keep their existing visibility and file format.

The managed Go compiler initially refused the package because dependent tests referenced `seededHost`. The entry-contract conversion had removed the shared helper while version and workspace tests still used it. The restored test-only helper lives in the shared launcher harness, reuses the recording host and registry pin, uses a managed sandbox, and propagates fixture-creation errors through the test.

All five focused Go run-record tests passed `20261216T065717819Z-51318-ygkuri`. Nine version, language, runtime-handoff, and workspace tests that exercise the shared seed helper also passed `20261216T065846274Z-53980-ty8aqk`. The stable direct-script launch reached the TypeScript launcher test router without its required original process envelope. The retained [Go probe](go-run-record-probe.ts) uses the canonical Go overlay and the repository's issued test-execution context, so neither the compiler nor test resource policy is bypassed.

The policy facade's exact runtime-selector test consumed five neutral cases under Rust `20261216T065751179Z-52453-8spuf5`, matching the independent Python JSON result `20261216T065606507Z-49503-7ofyww`. Directive spelling, command ordering, escaped strings, missing executables, and absent Bun selection are covered.

## Native test-spawn ledger command

The native policy package now supports the existing `--prune` and `--prune --accept-new` routes. It verifies authored registry and runtime inputs, scans the direct listing through the physical checkout, and compares the current ledger against the digest captured before scanning. The workspace transaction handles atomic replacement, concurrent-write conflicts, retained predecessors, and progress during publication. Terminal cancellation stays active during both the scan and the transaction. An unrecognized prune option or unavailable custody refuses the mutation. The live ledger has not been used as a fixture.

The route precedence and runtime selection passed their exact mounted Rust tests `20261216T070735878Z-68777-sankli`. Independent Python oracles matched the five runtime inputs and six route inputs. The earlier neutral ledger fixture verifies exact replacement bytes against TypeScript and provides executable Rust coverage of the workspace transaction. A package test ties the registry scanner, prune selection, cancellation, publication, and conflicting-writer refusal together in a fresh disposable checkout. That package test awaits the managed release dependency archives.

The full canonical Go launcher suite ran successfully on macOS `20261216T065950074Z-56004-2r8gth`, with 125 test or subtest pass rows and no failures or skips.

## Live workspace and platform qualification

The signed stable entry's current checkout run of `repo verify root-hygiene --language=en` refused 14 top-level paths. Their timestamps predate this control-plane session. Three are tracked, one is ignored, and the audit did not establish the producers. The files are retained in place. The existing public smoke uses a disposable authored fixture and therefore does not imply a clean shared checkout. [Root hygiene custody audit](root-hygiene-custody-audit.md)

Rust, TypeScript, and the retained Go launcher now establish owner-only Windows run-record directories and files through their platform-specific custody APIs. The retained Go Windows amd64 target compiled into a verified PE executable `20261216T070845489Z-70561-3kbqrz`. The current Go suite, including the common ACL cases, returned 127 passing test and subtest rows with no failed or skipped rows on macOS `20261216T071302247Z-78685-gjmi6k`. Physical Windows ACL checks compiled and still require a Windows host. [Windows run-record ACL evidence](RUN-RECORD-WINDOWS-ACL.md)

The direct TypeScript file is a managed task entry and requires its issued invocation. The misleading source description has been corrected to the public `repo run @semio-tech/repo-launcher-go:test` target. The test router continues to enforce its original envelope. [Script ingress audit](managed-script-ingress-audit.md)

## Additional control-plane evidence

The frozen runtime-adoption package passed all 11 native macOS tests, including the actual installed Bun and the authenticated cached fleet ZIP `20261216T072458163Z-3437-7hvbr8`. The current tool-spawn package separately passed all four Rust package tests, including the disposable ledger transaction and restore ownership `20261216T071746791Z-87454-hiixdc`.

The authored source census passed on the Linux and Windows compiler configurations `20261216T072635212Z-7918-dho4ad`. Live CLI counts were 15,239 on Linux and 15,319 on Windows. The separate tool-spawn package counted 3,529 on both. The active frozen CLI remained at 18,284 and 18,364 respectively. These are source-admission measurements. Native platform execution is tracked separately.

The public Go launcher target ran successfully through Semio. It executed one task and exposed a substantial gap between package execution time, graph planning, and the blanket machine reservation. The explicit fresh native planner's current scope covers no-op targets, while the registered Go launcher test uses an authored script target. [Managed owner resolution](managed-owner-resolution-audit.md) · [Task reservation audit](go-single-task-reservation-audit.md)


## Second retained source cut

The direct selected-source planner now accepts the authored Go launcher script for an explicit fresh Semio dry run with dependencies excluded. It hashes the physical script, its project declaration, and its small Go module around planning. The tested private planner returned the official nested plan byte-for-byte against the verified current graph in 168.613 ms. The two public graph pointers retained their bytes and metadata. This measures dry-run planning. The full public Go target still includes execution admission and runtime preparation. [Go planner evidence](native-direct-go-script-plan.md)

The macOS terminal event harness passed four tests for preconnection launch, queued cancellation, removal of an Overview ready child, and removal of a selected task and its settled history. Removal and cancellation tests exercise both languages, with selection replacement required before another task becomes actionable. The harness linked the live core and terminal sources with managed release dependencies in `20261216T074504691Z-44508-xrle3c`. [Dashboard action evidence](dashboard-removed-task-selection.md)

The live snapshot verifier now identifies the checkout as the execution source when the snapshot supplied the plan and the checkout changed before verification. Four bilingual sentence cases matched Bun and Python and the disposable snapshot lifecycle verified the emitted change notice. Live and frozen policy scopes remain distinct. The latest locale test passed `20261216T074514313Z-44759-kjpg82`.

The managed second capture `20261216T074549043Z-45481-hcjh1c` sealed `d7ee2c92eb02df9b7d731a2e99024b70a10a03e00572249225a5e88f894c4875`, with 184,765 files and 1,863,235,097 bytes, held by PID 45538. The replay-placement check reopened that digest under the frozen-source authority `20261216T075128695Z-52466-3mxosj`. The held manifest, prune implementation and snapshot verdict matched the live bytes at observation `20261216T075128688Z-52467-jdg2z0`. Cargo lock settlement was private. The single differing package row observed initially also matched the live row on the next read `20261216T075145770Z-52764-uyp9m3`, during concurrent shared-worktree updates. No live lock write was made for this cut.

The earlier `3e96b667587b` compiler remains in flight while the second source stays held. A second compiler has not been started.

## CLI integration repair and bounded tool verification

The first managed candidate reached the full CLI compilation and failed because the native graph reseal caller omitted the registry argument. The same stale call was present in the second cut. The corrected caller forwards the already admitted registry and environment along with the observed cancellation. A whole-CLI macOS Rust metadata preflight passed against the managed release archive family, including the extracted tool-spawn owner and unified registry features `20261216T080217019Z-70347-1lwozc`. This is a closure typecheck before signed packaging.

The dashboard reconnect repair passed five exact-source terminal event tests `20261216T075956067Z-66485-zl5ojn`. A complete authoritative attach inventory can retire old daemon-observed sessions while retaining their local output. Pagination, unconfirmed receipts, and launches queued locally remain covered. A subsequent Start creates a new session. [Dashboard reconnect evidence](dashboard-reconnect-session-authority.md)

The native capacity shard probe passed 16 journal, 11 physical observation and 10 host headroom fixture checks against the independent Python oracle and managed shard-growth archive `20261216T075438450Z-57340-gm74lk`. Native schema routing, compilation reports, and cancellation passed 25 tests, with the explicitly marked live contribution export skipped `20261216T075603708Z-59845-w8ftcu`.

The native tools library now verifies pinned archives and executable receipts with bounded incremental hashing and chunk-boundary cancellation. Seven Rust tests and the independent Python digest fixture passed. The reusable library still needs the public setup coordinator's store and lease wiring. [Native tool verification](NATIVE-TOOLS-STREAMED-VERIFICATION.md)

## Corrected managed release

Repo retained cut `eb2b9c99a67a2300397c73bb9e39e4c2883744dc4ff24dd4838e3d8bbbfab3c9` at `/Users/ueli/.lv/o/3f08/c/eb2b9c99a67a` with 184,767 files and 1,863,249,027 bytes. The capture ran in `20261216T080140478Z-69334-903bsg` and holds PID 69343. The frozen graph callsite, reconnect fixture, and tool-spawn prune source matched the live bytes. The frozen lock includes the updated internal hash dependency for native tools and the separate tool-spawn policy package `20261216T080540297Z-75820-bacltu`. Independent source receipt verification matched all 29 dashboard, input query, and selected Go artifacts `20261216T080623691Z-77010-y0kd1m`.

The one-job managed producer is `20261216T080545506Z-75965-9owvh1`, lane `q6849b3`. Its public waiter `20261216T080550319Z-76126-ymsxop` runs the seven established suites and three scoped Go dry runs when the exact private release receipt is available. The private installer custodian is watching the same producer. The prior producer `q0571dd` never produced a deployable frontend. Its verified compiler unit outputs can still participate in the ordinary cross-cut unit cache.

The two earlier source preparation holders were asked to cancel after the corrected holder and compiler admission became active `20261216T080720892Z-78757-b7521l`. No source tree or compiler lane was deleted manually.

## Native fallback and listing latency checks

The latest fleet read reported zero eligible workers across 21 origins. Thirteen are retired, four are in setup, two have no readiness record, and two are under memory limits. One setup status reports a CLI compile error without enough source evidence to match it to the earlier local release error `20261216T081321894Z-91169-czpm14`. Local managed execution continues. The local Docker resolver has no executable, so this machine supplied no additional Linux device runtime `20261216T081310100Z-90782-my4z3k`.

Twenty public latency samples put `repo ticket list` at 152.1 ms median against its 50 ms budget and `repo interaction list` at 139.2 ms against 100 ms. Direct profiling isolated 120.314 ms in ticket action work for 851,684 stdout bytes, and 92.177 ms in interaction action work for 27,664 bytes. Goal listing action took 99.816 ms in the same run and session listing returned through its native handler. This identifies list work beyond the binary startup cost `20261216T081152761Z-88219-wi9d13`.

## Listing follow-up and release boundary

The reproduced ticket index race returned a cached ticket after its dated folder disappeared between enumeration and validation. The typed reader now retires unavailable days in serial and parallel listings, preserving order and cancellation. The Rust regression failed before repair and all four listing tests passed afterward. The same neutral fixture matched SQLite. The interaction projection separately avoids artifact ID work for empty rows. The live index snapshot had 3,934 ticket rows, of which 629 had recorded interactions. The full five-test GraphQL context suite passed against the managed release archive family. These changes are later than the current immutable candidate. [Listing performance evidence](listing-latency-audit.md) · [Ticket day race](listing-index-day-race.md)

The corrected q6849b3 release completed all 556 authored-source checks and emitted the complete Repo CLI archive without the original type error `20261216T082405866Z-7525-dniceg`. The two executable links and release receipt are separate acceptance boundaries. The last independently installed user entry still resolves to generation `53ec74f0dde0e4a1aa487e766fa29c5c2200d27a77b893897e322d99678559ab` and its stable dispatcher digest remains `2b742728bb96b9f0f2f9ca3631ee8a968491295e83b716161e396a8c280daf60` `20261216T081933810Z-585-oxfosp`. The public install script also publishes Green and native fleet artifacts, stages the replica daemon, and starts the graph service. The private qualification workflow exercises signed local activation without triggering those external lifecycle effects.

## Signed macOS receipts and follow-on custody

The corrected managed release `20261216T080545506Z-75965-9owvh1` finished successfully. Its signed private artifacts were independently rehashed as frontend `79df10b8d0b659575077fce01582cb66e5225bc66c02379979416eed338931f8`, dispatcher `8720263493f3936a7b61b6046bf269d63868db8623bdbfbd699bb2195be26f25`, and source receipt `4f205137c6a77d23556052144e860d1f2751c470df5abed0d1d2ccc45d8e66d8` `20261216T085040246Z-49806-tqrec9`. All ten receipt-bound public smoke cases passed. The three fresh Go planner runs completed in 126, 177, and 143 ms with unchanged graph pointers. The independent scope-bound public input query matched all 123 fixture bytes and required both native phases. Private activation recovered from interruption at both replacement boundaries using the earlier qualified installer driver. [Release qualification](qualified-macos-rust-release.md) · [Private activation](private-frozen-install-qualification.md)

The next immutable snapshot `39c037a69e1d2031c562e82861fa7822e1ea33e7b670f9a96d95bbc63c54b0c8` includes the native system-tool refusal, disappearing-day repair, smaller interaction projection, current graph reseal removal, and the managed receipt streaming implementation. Its six selected source and fixture hashes match the live working tree `20261216T085552581Z-56825-00l1dx`. One-job managed release `20261216T085558709Z-56934-nyxp8y` is compiling in lane `q2c399d`. Receipt-bound public, comparative listing latency, and installer archive custody checks are waiting on that producer. Current tool-tree cancellation and index replacement work occurred after this snapshot.

A public Go dry run and prior cache-skipped live test have separate scopes. The verified ordinary cache-enabled launcher task carries the authored `^default` input specification and issued script command envelope. The normal resident graph slice is deliberately narrower than the full sealed graph. The selected-overlay worker currently reaches its native-toolchain custody refusal, without the private view and authenticated scheduler handoff for a normal Semio run. The next parity check must compare its normalized direct slice, source observations, and cache footprint with the ordinary resident loader.

## Old source lease release

The q3 managed compiler lane had already retired under its storage owner. An independent owner audit found neither the installer-linked output nor a complete exact closure in surviving compiler storage. The q3 signed frontend, dispatcher and release receipt remain under private custody for comparative tests. No active process named the older source tree `20261216T091703426Z-1899-aiq83h`. The q3 source hold then exited through its normal cancellation and confirmed lease release `20261216T080140478Z-69334-903bsg`. The running follow-on source hold remains active.

## Next sealed source and lock correction

Repo captured `aa78272b1dbaf42ff388110c0d3053811390a478ef69857b32e81057c4555efc` under `/Users/ueli/.lv/o/3f08/c/aa78272b1dba` with 184,789 files and 1,863,292,842 bytes `20261216T092448791Z-23749-ab6o54`. Seven exact source and fixture checks matched the live ticket publisher, owned tool process and held-source graph guard `20261216T093146125Z-43436-vwbcot`. The two noninteractive proof invocations settled when stdin closed. The separate terminal-backed rebinding `20261216T093222623Z-44593-1no739` is holding the cut. The earlier q3 source was removed by Repo's snapshot owner during the new capture, after its lease was released.

Private lock settlement changed only the reactor jobs dependency list. Its live and sealed manifests were equal, and the receiving package was absent from both dependency sections `20261216T093514690Z-50258-70dcmf`. The live lock cleanup removed that one obsolete edge and was then byte-identical to the sealed lock `853f63df9cf856f5e1778570ade53ecb104afeec399f5d749dd92da9d565565d` `20261216T093540305Z-50790-0vcmgc`. The q4 one-job compiler remains the active release producer.

The current fleet readiness read returns 21 origins, with 13 retired, five in setup stages, two without readiness records, and one limited by memory `20261216T092048674Z-10657-vk09nf`. Local qualification continues.
