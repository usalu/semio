# Native XLSX verification, 2026-12-15

The existing `base_io_laws` integration suite exercises physical workbook import and export, media type validation, ZIP composition, custom XML content types, and implicit cell coordinates. Its controlled import tests compare the decoded large-grid fixture against Calamine and a committed openpyxl witness, in addition to checking bounded work, progress, and cancellation.

The targeted `repo test-rust` request waited for launcher preparation, and a separate `repo cargo` run waited for machine memory capacity. Both were cancelled to avoid duplicate work. A single-job native Cargo fallback was started with the compiler launcher overridden. It compiled framework dependencies but ended with exit 143 before reaching the tests; no native test verdict was obtained. No codec failure was confirmed.

## Source admission repair

Managed standalone build cut `7178093d7779` refused the XLSX base crate at 4,015 active lines. The locale-aware cell draft parse and presentation group moved from `base/✏️editor/🦀️.rs` to `base/🧬️schema/💡️inferences/🔢️number-format/draft.rs`, registered and re-exported by that crate's `🦀️.rs`, with editor re-exports preserving its existing paths. The clipboard's existing boolean parser call is re-exported too. No behavior changes were intended.

`repo tools exec --light bun -- <ticket>/xlsx-advisory-source-census.ts` returned 3,902 active lines, 245,756 bytes, and 24 files for base; this script explicitly models wasm32/wasi/p2 without `test`. The host comparison `repo tools exec --light bun -- <ticket>/native-base-source-census.ts` uses `rustc --print cfg` with the same `readRustSourceClosureV1` counter: 3,902 lines and 245,776 bytes without `test`, versus 4,747 lines and 316,042 bytes with `test`. The `repo limits` result reports the latter because it selects the largest library or target closure, not the standalone production dependency closure. Cargo's integration target `semio-s-artifact-stdio-xlsx --test base_io_laws` compiles its base dependency as a normal library without `cfg(test)`; a direct base library test harness would select the larger test closure and remains over the gate. These are source-census observations, not a successful compiler admission or test run.

The unit cache's historical `base_io_laws` records show peaks up to 3,240,411,136 bytes, so a lower-than-previous memory reservation cannot be justified from those receipts. No current-source executable or receipt was proven. Run the exact managed test only after the standalone build finishes; let the capacity gate serialize it and retain the recorded peak's headroom.

## Compiler admission wait

The managed publication log shows a unit grow from 768 to 781 MiB, wait 37 seconds with no running broker units and 1,009 MiB of noncompiler work, then immediately acquire a further 1,009 MiB. The Rust `semio-build-scheduler` is the rustc wrapper: it sends an admit request to the TypeScript broker and later reports RSS and completion. The broker's immediate overhead growth branch skips entries that already grew, while its early queued rescue skips an `exclusiveHold` formed when noncompiler use exhausts the grant. After the progress threshold, the rescue tries growth despite that hold. The log does not establish when the overhead observation arrived, so both the initial and late-observation paths need coverage.

The focused regression models 768→781 MiB and 1,009 MiB of noncompiler overhead with measured host room. It failed before the fix and passes after allowing early rescue of the idle head when it already holds growth; running, serial, forced and concurrent-rescue guards remain. The test verifies both reservations are released on completion and cancellation aborts the pending overhead request and releases the first reservation. Existing refusal, timeout, guard and exclusivity regressions remain green. Run `20261215T210414696Z-46115-ctpzs9` passed 43 tests across overhead-livelock, parent, deadlines and growth, including the independent Python growth oracle. The host gate still decides whether growth is safe; the active publisher uses its earlier captured source and was not restarted.

An explicit `repo capacity run --memory=<MB> --cpu=1 -- <publisher command>` supplies a ledger-backed initial reservation, sized for compiler peak plus driver overhead; nested grant behavior must be checked before applying it to an already admitted command.

## Base library test closure

Run `20261215T212008454Z-66670-d83xgj` uses the compiler's source-closure reader on the host. The test harness has 4,747 active lines, 316,042 bytes and 38 files; the default limits are 4,000 lines, 262,144 bytes and 32 files. The 845 extra lines include editor main-window tests (409), viewer main-window tests (252), viewer tests (51), inline paid-cell tests (35), grid-field tests (33), demo tests (28), the viewport workload fixture (21), and 16 lines of test-only wiring or other code. Additional embedded test fixtures account for bytes and files, including the openpyxl workbook (5,108 bytes). The census input lists each increment.

This is a predicted real managed `repo cargo ... test -p semio-s-artifact-stdio-xlsx-base --lib` admission failure, not merely a `repo limits` warning: the relay captures the selected Cargo graph, source admission adds `--test` to the rustc cfg probe for a test unit, and refuses excess bytes/files before active lines. No managed build was run to observe the refusal. The root artifact's `base_io_laws` integration target uses the base library as a normal dependency, so it has the smaller non-test closure.

A clean candidate is to move public-behavior editor/viewer main-window, viewer and demo cases into separate explicit integration test targets, and move the grid-field law to the number-format crate that now owns its function. The private editor `array_engagement` test and `GRID_ROW_MARGIN` / `GRID_COLUMN_MARGIN` assertions cannot simply import their current `super::*` from an integration crate; keep a small private unit test or test the same behavior through public engagement and rendered-window outputs. The viewer test calls crate-private `render_xlsx_cell_value`; use its public presentation contract or retain that case with its owner. Recount each resulting target, including embedded fixtures and inline tests, against all three limits before concluding it fits. This is a proposal only; no source or manifest changes were made for the test closure.

## Light runner catalog mismatch

Run `20261215T233905284Z-94397-np25g8` reproduced the missing `fallbackTextV1` export; progress also imported the missing `reportLanguageTextFindingV1`. The progress renderer now uses the existing foreign key/value rendering contract in the error module for an unknown catalog or key. A language-neutral fixture covers both cases in English and German. A direct cached Bun run passed 40 progress and error tests. Managed light verification could not complete: run `20261215T233927009Z-94532-5d1k4z` instead encountered a missing `🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs`; its adjacent declaration, schema and tests exist. No trampoline code was modified.

Later, the live catalog gained `renderMessageV1`, `fallbackTextV1` and the finding sink while the shared-worktree callers were inspected. A direct import of the unit-cache entry then passed the original missing-export point but failed on a different missing export, `hostGrowthPastDeadlineV1`, imported by host-capacity `🔼️upgrade/🟦️.ts` from `⛓️hold-and-wait/🟦️.ts`. No cache job ran. The address suite loaded with the concurrent catalog but its strict missing-variable assertion failed: it received an unfilled placeholder instead of an exception (20 passed, one failed). The catalog, address and hold-and-wait sources were not edited in this investigation.

## Deadline growth export

The missing `hostGrowthPastDeadlineV1` was implemented in the hold-and-wait module. It computes the reachable memory after transient grants finish, counts persistent service footprint once per observed tree, and refuses after the deadline only when that service footprint accounts for the gap. A JSON boundary vector and SQLite verdict oracle supplement the existing starvation cases. The six focused deadline cases pass, including the actual bilingual upgrade refusal. The full starvation suite reports nine passes and one unrelated existing failure: its least-need case expects 6,657 MiB while `hostLeastMegabytesV1` currently returns the policy minimum of 512 MiB when no minimum is declared.

The unit-cache import now passes the missing-export point but still fails at `nativeImageForceDetachArgumentsV1`: the live image availability policy lacks `forceDetachArguments`. This separate image-policy issue was not changed; no cache job or compiler ran.

