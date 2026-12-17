# Layout End-to-End Verification

## Current checkout

- `repo examples verify layout` exited 0.
- `repo fleet why-not-ready` reported no ready worker. The local repository commands were used for native verification and React startup. The existing rebind regression suite used the repository-pinned Bun directly after the managed test stalled in snapshot promotion.
- The first React dev launch and native check both stopped on the missing `holdRepositoryCacheStoreIdentityV1` export from the cache-store owner. Restoring the helper and its reader and maintenance call sites unblocked the React generated stage. The helper requires the same candidate identity before and after the custody proof and returns a retryable refusal on a change during proof. All three rebind tests passed. See [native-check-2026-12-16.md](native-check-2026-12-16.md).
- The React retry refreshed the catalog with 75 plugin crates and 158 playgrounds and entered session preparation.

## Previous verified browser run

The [December 15 persistence report](LAYOUT-RELOAD-PERSISTENCE-20261215.md) and its retained report record 11 passing steps in React. The exact newly minted frame and page IDs survived reload, and the complete frame and page ID lists matched. The same run verified editor windows, selection, undo and redo, and PDF, SVG and PNG output. The autosave effect remains in the current source. A fresh activation and browser run are tracked separately from that evidence.

The eight browser-folder autosave decision tests also passed with repository-pinned Bun on the live source.

The spawned-job authority test initially failed on the WGPU path because it required React’s `captureActorActivation(actorId)` call even though WGPU now passes its live UI route lifecycle lease. Updated the existing test to check each renderer’s real lease source while retaining the check that all ShardClient job calls take a lease. Both renderer cases passed in pinned Vitest.

## Current build progress

- React staging completed dependency synchronization and captured boot source 2bc56d1a7b0b. The application listener had not started at capture.
- Restored binary auxiliary-input handling in the owned process runner. The targeted managed suite passed all 13 tests, including actual byte and text delivery. See [LAYOUT-STRICT-20261216.md](LAYOUT-STRICT-20261216.md). A full current strict TypeScript result remains pending.

- The React launch exited during the descriptor-emitter build. Rust reported E0432 and E0425 for the missing `NativeRetirementDecodeControl` export from `semio_framework_value_native_owned::native_decoding`. The current shared source is being checked against the frozen snapshot before retry.
- The live-source Layout behavior and example contract suites passed 50 tests with the repository-pinned Bun. These exercise document edits, query parsing, drawing transforms, exports, and fixture shape through their existing cross-implementation oracles.

- All 104 tests across the exact 18-file Layout behavior inventory passed under pinned Bun. The separately run demo and example contract suite contributed 11 additional passing tests.
- The current exact Layout strict invocation detected ten errors in framework dependencies. Windows private-storage FFI now preserves the native 64-bit out-pointer as a bigint through memory reads, DLL calls and ACE offsets. A pinned Bun check passed with a real C-library memcmp oracle and a live native buffer on macOS. Win32 API execution remains unverified on this Mac.
- The Rust retirement imports in job context, receiving tests and replication now reference the existing owning crate directly. A fresh React launch is in progress.

- After correcting the Windows pointer types and the three stale host-capacity type fields/arguments, the exact declared Layout strict TypeScript invocation exited 0 with no diagnostics. The managed host-capacity driver and ancestor suites passed 25 tests.

The React retry captured source 861d195e03c6 and both job-context retirement references were checked in that source cut.

The descriptor emitter rebuilt successfully and published its Darwin artifact and receipt for the retry. React staging is now using that emitter to prepare boot components.

## Wasm declaration repair

- The current Layout guest admitted all 1,036 source units. Compilation then reported 16 errors in the app declaration crate on source 861d195e03c6. The app now declares and imports the existing tool-records, original-read and projection crates. The projection crate takes its reserved-job trait from the original-job owner. The original-job owner mounts the existing generic binary command and media construction and read modules. The action-to-command adapter remains in the app.
- The same frozen launch hit a capacity refusal on actor-input-wire before Rust ran for that unit. The unavailable fleet cache reported HTTP 503. I cancelled that launch once its compile failures made publication impossible and started a new launch from live source.
- The standalone native check on the older source failed on the already repaired retirement import. The next native run passed preparation and started compiling the two Layout test packages.

The next React launch captured source 1bcd00583186. Verified the snapshot contains the restored job-owned modules and direct app and projection dependencies.

The next Wasm build passed the restored imports and reached one remaining type mismatch caused by compiling the same tool-owner witness into two crates. The app now uses the canonical witness type and helpers from tool records.

The two-package native run passed the old job-context failure and reached Actor Pack. I cancelled it gracefully after more than 53 minutes of dependency compilation to release its 2.2 GiB reservation. The queued React launch then completed generated-input and browser-support preparation and entered boot components. The native run never reached the test cases.

The browser-priority retry captured source da73c87e43ab. Verified that the declaration imports ToolOwnerWitness from the owning crate and no longer compiles a duplicate module.

The warm retry reached source-witness verification but Cargo reported a 6,371-byte trace input while the checked physical cut and live file both had 6,564 bytes. The managed runner repeatedly refused the mismatch and restarted. I stopped that warm attempt and started the supported `repo dev playground layout react prototype --fresh-lane` route. See [the source-witness investigation](REACT-SOURCE-WITNESS-20261216.md).

The fresh lane compiled the app declaration successfully on source e6c46c93433b. It then reported three stale imports in the downstream reserved-job crate for the natural-source contract, time-travel action predicate and bounded tool fault. The guest has not linked or published on this attempt.

The downstream job, retained-command, reactor-app and instance consumers now import natural-source, time-travel and bounded-fault definitions from their owning crates. The public plugin facade explicitly exports the client-facing fault and time-travel predicate. The affected manifests already declare the required crates. Started a new fresh-lane build to verify the downstream fixes.

Source ce99aa0dde12 compiled past the reserved-job import errors. The next compiler diagnostics are further moved reactor and retained-command imports plus missing retained operation state fields from the earlier declaration split. These are being reconciled with the current operation owners.

Restored the original-read park, lifecycle demand and paid retirement checks along with the three fields in the retained operation owner, and moved five more reactor and operation imports to their owning crates. Cancelled the obsolete Wasm build after it showed both downstream compile failures and launched the next fresh-lane build.

Source 19278b3d2985 compiled beyond the retained-operation field and reactor import failures. The next gates are three reactor trait/caller mismatches and six reserved instance-render errors involving moved media helpers, projection receipt custody and original-host setup. The relevant owners are being repaired before another source cut.

The independent projection fixture oracle passed all seven schema checks and 28 SQLite cases. See [Projection Fixture Verification](projection-fixtures-20261216.md). The Wasm run for source 19278b3d2985 ended after concrete runtime-ops and instance-render compile failures and three resource admission timeouts. Runtime-ops and the media calls have been repaired in the live source. The projection receipt lifecycle and fresh browser acceptance remain pending.

The established WFC fleet repair for the same compiler errors restored ordinary reserved staging by removing unreachable projection staging. The live Layout cut now follows that repair. The generic projection declarations and receipts remain available for the unfinished projection transport. The managed MCP schema test passed 1/1 with 14 assertions. No app-channel wire code was changed. A fresh Layout React prototype launch is underway. The supplemental native runtime-ops check had started compiling but was interrupted to release its managed grant.

Fresh Layout source cut `a9a1da70f1b2` matched the current repaired render, dispatch, PluginApp trait and implementation files before compilation. It stopped before Wasm publication in the descriptor emitter prerequisite with E0609, missing `NativeRecordMatcher::metadata`. Retained pre-overwrite source supplies the matcher field, its initialization, and terminal and close custody checks. Restoration uses the current driver-owned `Settlement` type.

Matcher custody is restored in the schema owner and walk selector. The stored operation resumes before another frame is inspected, and close/terminal both require that metadata settlement has finished. Fresh React session 43889 is rebuilding the descriptor emitter and Wasm on a new source cut.

Fresh cut `4907e8100e76` contains byte-equivalent copies of the live matcher owner and driver, instance render and dispatch, and PluginApp trait and implementation. Descriptor compilation progressed beyond the earlier matcher error into the job, replication, store and UI crates. The build remains in progress under session 43889. The managed broker expanded kernel identity’s grant from 2063 MB to 2576 MB using the existing Layout reservation.

The descriptor emitter published from source `4907e8100e76` as artifact `cb0084e4db0ec59493edf76ed1aa7eb921c112075f3e67fef7ae962f34e80839`. The Wasm generation `wcT0XDl` admitted all 1037 source units and reached 641 compiled and 1876 reused. The host warden cancelled it (Cargo exit 143), and its full compiler log has no Rust diagnostic. The most recent fleet check found no ready worker. The next local retry is session 4588, launched with `repo capacity run --memory=3072 --jobs=1 -- repo dev playground layout react prototype --fresh-lane`. No listener or browser result was produced.