## Cleanup control import

The live native storage module imports the absent `withCleanupIssuedResourceControlV1` once, to retire a reservation after its pending operations settle. Retirement changes the durable journal and invokes the physical owner. The existing requested-control helper requires a live parent and inherits its cancellation and deadline, whereas accepted physical cleanup requires a token enrolled before effects and has its own body-drain and cleanup lifetime. Neither is a proven direct substitute for the missing helper. The ownership and cancellation contract must be reconciled with the active cleanup work; no production edit or test was attempted here.

## ISO 16757 workspace dependency

The model snapshot inherits `semio-s-artifact-norm-iso16757-model-catalogue`, whose package exists at `📸️snapshot/🧩️catalogue-model/📦️packages/🦀️rust`. The ISO 16757 workspace now explicitly lists that member and its workspace dependency path. `cargo metadata --offline --locked --format-version 1` completed successfully for the workspace with the local compiler wrapper overridden; the lockfile was already consistent. The managed `repo cargo` attempt could not start because its installed contract and checkout differed and the tool registry was not trusted, triggering a background reinstall. No build was run.

## Stored runner and cleanup issuance

Neither the live tree nor the available local sealed source snapshots contain an implementation of `withCleanupIssuedResourceControlV1`; only its storage retirement caller was found. The existing accepted cleanup lifecycle enrolls a token before effects, drains the body and uses a separate bounded cleanup signal. An ordinary issued control inherits the parent's signal and deadline, and cannot be substituted after cancellation without changing custody. The caller has no accepted cleanup token, so the exact safe issuance and lifetime cannot be established from the present source. No substitute was added.

Run `20261216T000918212Z-6437-zbwxa3` showed a bounded way to run a live source module through the stored tool: `repo tools exec --light bun -- -e 'const m=await import("./<live source path>"); ...'`. The stored generation `52c6e9096b1d` ran the named live catalog and observed its recently added `renderMessageV1` export. This does not update the stored repository CLI's command or option definitions, and a live module with broken transitive imports still fails. No sealed generation was edited.

## XLSX revision ownership and root grant

The deleted standalone anchor-revision crate was removed from the XLSX workspace member list, base dependency, command module and six Cargo lock graphs. The mounted array-command fixture now imports `ArrayAnchorRevision` from the existing reference-work module. Adding a dependency from commands back to reference-work would create a cycle; the unused command module declaration was removed instead. Native offline locked metadata resolved XLSX, VCS, Architect and Playground; Forms could not fetch an uncached Android dependency offline, and Hub reported its lockfile needs an update. Cargo on this machine rejected the alternate `--lockfile-path` option, so no unrelated Hub lock refresh was attempted. Managed `repo cargo` could not start because its installed contract and tool registry were untrusted.

The root command still called the missing resident grant reader. Its schema and table again define a 1,024 MiB retained playground root reservation and the owner exports the reader; root capacity enforcement remains in place. The missing export was reproduced before the change. All nine resident-server tests passed afterward, including a new JSON fixture and Python oracle. No heavy compilation or startup was initiated in this check.

## Superseded progress retirement

The closure scanner imported a missing pure `planSupersededProgressRetirementV1` while its schema, refusal messages, scanner and independent Python oracle remained present. The planner was restored to retain all living scopes or the newest scope when none lives, protect recently written scopes, and order eligible nonempty scopes oldest first. It validates the closed schema and unique identities. Existing scan lease and recheck logic remains in place. The focused test failed on the missing export before the change; afterward all three tests passed with 46 assertions, including nine JSON vectors compared to Python and filesystem checks for live, idle, busy, excluded and cancelled cases.

## Isolated playground generated-input stage

The birth launcher imported an absent generated-stage owner. Its replacement selects the existing full generated prerequisite scan or React catalog projection, runs it in an owned child with progress, timeout and process-tree cancellation, and validates closed request and bounded command-result schemas before the caller can issue capabilities. A language-neutral fixture checks both projections and forged command rejection; its focused Bun test passed one test and nine assertions. An invalid direct child request was refused. The held real launcher subsequently passed generated-stage and root build-source admission, then stopped at the separate missing `🤲️producer/📸️playground.ts` module; the remaining launch and XLSX journey are not verified by this result.

## Inactive publication held recovery

The recovery owner now requires a schema-declared `reset` or `held` outcome and refuses a held producer immediately using `InactivePublicationHeldV1`, a non-poisoning `CallerAnswerV1`. It never calls the opener or retries the held reset. A JSON fixture and SQLite/Ajv oracles cover successful reset and held outcomes; the focused managed Bun test passes with ten assertions, including a subsequent issued operation on the same control. After the reset adapter was updated, the full managed recovery suite passed eight tests and 802 assertions, including the canonical factory and existing inspection retry cases. No physical reset or destructive test was run.

## Frozen snapshot backup suffix

The frozen owner imported its backup suffix from the snapshot root, which no longer exported it. It now imports the existing suffix from the lane-store that reserves and prunes the same backup. The existing lane test imports its pruning and lease functions from that owner as well. The focused writeback test reproduced the missing export before the change and passed afterward (one test, six assertions); the language-neutral backup pruning and suffix preservation cases also passed (two tests, 20 assertions). No source exclusion or confinement rules changed.

## Native Cargo trust diagnosis

With `SEMIO_REPO_SELF_REINSTALL=off`, the native ingress `repo cargo --store=shared --configuration=prototype -- metadata --offline --locked --no-deps --format-version 1 --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/📦️packages/🦀️rust/Cargo.toml'` refused the checkout tool registry before launching Cargo. The live registry is parseable JSON with 38 tools. Current Rust registry execution code validates the live registry against the compiled operational authority, allowing only validated descriptions and capacity-rule changes; `repo tools setup all` cannot update the compiled trust anchor. The authored remedy is `repo run repo-mcp:install` after the current source can be sealed and promoted, then the managed integration command with `--store=shared --configuration=prototype -- test --manifest-path <xlsx manifest> -p semio-s-artifact-stdio-xlsx --test base_io_laws` once the competing build finishes. The earlier reinstall log reports a blocked live promotion; this was not retested as a full install.

Separately, the current native test-file planner embeds a compact registry receipt whose 94,777-byte, `5e4dddf094b21bd43d546c6f0e66bc3f39406cf99bc4ada52bacdfbc561681c1` hash does not match the live registry's 99,939 bytes and `ce3294e198bb0c49238d665c2a23ce8871e285b7acd2869a9b17c0d0afba4ba5` hash. Its generator is `🧰️framework/🔨️modules/🏃️process/🧰️tools/🗜️runtime/🟦️.ts`; this affects that planner's separate exact-receipt check and should be reconciled before rebuilding the native planner, without treating it as proof of the ingress mismatch's specific field. No compiler was run for this diagnosis. A preliminary `repo cargo --version` unexpectedly spawned automatic reinstall; its two processes were terminated before a compiler appeared. Future probes disable that auto-reinstall explicitly.

The compact registry has since been regenerated with its canonical managed Bun generator. The existing focused suite failed both tests before regeneration and passed both afterward (six assertions). Independent Python verification agrees on the 99,939 bytes, 38 ordered tool IDs and SHA-256 `ce3294e198bb0c49238d665c2a23ce8871e285b7acd2869a9b17c0d0afba4ba5`. The native binary still needs the separately deferred rebuild or trusted install; no compiler or install was run in this step.