The managed retry captured `36597f41f9e7`, preserved all six repaired matcher and plugin files byte for byte, and reused the validated descriptor emitter. Wasm generation `wtVRevX` uses the 3072 MB outer grant. The component compiler has its own adaptive scheduler and initially planned five local jobs despite the one-slot outer grant. Its supported input `SEMIO_COMPILER_PARALLELISM` bounds that planner if another retry is required.

Wasm pass `wtVRevX` reached 863 compiled, 738 reused and 0 linked, then reported only six compiler-unit admission timeouts (inner status 75, aggregate Cargo status 101). There were no Rust diagnostics in the full pass log. Managed retry generation `wvCd6a4` automatically started against the same captured source, retaining successful units.

Same-cut retry `wvCd6a4` reached Layout descriptor, descriptor-diff and downstream host crates. It failed only on two compiler admission timeouts, for runtime-ops and instance-render. The next automatic retry `wHxlYKf` retained the same source and recorded five local compiler jobs. The next external attempt can use the compiler-specific parallelism limit if these same two time out again.

The third attempt `wHxlYKf` cleared the earlier admission stage far enough to report E0432 in the reactor exchange import of `EphemeralSnapshot`. Its sealed cut lacks `semio-plugin-decl-viewer-actions` under `semio-plugin-runtime-exchange`; the live manifest has the correct owning dependency. Fresh session 33005 uses `SEMIO_COMPILER_PARALLELISM=1 repo dev playground layout react prototype --fresh-lane`.

Layout session 33005 was interrupted on the user’s macOS memory warning. Cut `80b3f042dc07` contains the reactor exchange dependency and lock edge. The native descriptor was still building. The incident and the tested readiness, compiler pressure and grant-accounting fixes are recorded in [the memory incident ticket](../../../🌙️11/☀️27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/CODEX-PAUSE-DURING-LAYOUT-20261216.md). A fresh published guest and browser acceptance remain pending.

After the launcher promoted `83c3965a6c4e`, the guarded local launch exposed a missing manifest for the standalone native decoding retirement crate. Restored its manifest and framework workspace membership from the documented split and the current lock graph. An independent recursive Layout component check reached 634 manifests with no missing literal path dependency. The next guarded run passed generation planning and reached native storage admission, where the machine’s old mounted lease cache lacks the new directory backing `fixed.dir`.

The first directory-backed retry reached the host gate through the pinned runtime and encountered a separate admission ordering failure. The generated stage now runs under its own grant before the resident root joins the queue. The original source-run stayed serial throughout the retry and was cancelled while waiting on its own waiter. No newer browser result exists yet.

A rebuilt isolated launcher reached real directory allocation on the default macOS volume. It refused because the underlying APFS filesystem folds case. On an existing case-sensitive volume, an independent directory state passed lease birth, catalog generation and session setup. Later stages could still queue behind the root, so ordinary React now defers the root request until activation. This verification creates directory partitions in its own state and leaves active cache partitions in use by their existing owners.

Exclusive creation on the host showed `ß` and `ss` aliasing and `ﬃ` and `ffi` aliasing. The previous census missed both pairs. The shared census now preserves multi-character case mappings. Three tests with 61 assertions and 26 neutral Python fixture checks passed. The directory backend still requires a case-sensitive host on macOS until ingress can prove distinct intended names before touching the destination. [Darwin directory preflight](darwin-directory-preflight-audit-20261217.md)

At 23:26 UTC the case-sensitive run had compiled and published the font assets and native transpiler from its guarded one-job execution. The native transpiler built 106 units with 0.398 seconds of recorded compiler wait. The Layout descriptor emitter started next on retained source `c3ce7e8d1cd3`. Optional root lock settlement had flagged a stale registration for the retired native cache-GC in-use package. An independent source scan found no downstream consumer of that package. Removed its orphan root workspace, lock and build-owner entries. The affected retained cut records the earlier root diagnostic and continues with the selected workspace.

After the memory-incident repairs, the full declared Layout TypeScript behavior inventory passed again (104 tests across 18 files, 19.71 seconds). The exact declared strict invocation exited 0 after correcting stale process-signal and retired sandbox image references. The direct pinned runtime was used because the installed repo launcher is recovering from the shared storage migration. No fresh native component or browser verdict was produced.

The guarded retry captured `2056476c6c18` in 131 seconds and progressed through descriptor setup. Optional settlement had retained the captured root lock after the offline registry failed to resolve `governor`. The descriptor belongs to that root workspace. Its manifest bytes matched the live manifest when compared, while the two root lockfiles differed. At 23:39 UTC the compiler reported a generic manifest-anchored input observation and restarted the invocation. The existing immutable Cargo path can report a stale lock through that same status. The compiler cause was missing from the restart output. See [the Cargo source and recovery trace](FONT-CARGO-FETCH-20261217.md).

In the retry, root lock settlement succeeded inside cut `d6e9613667b9` and left the live lockfile untouched. The descriptor fetched the newly needed root-workspace archives and advanced into Cargo planning. Restart diagnostics now retain the bounded Cargo cause through nested typing and cleanup; ten focused restart and fetch-order tests passed with 102 assertions.

The descriptor admitted 520 source units and planned 605 compiler units. Once compilation reached `semio-framework-job-context-step`, Rust rejected two `NativeRetirementDecodeControl` references through the old `native_owned::native_decoding` path. Both live references now name `semio_framework_value_native_decoding_retirement` directly, and the root lock records the dependency already declared by the owning manifest. The same cut contained the dependency but still had the old imports. The run exited 1 without publishing the descriptor. Memory stayed calm through the observed compiler run, and the sampled growth grants arrived without waiting.

Run 6 captured `acb63377fd93` in 204 seconds, settled the root lock inside the copy and retained both repaired Rust files byte for byte. It reached native descriptor workspace selection while the warden remained calm. An independent Rust search found no remaining direct reference to the old retirement-control path in `framework`, `s` or `hub`.

At about 00:02 UTC the native compiler emitted the `semio-framework-job-context-step` artifact from `acb63377fd93`, clearing both earlier Rust diagnostics. The descriptor build remained active beyond that crate.

At 00:15 UTC the current cut published `semio-plugin-describe` after completing the 605-unit Cargo plan. The native executable is 15,738,616 bytes with independently read SHA-256 `7410bec9ededcbb7694ff3832b5b2752ac5048fcf2390da9f410e9a01c45e3fc`. Its publication receipt names the descriptor's Cargo manifest. No new memory alarm had been recorded by publication.

The descriptor's terminal profile records 412 compiled units, 178 local restores and 0.007 seconds of compiler-unit waiting. Physical publication and browser tool custody rechecks continued after Cargo compiled the executable. The [capture performance audit](native-artifact-capture-performance-20261217.md) found repeated display rows but did not establish that the custody checks could be removed.

Wasm generation `wvNila6` admitted all 1,037 selected source units and began compiling under the same retained cut. The private directory-backed compiler state is cold for this target. The unit wrapper uses a single admitted root, and the [cache routing audit](wasm-unit-cache-roots-20261217.md) found no governed local route to reuse the existing cache from the older mounted state during this run.

Run 6 exited 1 after the Wasm stage compiled 666 units in 3,007 seconds. The driver threw a secondary `diagnosticsPath.replace` TypeError. The retained Cargo stream independently identified the first failure as Rust E0432 in the docs-envelope staging jobs, where `crate::projection_mount` and `crate::projection_owner` were unmounted. Live application code now calls those projection methods, so the repair must preserve the current transport rather than remove dormant fields by analogy with an earlier cut. The host warden remained calm without a new danger alarm.

The docs-envelope crate now mounts its active projection owner, output and mount modules and directly declares `semio-plugin-mounted-owner`. The dependency edge was verified in all 179 checked-in Cargo locks containing docs-envelope. A direct reporter test verified that a compiler diagnostic is visible with or without a log path. See [the compiler diagnostic report](compiler-diagnostic-path-20261217.md).

Run 7 failed before capture when the native decoding retirement manifest and framework membership disappeared from the shared checkout again. The active implementation and consumer paths remained in place, so the exact manifest from `acb63377fd93` and its workspace entry were restored. An independent walk of 620 literal Hub Layout and descriptor dependency manifests then found no missing paths. Run 8 entered generated preparation with one compiler job once the previous guarded production promotion had finished.

Run 8 published all six JavaScript dependency scopes after a cold store synchronization. It then captured `06c5d039f1aa` in 97 seconds after three observations. The stored cut matches the live retirement manifest, the docs-envelope crate root with the mounted projection modules, and the repaired compiler diagnostics byte for byte. It reached component preparation using the private directory-backed state. The [dependency sync](run8-dependency-sync-audit-20261217.md) and [ownership verification](run8-active-replay-audit-20261217.md) reports identify the cost of the cold synchronization.