## Replica sidecar retirement policy

The sidecar schema lacked the `Retirement.const` table read by both TypeScript and Rust. The existing shared nine-case fixture specifies the complete matrix: stop starts under neither retired state, run starts under both, and execute-only starts under a retirement record but not held synchronization; all modes start with no retirement. The table and English/German descriptions were restored accordingly. The pre-change text test failed on the missing table; afterward the shared fixture passed 100 assertions and the bilingual text test passed 20. The independent Python oracle had no `starts` case, failed on these inputs, and now independently agrees with the fixture (two assertions). No live sidecar, retirement or deletion was invoked.

## Held S preparation replan observation

The held S log shows one replan after update and locked fetch because the captured SHA of the Semio workspace `Cargo.toml` changed. This is a manifest-content recheck, not the lockfile reconciliation itself; the log does not identify the writer or prove a self-induced cycle. The next pass completed its locked fetch and continued recipe validation without a second replan at the time checked. The observed manifest held SHA-256 `95416977381aeb4161b73ad059a51d3eb1a1abba16f8fca498c43ec0e4f6de12`, size 57,058 and mtime 01:51:34 across two checks.

The canonical retained path in `playground/📸️prepared/🟦️.ts` uses `withRetainedPlaygroundPreparationOverlayV1` and passes its issued `{cut,overlay}` to the Cargo batch when `sourceCutDigest` is present; the ordinary path prepares in the live workspace before capturing the cut. The retained path depends on real issued cut and overlay custody and is not an in-flight bypass for a changed manifest. No build or source edit was initiated by this investigation.

## Native installer flag preflight

The active managed install passed source quiet and module promotion and entered the neutral build child and snapshot copying. The earlier auto-reinstall log contains only `Unowned Cargo compiler configuration flag` and reference `b8553092`, with no token or origin header, so its specific cause cannot be established or claimed repaired. The current TypeScript admission owns a typed refusal with the flag, owner and schema path and admits only explicit declared flags; the ingress captures effective Cargo configuration as JSON and rechecks its issued immutable view. Whether that precise old failure recurs remains unverified until the active build reaches admission. The prior unit-cache missing `measurePhysicalVolumeV1` export now exists in its GC owner. No second installer or compiler was started.

## Retained replay image and overlay ordering

The retained replay held an exclusive short overlay lane when `withRepositoryCargoPreparationV1` entered `withRepositoryCompilerStoreV1` and requested the Rust fixed-image shared lease; the order guard refused the wait after 15 seconds. The overlay's `snapshotLeaseTakeV1` remains held until its consumer and physical cleanup complete. Merely waiting for an image and releasing it before taking the overlay leaves a race.

The existing `withRetainedRepositoryCompilerStoreV1` can acquire the same invocation/workspace/mode store before the overlay and lets later compiler-store calls reuse that live owner through async-local custody, rechecking storage; this would make the conflicting wait happen before the lane is held. A lexical wrapper around the whole retained overlay also holds Rust storage throughout serving and could starve exclusive maintenance. `openRepositoryCustodySessionV1` has an explicit `run` and `close` lifecycle and may allow the store to be entered before overlay and released after preparation, but that composition must prove overlay control refinement, cancellation, and closure before use. This was read-only analysis; no lease, daemon or build was changed.

Further inspection found that the session's current `close` swallows the owner's teardown rejection despite its existing test expecting propagation. Also, sealing the proof retains the overlay control while session `run` restores a separately issued store context, so their refinement and cancellation must be tested. More decisively, closing after preparation alone does not remove this ordering hazard: the later component driver (`🧩️driver-stages/🟦️.ts`) and on-demand serving materializer (`playground/🧩️demand/🏭️producer/🧱️materialization/🟦️.ts`) also open the compiler store while the overlay is live. A safe complete repair must coordinate those owners and the maintenance lifetime; no caller or lease policy was changed in this investigation.

## Native schema matcher compilation

The managed install failed E0425 because `NativeRecordMatcher.metadata` referred to nonexistent `drive::Settlement`. The exact two-line fix independently documented in `LAYOUT-PLUGIN-END-TO-END/SCHEMA-MATCHER-SETTLEMENT-20261216.md` had not reached these live files: retain the optional metadata operation itself and adjust its selection destructuring. A search found no assignment of `Some` to the field, so the removed tuple member supplied no settlement state; existing metadata lifecycle logic was not otherwise changed. A light source-contract check failed before and passed after the repair. The peer report records a passing managed check of the schema crate for the same fix; this turn did not recompile it, so the fresh held build remains the integration verification. The current matcher and walk hashes are respectively `f66abe58edfd5ffe21db4ec7c74a687386187f90087395dfbd0912feaa1697ec` and `198da00d4ea06d16ad79c3bcd4dd73355fe49986b990e5438ef6e98b629841fb`.

## Compiler growth preview

The unit-cache wrapper polled a read-only broker preview for 60 seconds before it submitted the real admission; the preview cannot request growth. An idle broker can now report `growthNeeded` when its predicted unit plus observed non-compiler usage exceeds its live parent grant and growth is available, with no running, queued or asking units. The wrapper then proceeds without a compile slot to the real scheduler admission, which remains solely responsible for requesting growth and applying refusal, cancellation and queue rules. Normal contention keeps the ordinary wait. Both new focused tests failed before the change. Afterward the headroom wrapper suite passed six tests (19 assertions), growth suite five (20), running-unit guard one (four) and existing probe suite four (23); the neutral numeric fixture is checked independently by SQLite. No compiler ran for this change.

The current replay's root process started before the fix and statically imports the descriptor-emitter/native admission graph; its in-process broker should therefore remain old. The unit-cache wrapper is content-sealed when a compiler store opens and could separately capture newer tooling. Both ends must support the new response, so this running replay is not proof of the fix; a later command can reuse the same accepted product source cut while loading the newer managed implementation.

## Private overlay ownership investigation

The short `o-<random>` overlay currently uses `snapshotLeaseTakeV1` in the shared snapshot namespace. Its owner marker is checked under `withSnapshotLeaseMutationV1` by snapshot base-retirement and orphan collection. The existing stage writer's physical `overlay.lock` guard is used only for `st-*` stage overlays and is not recognized by those snapshot collectors, so it is not a safe drop-in for this marker. The generic lane lease is taken nonblocking, but the inspected code does not establish that all collectors respect its marker: disk-recovery `land-overlays` scans direct base children and its `landOverlayBaseLockedV1` checks only direct lock records, while the short overlay's marker is under `s/`. Its age-based scan does not specifically exclude `o-*`. This is a potential active-overlay retirement gap, not an observed deletion. A private guard solution must reconcile these collectors and test PID reuse, collision, active versus crashed owners, cleanup and concurrent whole-base retirement; no custody or lease-order policy was changed.

The disk-recovery collector now recognizes the existing snapshot owner marker for exact `o-` plus 12 lowercase hexadecimal names, skips live owners before traversal, and takes the same nonblocking snapshot custody through actual deletion to close the selection race. Expired unowned overlays stay eligible; dry runs do not acquire a lease. A neutral four-case fixture and independent SQLite verdict cover a live owner, an abandoned owner, a new owner racing selection, and an ordinary directory. The simulated managed test passed one test and 13 assertions; it did not run physical garbage collection. The overlay's own guard and lease policy remain unchanged.

## Admission protocol declaration