Run 8 then reported the specific Cargo fetch failure through the new nested prerequisite diagnostic. The retained root workspace again listed the retired Rust `semio-repo-cache-gc-in-use` owner, whose directory contains only the live TypeScript implementation and no Rust package. The live framework workspace also listed it. A Rust source and manifest search found zero consumers. Removed the two orphan membership rows and matching root lock record. Verified the manifest exists for all 967 root, 570 framework and 365 Hub literal members. Run 9 uses the same private state and serial compiler selection.

Run 9 reused the synchronized JavaScript dependencies and captured `c28958904423`. Its root, framework and Hub workspace manifests all passed the literal-member check. Cargo then reproduced the two earlier job-context retirement-control errors. The shared checkout had returned to the old imports and dropped the direct step manifest dependency and the root and Hub lock edges. Restored the direct owner paths and edges, then checked 13 related source and lock conditions together. Run 10 is rebuilding from a new capture, with those checks also scheduled against its retained checkout.

Run 10 captured `dc1bf2c123be` in 125 seconds after three observations. All 13 checks passed against its retained bytes. These include the job-context imports and manifest, the retirement package and its lock edges, the docs-envelope mounts and dependency edges, and the absence of the orphan workspace member. The separate lock reconciliation restored direct consumer edges for the Layout bridge and other workspaces with a complete verified dependency closure. All 187 checked-in locks containing the job step parse and retain its retirement edge.

Run 10 compiled `semio-framework-job-context-step` and advanced beyond the previous Rust errors. Disk monitoring found that the existing lane admission evaluated 90.1 GiB of declared-envelope headroom as free space on the 15 GiB volume. Source now clamps growth to physically measured availability. The focused case passed eight checks and an independent SQLite oracle. The active build still uses its previously captured implementation. See [physical growth headroom](run10-physical-growth-headroom-20261217.md).

The production idle-lane collector reclaimed 239,792,128 bytes from the completed `q066608` lane under a 512 MiB command grant. It declined `q7f91b3` and `q4caf9e` because their target destination custody markers were missing. The live lane, the shared unit-cache objects and the published JavaScript store were outside the operation. See [lane custody inspection](LANE-Q7F91B3-CUSTODY-20261217.md).

A native dry run against the separate old default Rust store identified six superseded component runs, fifteen compiler temporary files, two idle lanes and zero budget unit removals. The scoped apply completed successfully, removed the six runs (511.9 MiB) and retired 1,210 stale unit keys. The collector reported zero entries pruned for loss of an object and zero least-recently-used unit evictions. Physical free space on the shared volume rose to 2,159,296 KiB while the active Layout build continued against the private store. See [old cache reclaim audit](old-unit-cache-reclaim-audit-20261217.md).

Run 10 published the new native descriptor. Its terminal profile recorded 0.069 seconds of compiler-unit waiting. Before the Wasm pass, Cargo waited under its reclaim lease, budgeted 1.4 GiB of safe reclamation and subsequently reported 3.9 GiB available. The managed retry entered Wasm generation `wOEAmoY`. The source fix for future warm lanes publishes recipe-target custody before compilation and selects a separate marked target when an older produced target lacks the marker. Its focused fixture passed 11 assertions. The active run uses the earlier capture.

At 03:08 UTC, `wOEAmoY` emitted the `semio-plugin-instance-docs-envelope` Wasm compiler artifact from `dc1bf2c123be`, clearing the projection module failure from run 6. The retained reactor exchange manifest also contains the direct viewer-actions dependency required by `EphemeralSnapshot`. The warden reported calm with 7,349 MiB available and its last danger alarm remained 23:32:41 UTC. The Wasm component and browser were still pending.

The following Wasm pass continued through independent units after three diagnostics in two crates. The repaired progress reporter exposed the original typed-operations E0432 and E0433, including the owned compiler log path. Both fault references now use `semio_plugin_decl_tool_records`. The manifest exchange E0061 is repaired by forwarding the existing `state.commit_witness` from validated command ingress. The Layout bridge lock and its verified tool-records closure were reconciled along with related checked-in locks. The fixes await a fresh captured build. See [manifest witness dispatch](run10-manifest-witness-dispatch-20261217.md).