Adding the `growthNeeded` wire field changed the running broker's annotation-free schema digest to `5a20797ecfb42382308dcd195252d547ec1e47fdb81d2f3d03a161171514b24c`; the scheduler manifest still declared `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84`. This was a missed companion update in the growth-preview change. The existing protocol parity suite reproduced the mismatch in two failures before the scheduler manifest was corrected; afterward all 17 tests passed with 27 assertions. Independent Python canonicalization and SHA-256 also agree with the new declaration. The component driver intentionally projects the scheduler manifest from its held source cut, so the existing cut with the old declaration remains incompatible and a fresh capture is necessary. No comparison or admission rule was weakened.

A later peer rewrite of the matcher and walk restored the nonexistent tuple member, and the next held build reproduced E0425. The current source was re-read: `metadata` still starts `None` and is only checked/read, with no `Some` assignment or `Settlement` definition. The same two narrow type and destructuring edits were applied again without changing the peer's other code. The light source check failed before and passed afterward; no Cargo build ran. Current matcher SHA-256 is `e46db48709205df9ce01196f1e01c6975f29c18da824359d7aad1223ae71b65c` and walk SHA-256 is `b4197288df984c8c44198f1276e9433055035dc0a00b77f7ffb1540f20bc5b2f`; shared-tree changes may supersede them before a new cut.

## Detached uploader working directory

The detached unit-cache fleet uploader previously set its cwd to the unit-cache root inside the Rust image, so an offline worker could keep that image busy indefinitely. Its spawn options now use the user home via the portable `node:os` API and require an absolute cache root; the existing absolute `--root` argument, spool registration and retry/pickup flow remain intact. A neutral JSON fixture and no-network real child verify the child's cwd and root argument; the focused test failed before and passed afterward with seven assertions. No fleet action was run.

This removes the observed macOS cwd pin. It does not establish that active spool I/O leaves the image detachable. The JavaScript entry is sealed under the unit cache and may be read from that image, and Windows can run a compiled wrapper there via `process.execPath`; no platform-wide claim about executable or script mappings is made. The change was made after the held source cut was accepted, so that running cut may retain its earlier uploader implementation.

## Canonical publication widened demand

The held emitter failed E0599 because the publication caller used `ArtifactStoreCanonicalOwner::widened_demand` while the live trait and hash cursor had lost the companion implementation. A prior peer recovery report records the intended behavior: the hash cursor widens only copy credit for a chained window, using the same clamped window as its work quote; narrow, ready and closing states keep the original demand and capacity, release and depth remain unchanged. The trait, cursor quote and owner forwarding were restored. The existing native wide-versus-narrow digest law was updated to use the quoted copy credit; a light source contract failed before the change and passed afterward. No Cargo compile or native runtime law ran in this turn. The prior peer report records a successful descriptor build with the same intended law, but the current shared-tree implementation still needs the fresh held build to verify it.

Immediately before the next capture, the obsolete matcher tuple had reappeared again in the shared tree. The same narrow type/destructuring repair was reapplied after confirming the field remained unassigned; the combined light check then passed for both matcher and widened-demand symbols. Current matcher and walk hashes again match the preceding recorded `e46db487…` and `b4197288…`; a concurrent writer can still supersede them. Native compilation remains outstanding.

### Descriptor emitter link growth warning

In `xlsx-held-full-s-widened-dec16.log`, the final-link admission predicted 4096 MB, the configured native final-link floor, and grew its 1024 MB grant by 3072 MB. Its queued overhead rescue then requested a total of 6144 MB, combining the 4096 MB prediction and the observed non-compiler footprint. The additional 2048 MB request timed out after one minute under host capacity accounting; this warning is not a compiler failure. The following Cargo artifact and completed 603-unit build show successful compilation. No estimate or safety policy change is supported by this warning alone.

### Managed XLSX test routing

The project target `@semio-tech/stdio-xlsx-rs:test` forwards arguments, but its artifact package provider selects five packages and `runRepositoryCargoTests` calls `runNativeCargoTestsV1`, which spawns the installed `repo cargo test`. It does not avoid the stale native registry. The separate `runAdmittedExactCargoLawsV1` TypeScript provider owns exact executable receipts and a compiler lane, but the XLSX package has no existing command invoking that provider for `base_io_laws`. Its precise desired group is package `semio-s-artifact-stdio-xlsx`, test target `base_io_laws`, law `controlled_import_tests::the_decoded_grid_agrees_with_calamine_and_the_openpyxl_witness`. An owned router command would be required to expose that existing API; no build was started.

### Component driver overhead

In the widened held run, initial Wasm component units requested about 4.5–4.7 GiB total: the broker adds a small unit estimate to about 4.28 GiB sampled non-rustc residency. `component-pass` observes its own RSS plus direct Cargo-child RSS via `ps` and the broker retains the recent maximum. The first growth completed in 5 s, the next in 21 s, and a later request timed out after 60 s and ran alone. The scheduler has a GC hook for queued tickets and the fleet uploader owns a separate GC/shrink helper; neither is an established reclamation boundary for the live component driver. These logs do not establish how much residency is reclaimable heap. No runtime mutation or compilation was initiated by this investigation.

### Bounded reuse of denied overhead growth

The broker now remembers an actual non-cancelled optional overhead-growth timeout briefly and reuses its existing serial fallback for an eligible idle unit only when the parent grant is unchanged and the new required total is at least the denied total. The expiry is the existing overhead timeout. True compiler growth, strict links, fleet placement, active compilers, physical checks and cancellation remain under their existing rules. The regression first failed with two identical host requests and then passed; the focused suite passed 11 tests and the existing deadline and parent suites passed 18 tests. A SQLite numeric assertion independently checks the overhead condition. No heavy build was run.

The recorded non-rustc maximum has a ten-second sample window but pruning only happens on a new sample. If telemetry stops or every sample loan expires, an old maximum can persist; the live log alone does not establish whether that explains the observed discrepancy with the later process snapshot.

### Ticket-local exact law invocation

A light probe through `repo ./<ticket>/xlsx-exact-law.ts probe` reached the script but `receiveScriptProcessInvocation` rejected it: `Original parent Script process invocation required`. The launcher did not supply the issued process envelope. Repository build graph membership deliberately excludes ticket paths, including ticket `📋️project.json` files (`🏗️build/🕸️graph/📥️load/🧪️tests/🚫️excluded-membership/🟦️.ts`), so a ticket-local project cannot obtain an ordinary `repo run` task capability. The temporary unlaunchable probe was removed. The existing exact law provider requires an already-issued invocation and compiler control; no fabricated capability or heavy law was run.

### Descendant synthetic grant accounting

The current root observation proof records only root PID and birth, boot, measured bytes and an exclusion-scope hash; it does not identify sampled process births or sample time. Current ancestry and an empty exclusion hash do not prove a specific child was in that sample, especially across attachment or reparenting. The unadmitted-root scan already excludes descendants of live grants. Separately, `claimGrowthWardenV1` passes intentional excess-memory claims through the same adoption function and records them as `unadmitted-run`, so that operation name does not distinguish an excess booking from a duplicated whole-tree charge. Both TS and Rust gate readers implement accounting. Suppressing a child row from the existing facts would risk losing a needed independent reservation. No accounting change was made; a safe cross-language change needs per-observation measured membership with process births, fresh ownership/lifecycle and a distinct excess-claim contract.

### Verified paged archive transfer compile error

The held Wasm cut failed `semio_plugin_instance_app` E0308 at `plugin-app-impl/🦀️.rs:859`: `new_paged` expects `DocumentArchiveParentPages`, but received `VerifiedDocumentArchiveParent`. The verified ingress owner exposes the consuming `into_pages()` method returning exactly the required type; the live caller now invokes it only after the existing yield, cancellation, fuel and retained-grant checks and after reading the verified SPR length. The existing reactor retirement path uses the same ownership conversion. Source contracts were checked directly; no Rust compilation was started while the shared build was active.

### Current native installer readiness

The active promoted native frontend is generation `b9ea03ffe8b0240bdd6f6e8a3867ad972ba225e0b704c45dcfb25f0551616d13`, SHA-256 `3f0c3741dd4ae5b1ad7f14d7736ea82ce91961ccb940db56cc64d465e9f15604`, with December 15 release-source receipt `726de0ab8229c67e96b3520021c2ef4f8069faf55289fb2af6669b340bc43316`. The December 9 executable is its outer dispatcher. The last managed native install failed before publication on `drive::Settlement`; the newer descriptor emitter does not produce a repo CLI binary. A fresh no-reinstall, offline, locked Cargo metadata probe against the XLSX manifest still fails immediately because the checkout tool registry is untrusted. No compiler was launched.

The canonical `repo-mcp:install` target depends on its release build; cache hits might reduce work but successful promotion cannot be inferred from the emitter. After the active build is finished, run `repo run repo-mcp:install --language=en`, then `repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-stdio-xlsx --test base_io_laws controlled_import_tests::the_decoded_grid_agrees_with_calamine_and_the_openpyxl_witness`.

### Named placement export repair

The blocked sealed implementation named two missing exports in remote-operation placement. Both were absent from live source; a second fleet-status caller also imports the resolver. The owner now implements exact-name precedence and unique whole-dash-segment case-insensitive suffix resolution according to its existing eight-case language-neutral fixture, and emits sorted, distinct names using bilingual labels in the placement schema. A focused import test failed before the repair and passed afterward; the new tests and existing fleet-ranking suite passed 10 tests / 64 assertions, including independent SQLite checks. No fleet operation or heavy build was run.

### Fresh preparation lock conflict

The held full S launch encountered `workspaces.cargo.prepared-lock-changed-during-held-callback`. Fresh-cut preparation previously mapped only the manifest-change class, so this typed `failed` lock-change refusal escaped. The retry mapping now recognizes that exact code and qualified key as the existing issued cut invalidation. It leaves the held preparation cleanup and compensation in place, the outer `!workStarted` retry guard unchanged, and the retained-cut path outside this mapping. The regression failed before the change and passed afterward; the focused and prepared-cut suites passed 13 tests and 515 assertions, including unrelated errors and cancellation, with a SQLite check of the matching predicate. No build was started.

### Held preparation lock churn investigation

The preparation batch acquires selected workspace leases and nests `preparedPair` callbacks; each pair runs an owned `cargo update --workspace` and locked fetch when its receipt requires renewal, seals the resulting lock hash, and checks that hash after its callback. The batch also checks every held lock before source capture and replans if an earlier selection was invalidated by a later one. In the browser retry log, owned Cargo update added 13 Hub packages; a later live process inspection observed `cargo update --workspace --manifest-path 🌎️hub/Cargo.toml` directly under the fresh launcher. This establishes that preparation itself does update the lock, not that it caused the later held-callback change. For the actual `s --source-cut=xlsx` request the separate `stdio-xlsx` capture lock-settler branch is not selected; capture and pending seal compare source data and do not synchronously run Cargo update. The error indicates a lock change spanning a held callback, but the available log does not identify its writer or establish an internal race. No custody or accounting edit was made.

### XLSX anchor revision compile repair

The held c8e09427 Wasm cut failed E0432 because `array-creation-work.rs` still imported the obsolete standalone anchor-revision crate. An included mounted-store fixture used the same stale name. Both now import `semio_s_artifact_stdio_xlsx_base_reference_work::array_anchor_revision`; the base manifest already owns that dependency. The canonical reference-work library had lost its public module declaration during shared-tree changes, so `#[path = "anchor-revision.rs"] pub mod array_anchor_revision;` was restored. The anchor file uses dependencies already declared by that manifest. A targeted source check verified the actual lib path, module declaration, both public types and absence of old crate imports throughout XLSX. The old orphan crate files reappeared in the shared tree but are not workspace members or dependencies and were left alone. No Rust build was run.

### C8 matcher and widened demand comparison

The canonical store widened-demand trait and its publication caller both match the accepted c8e09427 cut byte-for-byte. During inspection the live native schema matcher again acquired the obsolete `drive::Settlement` tuple while its drive module had no such type; the companion walker also reacquired tuple destructuring. The two precise expressions were returned to the accepted C8 forms. Immediately after the edit, both entire files matched C8 byte-for-byte: matcher SHA-256 `e46db48709205df9ce01196f1e01c6975f29c18da824359d7aad1223ae71b65c`, walker `b4197288df984c8c44198f1276e9433055035dc0a00b77f7ffb1540f20bc5b2f`. The XLSX anchor module declaration remained present. No build was started.

### Signed green-generation owner split

The blocked implementation imports five green-generation helpers from a newer publication client, but the live green-generation owner and its receipt schema contain neither the required signed-receipt contract nor dispatcher fields. The accepted c8e09427 cut has the same older owner. The client explicitly verifies fleet signatures and dispatcher identity, so aliases, stubs or reverting the caller would weaken admission. This requires a coordinated schema, signed producer/verification and payload migration; no production edit, installer, fleet publication or build was run.

### Puzzle owned serializer factory

The held Puzzle renderer failed E0560 because its JSON factory still initialized the deleted `id` field. The canonical `OwnedSerializerFactory` declares only `demand` and `admit`, and identity compares those function pointers; the Puzzle JSON route registers the factory unchanged. The initializer now supplies exactly those two fields. A multiline source scan across S, framework and Hub found no remaining initializer with an `id` field. No compiler or build was run.

### Pre-capture repair recheck

The matcher tuple, canonical store widened-demand method and verified archive page conversion had each been overwritten again by shared-tree changes; all three previously confirmed repairs were reapplied narrowly. Matcher, walker and store owner immediately matched accepted C8 byte-for-byte; the archive owner kept its concurrent additions. XLSX anchor module declaration and both repaired imports remained present. The live XLSX CLI scope test passed one test and ten assertions. No build was started.

### Borrowed Store snapshot owner

The held 49cb NodeGraph renderer failed E0599 at three projection-pack calls because `StoreLive::snapshot_owner_ref` was absent. The store already selected either `self.current` or the durable-group `root.current` for `snapshot_owner`; the restored accessor borrows the same `Arc<P>` using the same lazy branch and does not clone it. The projection APIs require `&Arc<P>` and the identity check compares its pointee. Source checks confirmed `root.current` is `Option<Arc<P>>`, all three callers resolve to the restored name, and the matcher/store widened-demand repairs remained present. No heavy build was run.

### Scheduler wire digest after shared edits

The held e591 cut and live admission schemas both canonicalize to `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84`, while their scheduler manifests declared `5a20797ecfb42382308dcd195252d547ec1e47fdb81d2f3d03a161171514b24c`. Shared edits removed the prior `growthNeeded` headroom field and the corresponding broker/scheduler implementation; the current live source emits the older wire. The live manifest now declares the independently computed actual digest. Before the change the existing protocol suite failed two manifest checks; afterward the protocol and selected-scheduler suites passed 22 tests and 57 assertions, including rejection of differing generations. The e591 cut was not edited and cannot pass this guard without a fresh cut. No heavy build was run.

### Final prerequisite continuity

A read-only source check found the borrowed snapshot owner, schema matcher and walker, widened-demand store methods, verified archive page conversion, XLSX anchor module and Puzzle two-field serializer factory all present. No repair or build was needed.

### Transient guest-job compile environment

The held adca source had one `option_env!("SEMIO_DEBUG_GUEST_JOB")` guarding a diagnostic log in the original actor failure branch. That conditional log was removed without changing failure ownership or the compiler-environment admission policy. The actual Rust source environment scanner still rejects the retained adca file for that exact key and accepts the live file with an empty reference set. A workspace scan found no other compile-time `SEMIO_DEBUG_*` macros. No build was run.

### Pre-capture continuity after adca

Read-only checks confirmed the borrowed Store root, matcher/walker, widened demand, archive conversion, XLSX anchor export, Puzzle serializer factory and removal of the compile-time guest debug macro remained present. No changes or build were needed.

### Held-lock catalog rendering

The held-lock race path called a workspace refusal whose English/German catalog key was missing, so rendering threw `LanguageTextError` before the typed retry could receive it. The exact catalog row was restored. A focused regression first reproduced the missing key, then passed actual bilingual rendering and the real workspace refusal through the issued retry mapper; all three retry tests passed, including cancellation. No build was run.

### Early growth and timeout reuse restored

The held d29 broker omitted `growthNeeded` from idle headroom replies although the existing wrapper handles it without acquiring a compile slot. The neutral preview test reproduced this mismatch. The schema and broker again expose the flag only when a growth port and parent grant exist, estimated unit plus measured driver overhead exceeds that grant, and no unit is running, waiting or requesting admission. Probe remains read-only; the actual admission owns growth, cancellation and physical checks. A separate red-first test covers a small unit whose overhead drives the need, and another covers pending growth ordering. The timed-out optional overhead refusal reuse was also restored with its original bounded, same-grant, idle, non-final conditions. The overhead suite passed 14 tests and 44 assertions; protocol/wrapper suites passed 23 tests and 46 assertions, while deadline/parent suites passed 18 tests. The schema wire digest and scheduler manifest are `5a20797ecfb42382308dcd195252d547ec1e47fdb81d2f3d03a161171514b24c`, independently computed. Managed light execution could not promote the live signed-green migration; tests used the pinned Bun fallback. No Rust build was run.

### Successor broker protocol reconciliation (design only)

The live schema and TypeScript broker are at the 12-definition protocol `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84`, while the Rust scheduler emits compiler heartbeats and its manifest declares `9dc0003d115f0f66fe43e9dc8a7f1ac15261aa00ed17708f24b62bc374cc9e12`. This is a split, not a basis for changing the manifest alone. The d29 retained cut is internally 853; replay requires a matching running broker.

A complete heartbeat definition matching the peer digest exactly has `type: object`, `additionalProperties: false`, `required: [v, op]`, and `properties: {v: {const: 1}, op: {const: heartbeat}}`; include `HeartbeatV1` in `WireProtocolV1.const`. In an in-memory copy, additionally adding `HeadroomV1.properties.growthNeeded = {const: true}` gives combined canonical digest `d259d2b9b74f1789a31670b10545404a472c3c70a252f04fc9d7fdeba60c9c20`. Python independently used the repository protocol algorithm: select named definitions, strip string annotations, recursively sort keys, compact JSON, SHA-256. The intermediate heartbeat-only result exactly matched the peer declaration. The existing Ajv independently accepted all heartbeat positive fixtures and rejected all three invalid fixtures against the in-memory heartbeat definition.

Proposed coordinated source change: preserve the Rust heartbeat emitter and accept only schema-validated heartbeat messages for an existing running entry, updating only `seenMs`; retain the last memory accounting and reservation. Emit `growthNeeded: true` only for an idle, empty-queue probe with an available growth port and forecast plus noncompiler overhead above its positive parent allowance. The probe makes no growth request and obtains no compiler slot; the real admit request retains authority over growth, cancellation, queue and physical capacity. Preserve the existing wrapper parser that accepts this field. Reinstate the separately tested optional-overhead timeout cache only after a real matching timed-out refusal, bounded by the existing overhead timeout, unchanged grant, no active compiler or other queued/asking admission, and non-strict links; real compiler demand, changed allowance, expired denial or active units must take the ordinary path. Update the manifest only from the actual final schema digest after all sender/receiver changes are in place, and recheck the complete live source immediately before writing.

Current live focused tests are red: the peer heartbeat schema fixture fails because `HeartbeatV1` is absent, and the independent SQLite-backed idle preview test receives a headroom reply without `growthNeeded`. Earlier coherent growth-preview and timeout implementation passed 14 focused tests (44 assertions), and the peer recorded 12 broker and 27 Rust wrapper tests for heartbeat; these earlier runs do not establish that the proposed merged implementation passes. Full focused suites and Rust contract verification remain necessary after a coordinated live change. No live product source was changed and no Cargo build was run for this design.

### Signed green provider restored

The existing signed-generation fixture first failed to import the missing provider exports. Restored the fleet signer and verification path and schema in `🛰️fleet-fetch/🟢️green-generation`: canonical body text excludes the signature, signing is issued only by the publisher's fleet identity, and verification checks the publisher and exact signed receipt. A private proof registry binds verified receipt digests to the set issued by the provider; copied or altered sets cannot confer verification. Payload identity remains the binary digest, while the payload includes an optional dispatcher only when the release and built-artifact manifest agree. Publication refuses unsigned receipts and consumer selection checks minted verification.

The focused signed fixture passed with real Ed25519 verification, Ajv schema checking and an independent SQLite mutation oracle (1 test, 14 assertions). The provider and contracts suites passed 9 tests, and the green client integration passed 13 tests including changed-signature rejection and full dispatcher restoration. The tests used the pinned Bun fallback because the managed tool seal was itself blocked by this provider failure. No native build or installer was run.

### Signed green continuation

The fleet readiness sidecar previously manufactured a plain set of signature values instead of using the provider's private proof, so even trusted signed receipts could not supersede a running install. Its asynchronous supersession now verifies receipts against the registered fleet identity and passes the provider-minted proof to selection. Its focused real-identity regression first reproduced the failure, then passed all 14 assertions: absent, unsigned and tampered receipts do not cancel; a registered signed receipt does; and once-only and resumed-run custody remain intact.

The green payload binding previously skipped the native release verifier when no dispatcher was present, allowing a closed release receipt with the wrong frontend digest to be published and later adopted. Both dispatcher and no-dispatcher receipts now go through the same owned native release verifier and must agree on dispatcher presence and identity. The regression first published a deliberately mismatched frontend receipt, then correctly refused it after the fix. The complete green client suite passed 14 tests and 52 assertions, using valid closed release fixtures. Only light Bun tests ran.

### macOS image shard program resolution

`disk-image-utility` is the authored schema program ID, resolved by the existing macOS owner to `/usr/bin/hdiutil`; it is not an executable to install. The live TypeScript shard lifecycle passed that symbolic ID to its runner during both initial image creation and both resize paths. The retained d29 Rust image-shards code already resolves the same ID; the macOS TypeScript detach owner already uses the absolute owned program.

The simulated sparse-shard birth test first failed with both create and resize receiving `disk-image-utility`. After routing all three TypeScript lifecycle call sites through `nativeImageProgramV1`, the same test passed (8 assertions), as did the program resolver suite (2 tests, 10 assertions). The active process has already loaded its implementation; a fresh managed implementation and restarted retained d29 run are needed for this TypeScript change to take effect. No shim, physical image operation, or Cargo build was used.

Separately, Rust unit-hashes image kick passes the schema owner program to an injected runner (`🗑️unit-hashes/👟️kick/🦀️.rs`, `ensure`); its concrete runner was not yet audited, so this is not evidence that the actual kick launches the unresolved ID.

### Semio action receipt authority restored

The managed backend imported a missing request validator and also called a missing `SemioStoreV1.actionReceipt`. Restored both against the authored closed request, entry and receipt policy schemas. A matched result requires the exact task and SHA-256 key, a schema-valid empty-output entry and the canonical empty-output digest. Observation is bounded, does not touch timestamps or restore outputs, checks physical file identity and rejects symbolic and hard links; cancellation propagates.

The existing language-neutral corpus and independent Ajv oracle first failed because the method was absent, then passed all 36 assertions including malformed requests, wrong keys and tasks, malformed and oversized entries, links, cancellation and no timestamp mutation. The exact backend module import also succeeds. No native build was run.

### Rust unit-hashes kick program resolution (held for d29)

`reclaim::kick_image` constructs `kick::system_runner` and passes it unchanged into `kick::Darwin`; `bounded_runner` calls `Command::new(program)` with a restricted system PATH. Darwin `ensure` passes the authored `ownerProgram` directly, so the real runner attempts the non-executable schema ID `disk-image-utility`. This is a separate real defect, not evidence that the earlier TypeScript image-shard fix covered Rust.

The existing language-neutral `kick.json` already scripts and expects `hdiutil info`; the Rust scripted runner derives its lookup key from the supplied program basename. Thus its existing two macOS fixtures and real plist ownership checks are red for the current raw ID and become an independent mocked-command regression when the actual owner ID is resolved. Strengthen the mocked runner test with an explicit assertion that the observed owner program is the pinned `/usr/bin/hdiutil`, since basename-only logging cannot distinguish an absolute owned path.

The exact existing Rust program resolver is `semio_framework_native_image_attach::program`; reuse it only for `ownerProgram` at the Darwin call, leaving `diskutil`, command environment and physical image ownership checks unchanged. Its path dependency from the kick Cargo manifest is `../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/📦️packages/🦀️rust`. The dependency and lockfile change, product edit and test execution are held until the d29 first genuine WASI compiler pass as requested.

After d29 entered WASI compilation, the Rust kick now resolves its Darwin owner program through the existing `semio_framework_native_image_attach::program` and adds that owned crate as a path dependency. The scripted neutral-corpus test records full program paths and asserts the exact `/usr/bin/hdiutil` owner, preserving its existing plist custody assertions. The path dependency was checked against its actual owner manifest, and a light Bun check confirmed the TypeScript twin resolver agrees with both neutral macOS command fixtures. The Rust test and Cargo lock settlement were not run during the active compiler pass; managed preparation must settle the new dependency graph and execute the Rust test.

The sole authored Cargo lock containing the kick crate is the workspace-root `Cargo.lock`; its kick package entry does not yet list `semio-framework-native-image-attach`, although the owner package is already present in the same lock. A detached fleet readiness wrapper started native bootstrap setup and `repo-mcp:install`; its current log repeats implementation promotion, with no descendant Cargo or compiler observed. To avoid racing this independent managed owner, the lock edge remains pending and no lockfile was changed.

The root `Cargo.lock` kick package was reread and updated with only `semio-framework-native-image-attach` in its dependency list. Bun's TOML parser verified that the kick and owner packages each occur once and that the dependency edge occurs exactly once. Scoped `repo` offline locked metadata remains unrun: the only currently available managed launcher is repeatedly promoting implementation under the independent readiness installer, and starting another promotion or Cargo job would interfere with ongoing work. No compiler was run.

### Repo-relative edit inventory for ticket close

This reconstruction uses this agent's recorded actions rather than a clean-tree diff. Concurrent peers have rewritten some files, so an entry records this agent's edit, not exclusive ownership or proof it still survives.

**Signed green, action receipt and macOS image fixes**

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/👟️kick/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/👟️kick/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🦀️.rs`
- `Cargo.lock`

**XLSX and compiler prerequisites**

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/draft.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️reference-work/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/array-creation-work.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/array-command-fixture.rs`
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🧭walk.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/📸️snapshot-reads-and-retained-replacements/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs`

**Additional source edits**

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⛓️hold-and-wait/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛟️capacity-starvation/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/⚡️recovery/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/⚡️recovery/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/⚡️recovery/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔁️retry/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔁️retry/🧪️tests/🟦️.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🪟️private-overlay/🟦️.ts`

**Overwritten, withdrawn and incomplete attribution**

This agent modified `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`, its `🧬️schema/🔣️.json`, `📦️packages/🦀️rust/Cargo.toml` and `🧪️tests/🔁️overhead-livelock/🟦️.ts` plus `growth-preview.json`. The preview/schema/manifest changes were later overwritten or superseded by peer heartbeat changes; their earlier tested hashes do not identify the current implementation. The ticket-local `xlsx-exact-law.ts` probe was created and deliberately removed after it could not receive an issued invocation. No accounting suppression, cleanup-control substitute, physical garbage collection, native test pass, or heartbeat reconciliation was performed by this agent.

Earlier recorded revisions also include the ISO 16757 workspace manifest, XLSX workspace/base manifests and command module, several workspace locks, generated compact registry, the frozen-lane test, catalog/progress fixtures, numeric/source census scripts and widened-demand cursor/test. This retained summary does not identify every exact companion path with enough confidence for an exhaustive per-file claim; reconcile those against peer inventories and the session tool history before closing. The ticket research file itself is `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/native-dec15-verification.md`.

### Projection trait owner and combined broker successor

The d29 Wasm build failed because `semio_plugin_decl_projection` imported `ArtifactReservedJob` from its own crate root. A red-first source contract confirmed that its existing direct `semio-plugin-original-job-ownership` dependency publicly exports the trait; the projection now imports that owner directly, and its projection producer implements the same trait. A declaration-tree scan found no other `crate::ArtifactReservedJob` import; the separate `super` import belongs to a nested module. No Cargo build was run.

The heartbeat/growth successor was then restored across the authored wire schema, TypeScript broker and scheduler manifest while retaining the existing Rust heartbeat sender and wrapper preview consumer. The actual canonical owner computes `d259d2b9b74f1789a31670b10545404a472c3c70a252f04fc9d7fdeba60c9c20`, now also declared by the scheduler. Heartbeats validate the closed schema and refresh only running entries. Idle preview signals possible growth without taking a compiler slot; real admission remains the only growth authority. Reuse requires an actual recent optional-overhead timeout, unchanged grant, no running or waiting compiler or other asking unit and non-strict links. Larger true compiler needs, changed grant, expiry and active work follow the ordinary path.

The existing heartbeat, preview and timeout tests failed before restoration. Afterward the overhead suite passed 14 tests/44 assertions; watchdog 12/61; protocol 17/27; wrapper 6/19; deadlines 10/68; and parent admission 8/73. These are light pinned-Bun tests, not a Rust rebuild or full integration run.

Additional source edited: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/🦀️.rs`. The broker files listed in the earlier inventory were edited again for the combined successor; their previous overwritten status refers to the earlier version only.

### Projection single-owner correction

The first fix above was incomplete: projection source was also textually included inside the ownership crate, where its canonical ownership-crate import refers to the current crate as an unavailable external dependency. Fresh 5a10 WASI reproduced this. The app already declares the standalone projection and ownership dependencies, and the only external `semio_plugin_original_job_ownership::projection` consumer was the job declaration. A red-first source check reproduced the duplicate. The ownership crate no longer includes a second projection module; the job declaration now selects `semio_plugin_decl_projection` directly. This preserves one nominal projection type owner and the exact existing trait, without a cycle, self alias, manifest or lock change. A scoped source check passes for both crate boundaries and a declaration-wide scan finds no other old external consumer. Rust compilation remains unverified.

Additional edited paths: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/🦀️.rs` and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🦀️.rs`.

### Matcher regression before next capture

The live matcher differed from the compiled 5a10 source by one field: `metadata` had again become a tuple with `engine::source::key_frame::Settle`, while the unchanged walker still expects the operation alone. The field starts `None` and no `Some` assignment exists. Restored only `Option<NativeSchemaKeyMetadata>`. Both live matcher (`e46db48709205df9ce01196f1e01c6975f29c18da824359d7aad1223ae71b65c`) and walker (`b4197288df984c8c44198f1276e9433055035dc0a00b77f7ffb1540f20bc5b2f`) then matched 5a10 byte-for-byte; no build ran.

### Unpublished projection ingress boundary

The bb63 WASI instance-render failure was caused by the return of a partial mounted projection integration whose `EnvelopeJobs` coordinator does not exist. The earlier WFC `projection-owner-investigation.md` and `projection-capture-design.md` document the exact same missing methods, the intentionally removed isolated chain and the unpublished default boundary; XLSX has no projection-capture consumer. A correct implementation would require source-bound paid birth, store receipt authority, operation and worker ownership, mailbox paging and paid cancellation/acknowledgment, so missing methods were not stubbed.

Restored that documented boundary by removing only the incomplete projection-specific render preparation, dispatch mounting and receipt branch, and concrete app overrides. The existing typed unavailable `PluginApp` default and lower-level projection owners remain; the unregistered peer draft `projection-mount.rs` was untouched. A source contract failed before the edit and passes afterward; all references to the seven missing ingress methods are absent from instance, while generic reserved media and cancellation paths remain. No compilation or end-to-end assertion was made.

Edited paths: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs`, and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`.

### Remove dead matcher pending metadata state

The repeatedly restored tuple was not a coherent state: the matcher initialized its `metadata` field to `None`, never assigned it, and only read it in the close-start guard, terminal check and walker. A red-first source check reproduced its presence. Removed that unreachable field, initializer and three reads; the acknowledgement-derived `KeyMetadata` selection, `key_close_metadata`, `key_metadata_into` and funded metadata driver remain intact. The check then passed with matcher SHA-256 `982dd2dce3cc8b030436d8bd7b6a84d9d1137876b0a9879386e7b4762200304c` and walker `695b0317b339acf9c7483cea6719690553c7482449f90b87582fc8b27fcb7f8b`. A concurrent replica restored the old matcher once during this edit, so the exact gate must be checked at capture. No Rust build ran.

### Original-return escrow handback predicate

The c48784 descriptor build's first Rust failure was the missing `OriginalReturnEscrowTable::awaits_handback`; the outer error repeats the same E0599. The original owner had lost a previously documented predicate while the caller and staged-cell law still required it. Restored the read-only witness: a settled row awaits handback when not yet acknowledged or still protected by a borrowed snapshot's tombstone bit. Live rows and empty snapshot masks alone do not qualify; the predicate does not change or reclaim ownership. Added a Rust test that consumes the existing 11-case neutral TSV; the independent SQLite oracle passed all eleven. The prior CAD ticket records a real e74fb2 compiler artifact with this intended method, but this restoration's Rust test and compiler build were not run.

Edited `🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🪙️return-escrow/🦀️.rs`; the observed post-edit SHA-256 was `b76aaab134d8d664744ac619d1e74c7a18af7b365f5f210868851f10680ef36b`.

### XLSX editor anchor re-export

The held 236bbd WASI build exposed a stale editor re-export from the commands crate after the canonical anchor implementation moved to reference-work. A red-first source check reproduced it; the editor now re-exports `semio_s_artifact_stdio_xlsx_base_reference_work::array_anchor_revision`. The actual owner declares the public module, the base manifest directly depends on that crate, and the array-work and both mounted-fixture consumers all select the same owner. No old standalone/commands import remains in XLSX Rust sources. The old standalone revision crate has independently reappeared as an XLSX workspace member, but no current import or dependency selects it; its workspace and lock ownership were left untouched pending coordination. No Cargo build ran.

Edited `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`.

### Escrow borrowed-mask drift

The live predicate was subsequently narrowed to unacknowledged tombstones only. That missed an acknowledged tombstone whose borrowed snapshot still fences reclamation, as the existing `has_reclaimable` rule and the final neutral TSV case demonstrate. Reinstated the borrowed-mask alternative in only `awaits_handback`, preserving the concurrently added escrow tests and other changes. The independent SQLite oracle still passes the eleven neutral cases; Rust tests were not compiled. Observed full-file SHA-256 after this merge: `ebafb8de7e6ce37aff7fc90aed70809ef7c09d6a413109e1adc7d5ea57a72495`.

### New paid matcher settlement supersedes dead-field gate

A subsequent peer implementation changed the matcher, walker and drive together. Unlike the earlier broken and never-assigned tuples, `drive.rs` now defines visible `pub(super) Settlement` with `Post` and `Release` variants and assigns both into the matcher. The walker resumes their exact pending metadata operation; begin-close and terminal checks preserve the live settlement; dynamic acknowledgement selection, `key_close_metadata` and `key_metadata_into` remain. A semantic source check passed, so the former dead-field-absence capture gate is no longer valid and must not revert this implementation. Observed hashes: matcher `adbc01702ed04afc529a7b62b8ed2f7adbae658903b38a0dd0dbd3dbbab01335`, walker `9d0af8bfcd134634ba73e8252aa32dbef906b15468e20d05e9006fb3561a3a90`, drive `09445fbaa6680b80ac9c734a83466a0dcfb7a5ee167867bd2ad1c43fe6a48a76`. This establishes source-level consistency, not a Rust compile or runtime proof; no product files were edited for this assessment.

### Learned observation admission and retired shape

The learned-peaks schema had made the charged peak and pressure flag optional even though current observations, forecast types and descriptions require both. The existing independent SQLite-backed observation fixture failed because a retired row was admitted; restoring both schema requirements also rejects partial new rows. The separate retired-row filter had ignored closed-schema restrictions and incorrectly discarded obsolete-looking rows with extra fields or short keys. It now derives the old closed schema once from the authored schema and uses the repository validator; new negative fixtures first failed and then agreed with independent Ajv. The combined focused suites pass 2 tests/24 assertions. No main broker file or Rust build was touched.

Edited `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🟦️.ts`, its `🧬️schema/🔣️.json` and `🧪️tests/observation.json`, `🧪️tests/retired-observation.json` fixtures.
