# Nest release candidate, 30 December 2026

## Verified native component

- Frozen checkout SHA-256: `e6854192aac6985f8e1b40f9905d125eb298c21eeb65b462e404774a336c7279`.
- Release model generation: `4f1bfdcf4920a03dbbdef8ee`. Verified exact identities for 13,171 component sources against the frozen checkout. Component source digest: `b0010102d180a5970af474d365d1e87e3e3b82a42f6c0db841418c46ca207d3f`. Linked WASI component SHA-256: `e520343269ce0ec442412e1e09cf36a473a325d22e7e37d2474ce31e15163635`.
- Authenticated authored JSON model (858,807 bytes) and Pack model (251,785 bytes) match the frozen authored pair. The prepared actor is 29,258,356 bytes. The browser component reached the generated JavaScript product `844e7160f48b`. The two site attempts reused that product.
- The release compilation uses the production Rust profile and the supported gzip-only Browser WASM mode (`SEMIO_WASM_OPT=0`). The optional Binaryen pass was cancelled after the local governor suspended the earlier optimization trial. A previous 238,778,331-byte raw core compressed to 31,856,646 bytes in a standalone gzip probe. Packaging will check the actual candidate files against the Pages file limit.
- The frozen gates passed 58 release checks and the locked Hub workspace resolved 410 members. Earlier focused SQLite and extracted-Rust regressions passed. The full managed Rust codec suite was attempted and has no passing result.

## Browser build and release state at 03:11 UTC

The current production browser linker accepted 2,533 modules after the shared World3d and browser custody repairs. The World3d repair passed 56 tests across 14 Vitest files using jsdom. The browser custody repair passed eight focused capture, folder write and custody tests. The targeted managed typechecks yielded no completed result. See the accompanying World3d, browser custody and link preflight reports.

After reclaiming 3,017,035,776 bytes from a verified idle build lane, the latest 2D and 3D pinned site invocations built the renderer, shared editor support and browser asset dependencies through Vite. Runs 63389 and 3280 both ended at the Vite config guard that requires a distribution-mode local site with a declared catalog consumer. The distribution launcher supplied the static-site flag and catalog path. The current Nest-owned Vite entry did not declare the local browser catalog module or inventory reader. The variant-owned consumer repair is underway. No fresh site was assembled, Chrome smoke testing has not started, and the Pages checkout still contains the previous release.

## Catalog repair and native retries

The owner now wires Nest's Vite config to the held inventory and adds a Nest-specific browser catalog consumer for the two explicit editor variants. With the actual managed 2D and 3D catalog projections, direct execution of the repaired consumer admitted one Nest plugin, the exact variant editor app, and the same canonical bridge route for both variants on `nest.semio-tech.com`. This check ran against the real generated session, inventory and plugin rows rather than a synthetic stand-in. The normal guarded release path restarted as 27279 (2D) and 18190 (3D), reusing the accepted native component while reading the repaired live browser source.

The delivery harness admitted the complete fixture, rejected the incomplete stage, preserved repository files and verified an idempotent second installation. The asset and receipt verification harness passed nine asset and six native-core cases against SQLite and the complete verifier. The core mode and model source harnesses passed two and five cases respectively. These fixture checks precede the mounted release check.

## Native fleet fallback

The optional replica deletion read stalled on a 369,390,902-byte NFS snapshot. The fallback uses the explicit unreachable-store sentinel and returns conservative replica reachability, preserving unresolved Cargo membership evidence and allowing native work to continue. Only the release runner environment requested this mode. Four shared-worktree SQLite-backed scenarios passed, and the Cargo membership suite passed 26 tests with 213 assertions.

The guarded catalog test passed four tests and 22 assertions using the session producer and an independent Ajv schema. Its red run reproduced the missing Nest catalog consumer. See VITE-CATALOG-ADMISSION.md for the changed-file list and test command.

The managed browser module matches the independently accepted component receipt and Pack descriptor byte for byte. Its JSON descriptor contains the same semantic values after canonical reordering. The current uncompressed largest browser core is 238,801,662 bytes. The Pages verifier must authenticate and measure its generated gzip payload.

## Split session inventory

The next native attempts, 27279 and 18190, passed the local catalog consumer guard and reached the Vite inventory reader. Both then stopped on ENOENT for `📇️catalog.json`: the checked local session publication contains the split `🔌️plugins.json`, `🎠️playgrounds.json`, and rendered TypeScript session. The broader catalog projection parser has a separate full-catalog contract.

The shared Vite builder now calls the registry's typed reader for the split publication and derives inventory from those rows. This removes the duplicated full-catalog callbacks from the Nest and Shooting wrappers. The variant-owned browser catalog consumer is still required. The native producer retains its exact file-roster and regenerated-session checks under the publication lease.

The recorded configuration probe reproduces the full-catalog reader's ENOENT, validates the actual split session rows with Ajv, and evaluates the real Vite release config for each Nest variant. Both held catalogs selected the intended app and acknowledged the correct plugin projection and release variant. It passed. It evaluates configuration without invoking packaging. The guarded packaging retries are 59031 and 29945.

The 2D mounted suite now has a dedicated `--live-2d` check for pin, unpin and stock-width edit/restore during the same configured run. The synthetic Playwright cases passed. A separate 3D canvas probe note documents real pointer and selection checks, with no mounted result yet.

## Interaction scope in the accepted component

- The 2D Sheet editor projects proposed placements into the canvas, tree and inspector. It supports copy selection, hover, held drag and pin state, independent stock and part quantities, rectangular dimensions and polygon outlines. A committed edit and its inverse carry exact prior-state guards. The solver exposes seed, work budget, tolerance and objective settings.
- Curve mode edits an ordered target polyline and segment stock. Selection and drag operate through the same gesture and document paths as the solver's staged placements. Keyboard editing and curve report fields are part of the editor. The fixed curved-rails example exercises these paths.
- The 3D editor projects actual packed and waiting copies and targets, provides target dimension or linked-mesh scale edits, guards placement and pin changes against the captured run, and exposes live count, creation and removal controls. Packing and volume-target Subset Sum share the placement verifier. Objective selection initializes a positive default volume when absent and preserves authored targets.
- Progress and cancellation are covered by focused engine and UI probes. Larger whole-frame assembly/serialization and individual geometric reductions can still run synchronously. Geometry guards can refuse a drag or pin when its displayed placement or linked child has changed. See the mounted results below for the actions actually observed on this release.

## Concurrent renderer activation change

The live entry passed a fresh independent 2,535-module link check before the next renderer changes. During native run 29945 a new shared `SharedRequestActivation` import appeared in both React and WGPU, without its module. The 3D run stopped at the browser linker with the exact missing source path. The earlier component receipt and all 58 frozen release source gates still hold. The 2D run 59031 remained active, and 81615 started the standard guarded 3D retry. The shared lifecycle owner is being completed against both existing consumers. No Pages installation has occurred.

## Linkage recovery and governed publication retry

The shared request-activation owner and the packed deferred-load protocol are now available. The final activation implementation passed eight focused tests and 34 assertions. The packed protocol reuses the repository schema compiler for both directions. The complete current packed suite passed 24 tests, including the 11 neutral protocol cases checked against Ajv. The live browser linker checked 2,535 modules with zero unresolved imports. The broader activation consumer test did not produce a result before cancellation.

2D run 59031 retried automatically after a shared Cargo fetched-registry generation changed. It then linked 2,535 modules and Vite 7.3.7 built the release in 16.52 seconds, staging 69 runtime files from 11 completed artifacts. The capacity warden sent SIGTERM during protected artifact capture. Its log reported 2,808 MB owned in the affected process tree and a 4,169-basis-point share of monitored memory. The owned temporary output was retired and no candidate was published. The 2D retry 12762 is queued with the supported 3,200 MB host admission. The 3D retry 81615 remains active on the same frozen component. Runtime timing and Pages installation remain pending.

## Native Vite artifact handoff

The 3D run 81615 passed linkage for 2,535 modules, built in 10.54 seconds and published the owned bare Vite output with its artifact manifest. Its candidate collector refused to proceed because the distribution script had dropped the publication proof callback and the verified core observer. The existing handoff test reproduced the missing callback and passed after the repair with five assertions. The collector still requires every published generation. See native-vite-publication-handoff.md.

The reserved 2D run 12762 admitted with 3,200 MB and reused the frozen component. That invocation had cached the old distribution handler at startup. It was cancelled gracefully after the repair so both active invocations load the repaired handler. The reserved replacement runs are 8001 (2D) and 4398 (3D). A read-only Chrome diagnostic against the physically published bare 3D output is queued separately. That preview cannot stand in for the fully witnessed site, which remains pending for both routes. The Pages checkout still contains the prior release.

## Observed browser artifact size

The published bare 3D Vite output for 81615 contains 1,696 files and 251,706,735 bytes. Its largest file is the selected gzip core at 33,090,184 bytes. Both cursor paths that Vite left for runtime resolution are present. The generic shared asset directory accounts for 174,208,903 bytes. Running the existing reference scanner against copies of the actual bundle's written code and HTML selected 45 files totaling 1,121,077 bytes, including literal cursor and font paths. It does not cover dynamic guest, theme, or JSON lookups. The release retains the complete shared asset delivery pending coverage of those paths. This raw-artifact size is a disk transfer measure, not a browser page-load measurement.

## Candidate path bound and first browser observation

A direct SHA-256 comparison at 04:02 UTC found all 1,243 selected Nest plugin files and all 21 selected Hub composition files byte-identical to the frozen component checkout. The live browser layer separately gained the missing deferred packed loader. Its shared generated-worker command guard is self-contained and still agrees with the independent schema oracle. The full packed loader suite passed 29 tests after the terminal corruption handling update, and the real Vite release config loaded for both variants.

The 2D retry 8001 linked 2,536 modules, compiled Vite in 8.56 seconds, and reached the final physical inventory check. It failed because 16 copied metabolism assets exceeded the 256-unit path bound in the digest-addressed candidate. The longest was 269 UTF-16 units. Every overlong path was under the unrelated metabolism category. Nest now uses the existing referenced-asset build mode. The copied-bundle projection selected 45 referenced shared assets with a longest candidate path of 220 units. The longest existing non-shared-asset candidate path is 255 units. The 3D candidate retry is 54344, and the next 2D retry is 71402. The full staging and mounted checks remain required after the asset policy change.

Chrome mounted the owned bare 3D bundle, rendered Mixed Carton Pallet and exposed the Editor view. The layout tab checkpoint took 1,498 ms on localhost before example interaction. The baseline stopped while waiting for the selected stock quantity control after a row click and opening Inspection. The screenshot and control inventory show the default solver controls rather than a selected container inspector. A focused same-page trace of the row, action and inspector is queued in 16765. The bare output also gave the expected missing packed-index response because this preview does not run final Pages packing. Real mounted verification of the full site has yet to run.

## Referenced assets and publication reconciliation

The updated bare Vite products each hold 203 declared files. Their sizes are 78,481,404 bytes (2D) and 78,480,877 bytes (3D), and the largest item in each is the same 33,090,184-byte gzip core. The 3D output had 369 stale empty directories after shrinking from the full shared library. Under the existing writer lease the publication owner now removes retired empty directories and rechecks the exact inventory before issuing the proof. The existing settlement fixture and new shrink fixture passed two tests and 48 assertions. The physical path limit and refusal of unexpected entries remain enforced.

A concurrent Vite refactor retained the checked generation for ordinary release receipts but moved the native witness callback. The reconciled interface now delivers both the inspected generation and its invocation-bound live proof. The distribution forwards the latter and the exact held browser-core observations for the native route. Three focused tests passed with 13 assertions, including the ordinary-release behavior. The active reserved runs 31803 and 36924 were started after that reconciliation.

## Observed stock-row selection

Chrome's independent raw 3D trace recorded a real click with detail 1 inside the pallet row. On one run the first click left the guest selection empty, and a second deliberate click selected `container:euro-pallet` and activated its gumball. Enter on the same row selected the pallet and exposed Quantity 1. A separate raw run did show the quantity control after the initial pointer click. The behavior is timing-sensitive. The scoped trace checks actual React row dispatch and pane focus to distinguish the first-click paths. A keyboard result is insufficient to establish the mouse behavior. The final Pages checkout remains untouched.


## 04:32:50 UTC managed 3D candidate

The managed native Nest 3D release exited successfully after the receipt handoff and retired-directory corrections. It recorded receipt `21f1528b588b8a3a35222bc2e61b4a8acdb96ce2420e25cff99a9bc52dd54ea7` and all three held component cores. The published candidate has 211 files. The independent browser candidate binding passed against 169 deployable Vite inputs. Vite reported 12.13 seconds. The 2D release is still waiting for its memory reservation. The staged Pages copy still requires both receipts.

## 04:34:30 UTC preassembly check

Preassembly of the current 3D release and preceding unreceipted 2D raw output correctly detected one different shared file, the generated Nest bridge. The 3D bridge includes the segmented-download retirement forwarder added to the shared source at 04:25:06 UTC. The preceding raw 2D file predates that addition. The current queued 2D runner will generate the bridge from the now-present source. Both current builds will still have to pass the unchanged byte-parity and receipt checks.

## Example opening and first row input

Chrome confirmed that the native and React row callbacks both received the first physical click with detail 1. In a separate trace the active element before that click was Cancel opening. Selection stayed empty after the click, and pressing Enter on the same row one second later selected the container and exposed its gumball. The shell intentionally gates input while opening a document and never replays pointer gestures against a replacement. The mounted check now waits for the selected example’s opening control to clear after its authored row appears before asserting the first physical click. A second real browser run is pending. See `📝️first-tree-click-audit.md`.

## 04:44 UTC opening retest and 2D linker repair

The same 3D Chrome probe, after the opening marker cleared, selected `container:euro-pallet` with its first physical row click. The guest selection and gumball were already present in the sample before Enter. Only the expected packed-index 404 appeared on this raw Vite root. The mounted verification route supplies the index. Synthetic curve, position and German observers passed, and the mounted CLI now accepts multiple diagnostics under one machine reservation.

The ready 2D build then found a newly stale `ICON_SOURCE_ROOT` re-export in the shared drawing port. The owner still exports its layer and node. Removed the nonexistent, unused barrel export and reran the production graph link: 2,537 modules, zero problems. A new 2D run holds 3,000 MB and uses the same pinned component as the verified 3D output.

## 04:50 UTC independent 2D receipt and shared-worker assembly check

The managed Nest 2D release exited successfully with receipt `dfc69356098a7cff21a9de7ea113cd8ca02fca0c862af3fa6cb1cb634eda1fdf`; independent binding verified 169 deployable Vite inputs. Both raw builds now have identical component bridge bytes and the same three held cores. Assembly rejected exactly one remaining shared asset difference, the shard worker. The newer 2D worker includes the later scoped retry/cancel and revisioned progress logic. A fresh 3D build has been queued against that same worker source. The failed assembly has not been installed.

A broader direct comparison at 04:46 UTC found all 1,376 Nest-tree files and 22 Hub composition files identical to the frozen checkout after excluding generated Vitest output in `node_modules`. A 3D pointer/drag diagnostic reached the real ready run row before the start operation published its numbered status. Updated the viewport, live pin and stock checks to wait for a numbered run rather than the still-visible Ready row. All three amended synthetic browser regressions pass. Real 2D interactions and a subsequent viewport check remain in progress.

## 05:03 UTC route-scoped Pages install

The later live worker generation diverged again as another static load feature landed. Instead of asking two mutable releases to share unversioned runtime paths, the Pages assembler now stages each witnessed runtime unchanged inside its own editor route. The existing framework runtime base and the shard worker derive the same route root from the base tag and worker URL. Absolute Vite assets and static UI assets are checked and served from an exact union at the origin root. The verifier requires the complete route inventories, matching origin assets, source-derived entries, and three independently bound WebAssembly cores for each route. The focused route fixture rejects a cross-route runtime substitution, shared tampering and missing assets.

The verified assembly contains 479 files totaling 189,187,866 bytes. Its largest asset is a 33,090,184-byte compressed component core. The maximum absolute UTF-16 path length is 240 in staging and 159 in the Pages checkout. The repository-approved copy command installed the stage to `/Users/ueli/Documents/nest.semio-tech.com` and independently compared every delivered byte. README hash, Git metadata and CNAME were preserved. No commit or push was made. Both route-level browser suites and the baseline are queued for the machine’s memory reservation.

## 05:18 UTC mounted interaction and follow-up rebuild

The local installed package now exposes byte-identical verified plugin and renderer assets at the origin root for the reader that probes descriptors there, while retaining each route’s own exact shard worker. The amended assembly and receipt checks pass. The placeholder install was replaced only after confirming that its entire tree still matched the previous candidate. This second copy contains 516 files and 237,507,780 bytes.

In the actual in-app browser, Curved Rails mounted, accepted an edited target through an Inspection panel remount, and accepted another target edit while numbered 2D run 1 still showed Running. Mixed Carton Pallet mounted and selected a 500,000,000 mm³ Subset Sum target. Run 1 reported Constructing and later Compressing. The carton was selected, unpinned and repinned during that same run. Changing the pallet’s width from 1,200 to 1,800 mm updated the authored container row during that same run. These edits are local fixture observations. No viewport drag has yet been confirmed.

The same 3D test exposed two actual faults. Quantity 3 was serialized as `3.0` and refused by the Nest integer parser. Both source numeric editors now accept exact decimal and exponent forms of integers and retain range and fraction checks. A separate local document backbone call omitted the owner predicate expected by its archive loader; four source calls are now wired to their current owner predicates. The two extracted Rust parser tests and all eight focused archive tests passed. A fresh exact native 2D source build is running so the fixes can reach the Pages installation. The installed browser candidate precedes those two fixes.

## 05:21 UTC physical 3D gumball drag

On the corrected route-local site in the actual in-app browser, selected pinned copy `copy:carton-large#1` on Mixed Carton Pallet. Physical pointer moves recorded named copy hover targets in the 3D layout. After closing overlapping panels, the viewport identified the moveX handle at screen (484, 376). A real pointer drag to (499, 383) changed the copy’s authored position from [0.600, 0, 0] to [0.841, 0, 0] metres. The same numbered Subset Sum run 1 still showed Running before and after the drag. The current report had reached exactly 500,000,000 mm³ packed against the entered target and showed an artifact-change reapplication step. This visual test used the installed boot-corrected candidate, which precedes the integer and document-archive owner fixes.

## 05:43 UTC release gate before the fresh browser build

The active candidate in the Pages checkout still has the verified browser startup repair and predates the two fixes found during mounted editing. Its installed 516-file SHA-256 inventory was checked again before removing duplicate scratch builds. The source archive owner fix survived in document opening. Three predicates dropped by a subsequent transfer refactor were restored and an AST regression now checks the production call sites. Nine focused archive and call-site tests passed.

The new frontend link check initially exposed a concurrently changing drawing barrel, a missing shell focus owner, and an ESM import of the CommonJS topology validator. The drawing barrel was bound to its now-defined source-root constant, the shell focus owner was restored concurrently and its behavior checked, and the topology code was moved to native ESM with existing semantic cube and cylinder fixtures passing. Both Nest variants share a production frontend graph that now links with 2,546 modules and zero problems.

A smaller managed model-only command could obtain initial memory and take a general workspace graph snapshot. That planner then required a cold inventory of 222,554 files before making a component-specific cut. It was retired in favor of the direct official native browser-site pipeline. The latest direct source build is queued, with the original optional Binaryen pass omitted. After the new source is captured its Rust parser files must be compared byte-for-byte before launching pinned 3D. A new stage must independently attest both variants again, then retest the two faults before replacing the locally installed build.

## 05:48 UTC fresh component source held for both variants

The directly managed 2D build captured source `1fc2ce5f9b88b329c08a349ead87bf64e248481f8a2ea32db2ddebe493df3789` at `/Users/ueli/.l/3f08/c/1fc2ce5f9b88`. Both fixed Rust numeric parser files were compared to the captured bytes and contain the integral-wire regression. Native run 29144 owns the 2D build. A second native run, 6766, is pinned to that same source for 3D. Neither candidate release is complete yet. The already installed build is still the earlier browser-startup-corrected package, with the live curve, target, pin, Subset Sum and 3D drag evidence recorded above.

At 05:58 UTC, the native cache collector identified two idle lanes from the superseded release, `p93bf5a` and `p4aa96b`. The lane-specific removal routine rechecked compiler activity and took each lane's lock before reclaiming them. These lanes accounted for 5,524,022,458 measured bytes. Available APFS space rose from 8,650,149,888 to 11,538,874,368 bytes during the concurrent build. The fresh `q03ef21` compilation lane and the other active lanes were excluded.

At 06:00 UTC, the archive audit found two attached-document reads that still passed the `verifyExisting` boolean as an ownership callback. Both now supply the held-archive predicate and cancellation signal. The focused archive suites passed nine tests and 42 assertions after the correction. The frozen component source is used for model selection and Wasm compilation. The static-site distribution command independently links and runs Vite against the live browser workspace, so the shell correction landed before the browser compilation phase. Its live linkage pass at 06:01 covered 2,548 modules with zero problems. Fresh mounted close and reopen evidence is pending.

The new `--live-stock-count` diagnostic configures a 1,000,000 work limit, verifies it survives a panel remount, and checks count changes and restoration against the same numbered Running solve. It covers sheet stock, 3D container stock and 3D part quantity. Node syntax checks passed. The browser result remains pending until the fresh candidate is mounted.

## 06:26 UTC compiler progress and disk recovery

The native descriptor tool completed at 06:05 UTC. The release then admitted the Nest model source and started the Wasm compile. By 06:22 it had processed 389 compilation units and reused 248. The pinned 3D distribution remains queued behind the first release's memory grant.

The standalone parser harness exposed a separate disk admission floor of 13.5 GiB. Ordinary cache plans found no eligible tracked compiler or source-snapshot records. The native lane records identified the older owned host-tool lane `q03ef21` and the newer `q548805` copy with the same workspace, host crate and crate key. The official lane removal routine reclaimed only the idle owned copy after rechecking activity and custody. Measured available space rose from 13,108,416,512 to 14,651,936,768 bytes. The newer descriptor lane, the live Nest model lane `p590a5c`, and the separately owned Remodel lane were excluded.

The 06:27 UTC managed run completed successfully after the idle compiler cache cleanup. One rustc invocation exercised the extracted 2D and 3D parser functions and the original 3D diagnostic wrapper in separate Rust modules. Both passed all 16 shared cases. Decimal.js independently matched all 16 expected results. This checks exact count parsing separately from the native Pages artifacts and the mounted live edit.

## 06:40 UTC portable Pages delivery and disk headroom

The Python standard-library installer prepares the complete replacement tree, keeps the old generated entries as a temporary rollback set and verifies the installed byte digests. The same-filesystem test passed with injected installation and verification errors and fully restored the old tree. An independent macOS rsync run produced the same expected payload. The installer preserves repository metadata and the checkout README. Cross-filesystem destinations fail before mutation. The actual checkout and ticket scratch share the local data volume. Using the earlier accepted file inventory, the longest projected snapshot and backup paths are 247 and 245 UTF-16 code units, respectively. The release handoff recomputes these limits for the fresh build.

The Wasm compile reached 632 processed units at 06:38 UTC. In response to the admission floor, the idle-lane collector reclaimed one expired compiler cache with no active claim and 58 minutes since last use, after a fresh owner and activity check. Available host space rose from 12,740,378,624 to 14,765,928,448 bytes. This recycled local compiler artifacts. The Pages checkout and compiled release receipts were outside the removal scope.

## 06:43 UTC release-closure dependency repair

The frozen `1fc2ce5f9b88` cut reached dependency compilation and failed on four unresolved references to `semio_os_history_head_receiving` while compiling `semio-plugin-document-media`. The current media manifest lacked its direct local dependency even though both the crate root and its shared archive reader referenced it. The live manifest now declares that dependency. The two corresponding Cargo.lock records were updated and a lightweight repo limits check no longer reported that missing edge or package. It exposed 17 other pre-existing workspace lock discrepancies, so a managed offline lock refresh was requested before the next release capture.

The queued 3D build against the failed frozen cut was canceled before it received capacity. The 2D command continued to compile independent units so the corrected retry can reuse them. A second queued 2D retry was canceled before capture to allow the lock refresh to run first. The next cut must prove both exact count parsers and the fixed locked document-media dependency before either browser release is accepted.

## 06:50 UTC corrected warm native retry

The first frozen compile ended without a model receipt after 714 units. Its second error was the 2D linear-result registration. It inferred the unapproved verbs `begin`, `truncate`, and `unseal` from local function names. The descriptors now explicitly use `start`, `remove`, and `restore`. Mutation IDs, recorded variants, encoded payloads, and apply/inverse functions are preserved. The Nest descriptor fixture passed its SQLite vocabulary check. The independent static audit found no matching 3D defect.

The workspace lock refresh succeeded offline using the native machine Cargo home. It added three local package blocks and updated nine local blocks. All 709 registry package blocks were unchanged. The follow-up repo limits check of the lock and repaired document-media manifest reported no lock discrepancy. A new 2D release was started through the normal native browser-site entry point at 06:50 UTC. The next 3D run will be pinned only after the resulting immutable cut proves the numeric parsers, archive-media dependency and approved linear mutation verbs.

The 06:50 retry stopped before source capture with CargoLockRefused for the separate Hub workspace. Its Norm composition inherited `semio-hub-norm-din16798-editor` from workspace.dependencies, where that key was missing. The native source fixes and root lock refresh were in place, but the Hub manifest must resolve before this command can capture them. A focused Hub dependency audit is in progress.

## 06:57 UTC Hub workspace admission

The Hub workspace now declares all eight local Norm editor and viewer packages for DIN 4108, DIN 16798, ISO 16757 and VDI 3805. A scan of 412 member and local path manifests verified all package names and found no other missing inherited dependency. Their package entries were already present in the Hub lock, and the scoped repo limits check found no manifest or lock discrepancy. The extra Hub lock command was canceled before it could acquire capacity or write the lock. The direct corrected Nest 2D command restarted at 06:57 UTC.

## 07:01 UTC corrected source held for both variants

The direct 2D command completed Cargo synchronization and captured `3a976f19b43e7efa6339b1a44f5340646a23093a505d188d258d97d04ea3546f` at `/Users/ueli/.l/3f08/c/3a976f19b43e`. Readback compared both parser files, the document-media manifest and the explicit linear-result verbs to their live sources and checked the locked dependency. The 3D command was then admitted with this exact source argument. Both browser build commands are live; neither has emitted a native release receipt yet.

At 07:19 UTC the corrected native Wasm pass had processed 581 units and reused 550 from the cache. The older failed-source compiler lane `p590a5c` was reclaimed after its restart hold expired and activity was rechecked. The current lane `p99cc8d` has a separate source origin and was excluded. Available bytes rose from 7,347,920,896 to 9,089,941,504 while the release was running.

## 07:29 UTC native resource retries

The 3D command was canceled at 07:22 UTC while waiting for disk admission to start a second compile of the same model. Once the first model is published and its source is independently verified, 3D will use the warm model on the same immutable cut. The fleet status check returned that no fleet store was mounted, so the registered native path remained in use.

The native runner retried the 2D command after compiler memory growth timed out. It kept the 642 completed units from the first pass, then completed 117 more units on the next pass. The later resource refusal was a 523 MB growth request for the linear-result mutation crate. No Rust compiler diagnostic was emitted in the corrected pass before that refusal. The managed runner released its unit claims, kept the successful outputs, and started another warm attempt without changing the source cut.

## 07:39 UTC 3D projected render correction

The corrected release reached the 3D editor and stopped on E0599 after the native pass had accounted for 799 units. The layout called a removed `ArtifactView.gesture_snapshot()` method. The live renderer now uses `ArtifactView.snapshot`, which the framework already constructs from its tool-machine overlay and time-travel render source. This keeps the open gesture projection in the scene. The source path and an existing framework gesture law were inspected. The mounted drag test still needs the fresh build.

At 07:39 UTC the native 2D entry was restarted with the corrected 3D renderer in the live workspace. The next immutable source check includes the projected render call in addition to the prior count, media and linear-result witnesses. The 3D site will restart after the shared model for that exact cut is independently verified.

At 07:43 UTC the new cut `e983e0ab01ca870cc5f0ef86bd2e1a32047dd6e88b479c05aa0edee15ec93ca7` was verified at `/Users/ueli/.l/3f08/c/e983e0ab01ca`. Readback matched both exact count parsers, the locked media dependency, the approved linear-result descriptors and the 3D projected renderer. The native 2D command owns model compilation; the 3D command will use the published shared model from this cut.

At 07:49 UTC the idle descriptor cache `q14f17e` was reclaimed after confirming the active `q8bbd60` replacement used the same host-tool key. This raised available space from 9,684,660,224 to 11,234,959,360 bytes. The old model compiler lane was left under its restart hold. At 07:52 UTC the new descriptor compiler was verifying its retained source records.

An independent live browser-entry linkage probe at 07:53 UTC checked 2,558 modules with zero problems. The same browser entry serves both Nest variants. The actual Vite build will run against the live browser workspace after native model publication.

At 08:08 UTC the corrected native pass had processed 802 units without a Rust compiler error and completed the 3D viewer crate. The remaining app units were still subject to the host memory broker. Once its hold expired, the prior failed-source lane `p99cc8d` was reclaimed under its idle-lane lock. Available bytes rose from 7,474,872,320 to 10,008,977,408. The active model lane `pc157ce` was excluded.

## 08:13 UTC native component linked

The corrected `e983e0ab01ca` release pass exited 0 after 808 units and linked its one shared Nest Wasm component. The component reached the native staging pipeline and the compiler provenance seal completed. Browser binding transpilation was waiting for a 4,158 MB admission grant. The 3D distribution now waits for the entire browser-ready model stage to finish before starting, so it can reuse the same files without a second transpilation attempt.

## 08:15 UTC browser-ready model accepted

The native model stage completed. An independent proof bound model generation `7f138e161e6603d4c871b705` to checkout `e983e0ab01ca870cc5f0ef86bd2e1a32047dd6e88b479c05aa0edee15ec93ca7` and verified 13,190 source witnesses. The accepted source-tree digest is `bc47f8b6ea0dfd7fccb2fa649234fde67299055a591c04422a3404195d9229cf`. The raw component SHA-256 is `7071992a181f8b9ab6b48cd0337a927cf9a4596fbe844dfa41a4b0c4ab14515d`. Both parsers, the locked media manifest, the linear mutation descriptors and 3D render source were required witnesses. The pinned 3D browser build was launched after this verification to reuse the browser-ready model. Verification of the final Vite outputs and Pages routes is pending.

## Warm browser release recovery

Both previous browser builds reached distribution linkage and stopped on the same live CommonJS topology export. The accepted e983e0ab01ca model and frozen source remain present. A fresh verification again checked all 13,190 source witnesses and the model Wasm digest. The installed Pages tree still matches the earlier 516-file inventory byte for byte, excluding its Git metadata and README. The targeted browser-module repair precedes source-pinned release retries against the accepted model.

The topology repair moved the current validator and declarations to native ESM and updated the 3D BRep imports. The focused topology fixture, typecheck and independent 2,577-module browser entry linkage passed. Both warm release runs then reached the real browser linker and failed on a newly missing 2D canvas path-bounds owner. The 2D run had built the shared auxiliary Wasm outputs, and the 3D run had reused them. The accepted immutable Rust model was unchanged. Work is underway on the live canvas geometry owner.

## Mounted preview of the fresh model

The r3 native 2D and 3D commands independently linked through the repaired canvas, and Vite built both browser trees. The native action stopped after Vite because the distribution script had lost its typed publication and core callbacks. The current source forwards the issued Vite proof and the verified core records through the existing custody gates. The release pair was restarted as r4 against the same immutable model. The r3 Vite trees were assembled into a disposable local preview for behavioral checks while r4 runs. Preview evidence is behavioral only and does not substitute for the final native publication receipts.

In the 3D preview, the named Mixed Carton Pallet saved with Subset Sum and target 1234567.25 mm³. File → New document retired the open example. File → Recent Documents… → Open “Mixed Carton Pallet” restored the same objective and exact value and showed Saved in this browser. The browser console had zero errors across the sequence.

In the same 3D preview, a 500000000 mm³ volume solve with work limit 1000000 started as run 1. Glassware carton accepted count 2 → 3 and the row displayed 3 and 1/3 while the same run remained Running · Compressing (4/4). Euro pallet 1200 x 800 accepted count 1 → 2 and its row displayed 1/2 while the same run remained Running · Compressing (4/4). The browser console showed zero errors.

In the 2D preview, Cabinet Panels with work limit 1000000 started as run 1. Back panel accepted 4 → 5 while the original run was Running · Compressing (3/5). HDF board 8 mm accepted stock 1 → 2 while the same run was Running · Preparing shapes (4/5). The browser console showed zero errors. Selecting a stock row briefly left the prior part inspector mounted, so the diagnostic must wait for the inspector Label field to show the selected entity before entering the count.

## Live stock kinds and cold document restore

On the disposable r3 preview, the 2D Artifact → Add stock action added the `stock-1` row to the Stock table while the same run 1 was Running · Improving (2/5). Selecting the new row revealed **Delete stock**. Removing that test-only kind cleared the table row while the same run was Running · Compressing (3/5). The 3D Artifact → Add container action added `container-1` (1200 × 800 × 1500 mm), and the row showed 1/1 during run 1, Running · Compressing (4/4). Selecting its row exposed **Delete container** and removal cleared it while the same run stayed Running · Compressing (4/4).

The follow-up opened separate browser tabs after previous sessions had saved documents. Both logged an actual cold-restore fault: `[os-shell] no stored document could be started TypeError: Cannot convert undefined or null to object` from localization during restoration progress. A recovered drawing was shown. This is distinct from the explicit Recent Documents reopen, which restored the edited pallet successfully. The cold startup error is still a release gate.

The r4 2D command reached live browser linking and stopped on another concurrently missing export, `conicalCap`, in the React section renderer. The r4 3D command was still in source admission. Separate fixes for the section export and cold stored-document startup are in progress.

## Native 3D release and cold restore, 17:15 UTC

The official r4 `nest3d` route returned exit 0 with native Vite candidate receipt `6e8f9745a30d1e8c8eb2efb23c168056a962247b9a7cec6464a434cffed226c9` and three native core witnesses. The independent candidate reader checked 169 raw files. This is the first accepted 3D candidate on the e983 component cut. The r5 2D build was admitted and had finished the pinned model staging. This entry does not record a Pages install.

In the 3D browser, opened Mixed Carton Pallet, chose Subset sum (volume), saved target `1234567.25`, and observed Saved in this browser. Reload automatically reopened Mixed Carton Pallet, without choosing a recent document or example. The exact target and objective remained and the console recorded zero errors. The test used the native r4 raw application at the prior loopback origin.

The `--cold-restore` mounted diagnostic repeated the round trip in a new headless Chromium context on a diagnostic copy of r4 3D with the Pages direct-delivery manifest. It passed, including HTTP and console checks. A run directly from raw Vite reproduced the same restored settings but detected two missing packed-manifest requests, as expected before Pages assembly. The direct localization oracle produced the expected determinate and indeterminate progress text, and reproduced the original TypeError when removing the two new schema keys. The managed repository test-file call timed out awaiting capacity.

## Native pair verified and withheld after a drag crash, 17:20 UTC

The official r5 2D route returned exit 0 with native Vite candidate receipt `07975c8f8bfa387ec5dc29a83bfdd1165d5a072cc8d50775f62407b9cd48e145`. Independent assembly bound 169 raw files per variant to the r5 2D and r4 3D native receipts, checked all three published Nest Wasm cores and verified the paired Pages routes. This stage remains diagnostic.

A real 3D browser drag then found a release blocker. While numbered run 1 was Running on Mixed Carton Pallet with Subset Sum at 500,000,000 mm³ and work limit 1,000,000, the inspector changed the pallet width from 1200 to 1800 mm. The guest confirmed selection `copy:carton-large#1` at 600.0, 0.0, 0.0 mm and the viewport confirmed the moveX handle. A physical drag from (542,373) to (557,380) triggered `f64::clamp` with min 1078.21646781 and max 1078.216467809605. The worker died and the shell closed the document. An earlier drag at the default width was rejected as outside the container and left the position unchanged. These observations refer to r4 3D and were made on a test document.

See `spatial-reversed-fit-interval.md` for the continuous support-placement interval repair, the exact Rust regression and the SQLite comparison. A fresh native 3D release was queued to capture the corrected model. The site in the user's Pages checkout remains at the earlier installed generation.

## Corrected model cut

The next native 3D build froze `8b4d4da4d2a1124ae0e34494097fd91e9efcb7489a5ca12255eb5aa80a63c7bb` at `/Users/ueli/.l/3f08/c/8b4d4da4d2a1`. Readback matched live spatial placement source (SHA-256 `ae3267bc1bda35315a420963c68fc3169dadaa1a4edd234d0d2b0f2a00a637a2`), including both the fit guard and support-anchor regression, and matched live linear engine source (SHA-256 `51e71419a2b4cd8e83b1281398f1c6ab2929cc22ce38bfdbbf8b319a8d4ec4ed`). The managed emitter was stale because ten framework sources changed since the preceding cut and began rebuilding. The published model head still belonged to the old cut when verified at 17:23 UTC.

## Mounted pointer evidence on the diagnostic pair

The r5 2D route's new pointer diagnostic placed back#0 on HDF at (938, 563) mm, cleared selection, physically reselected the copy on the canvas, unpinned it, dragged to (1069, 563) mm and restored its pin. The Wasm and browser request checks passed. The solver was idle for this pass. Hover input was sent; the exposed 2D host metadata does not independently identify the hovered copy. See `planar-canvas-mounted-diagnostic.md`.

The r4 3D diagnostic widened the target during numbered run 1, selected carton-large#1, physically hit the moveX handle and moved the pinned copy from (600.0, 0.0, 0.0) mm to (784.0, 0.0, 0.0) mm. The same run was Running at all three checkpoints. No browser exception occurred on that trajectory. The exact extent inversion from the other browser layout remains a release blocker for this diagnostic generation.

## Live 2D and compact 3D checks on the diagnostic pair

The r5 2D active-run check used work limit 1,000,000. Run 1 reported Running · Preparing shapes (4/5) before the gesture and Running · Compressing (3/5) after it. The preselected back#0 was unpinned and physically dragged from (938, 563) mm to (1126, 563) mm. Pin-on-drop restored its pin. The check used four sheet copies after the provisional layout expanded. The separate idle check demonstrated canvas selection; the active check did not establish it or expose a hover identity.

The compact (1280 × 720) 3D drag diagnostic also passed on r4. This verifies a second real trajectory with the live target width change; it does not invalidate the prior witnessed worker crash. The corrected component still needs the packaged browser run.

The managed cleaner and cache collector finished without reclaiming meaningful space. Retiring our closed r3 diagnostic stage reclaimed 230.4 MiB. The native builds and the active r5r4 diagnostic files were preserved. Available fleet peers returned source that lacked the spatial fix; the corrected build continues through local admission.

## Curve accessibility and 3D hover

The r5 2D Curve pointer diagnostic moved the first vertex from (0, 0) to (46.92307692307693, 0) mm, preserved the other three points and restored the original curve. The keyboard diagnostic initially focused the Layout tab and timed out. With the actual focusable Nesting layout surface targeted, Right moved all four points +1 mm, Left restored them, and all five copy IDs remained. German example and solver labels passed in both editors. The current source inspector hint now tells keyboard users to focus the named drawing surface, in English and German. That wording landed after `8b4d4da4d2a1`.

The r4 3D hover diagnostic recorded host hover and host/guest selection for carton-large#1 during numbered run 1. An independent physical hit on the pallet cage produced host and guest hover for container:euro-pallet before click, then host and guest selection. Run 1 reported Running at all three checkpoints. The 3D build now in flight has the guarded placement interval and still needs these acceptance checks.

## Archive initialization compiler repair

The `8b4d4da4d2a1` component compile reached more than 700 native units and reported E0599 in `semio-plugin-instance-docs-envelope`: archive ingress calls `A::build_original_archive_initializer`, but the associated function was missing from ArtifactApp. No new model or native browser candidate was published by the time of this report. Native admission also reported insufficient growth for an actor-input crate during the same attempt.

The live ArtifactApp trait now restores the original-archive constructor using the awaiting-envelope replay owner already quoted by archive ingress. The existing original head, envelope and linked owner transfer remain in the ingress path. A new native 3D release was queued to capture the corrected source. The existing Pages install was held.

## Live Curve target and cooperative preparation

The r5 2D mounted Curve diagnostics raised the short-rail group quantity from 3 to 1,200 through the Quantity field and confirmed persistence after reselection. In the first-vertex test, run 1 reported Running · Preparing shapes (4/5) before the drag and Running · Compressing (3/5) afterward. The first point moved 46.92307692307693 mm along X and the other points stayed unchanged. In a separate whole-target test, the same numbered run reported Running · Constructing (1/5) before the drag and Running · Compressing (3/5) afterward. The cross moved all four points by the same 46.92307692307693 mm. Each diagnostic restored the original points.

The corrected managed Curve harness exited 0 after compiling isolated live engine, preparation and job source. It checked warm output parity, 1/2/7-credit progress, pinned seeds, cancellation cuts and one-credit row retirement. Paid retained allocation and teardown, full native crate integration, and mounted proof of the next-cut preparation change remain separate checks. See `curve-paid-frontier.md`.

## Exact c4 retry after storage recovery

The native archive repair attempt captured `c4d2491fc55dd8a4088424a0d6066737823a6243903c18d385c512c51217cb1b` at `/Users/ueli/.l/3f08/c/c4d2491fc55d`. Readback matched live spatial fit and support-anchor code, Curve preparation, the restored ArtifactApp archive initializer, and the localized active Curve Fill refusal. The first attempt stopped before compiling at the native disk growth check. The reported shortfall was 2,463,302,564 bytes.

Exact-lane retirement through the repository unit-cache owner removed the superseded descriptor lane `q40f211` and the already-published prior NodeGraph and surface support lanes `p2ed97e` and `p05e49f`. The guards rechecked each lane under its collection claim. The previous published descriptor and model bytes remained available, and the active external Remodel lane remained held. The Nest model lane `pc157ce` returned held and was preserved. Free space measured 10.157 GiB after this recovery. The 3D retry is using the retained c4 checkout without recapturing; its 2D partner waits for a new independently verified model.

The 2,593-module live browser linker reported no unresolved imports after repairing cone and sphere section linkage and the solid cutter's analytic import. Cone and cavity tests passed 11 tests with 1,753 assertions. The extracted spatial interval and support-anchor Rust tests passed 2 of 2; the SQLite comparison passed five neutral vectors. See `section-linkage-repair.md` and `spatial-reversed-fit-interval.md`.

## Resumed model build and final diagnostic interactions

The retried c4 browser-site path built and staged the archive-aware descriptor emitter. Its next phase waited for declared compiler image headroom. The old Nest model compiler lane `pc157ce` later had no live holders, restart hold, build lease or compiler, and the exact operator then reported eligible. The prior published e983 component was independently hashed outside that lane before guarded retirement. Free space measured 10.415 GiB afterward and the same c4 command reached the native model compiler admission phase. The subsequent memory-growth request was still pending at observation.

The r4 3D Subset Sum test chose a feasible exact target of `500000000` mm³, survived objective changes and inspector remounts, and reported `500000000.00 / 500000000.00 mm³` in run 1. A separate idle Fill on the verified diagnostic pair finalized and increased the mounted Report's placed-copy count from four to twenty-six. See `subset-fill-mounted-triage.md`.

Latest targeted dry-run still emitted the generic unmounted image message even though the live collector now distinguishes refusal gates. The exact lane operator remained usable, and the revised cache collector remains a separate verification task. See `rust-gc-active-selection-repair.md`.

## Linked-child generation render repair

The c4 native retry passed the archive constructor boundary. After automatic memory retries it reached 748 units, then the Rust compiler reported six E0061 errors in instance rendering: the original ToolRun view and time-travel render snapshot each require the live child-content generation. The original C4 build did not publish a new model.

Each of the three render projection paths now forwards the live child-content generation through both calls. The member render and retained command consumers also forward the generation owned by their current or admitted child view. An independent scan found no additional calls with the stale arity. The existing linked-child integration law checks that a current generation can render the provisional overlay and a changed generation excludes it. See `render-child-generation-repair.md` and `ledger-callsite-audit.md`.

The obsolete q85345d descriptor compile lane was retired through the exact owner after verifying that its binary bytes independently survive in both the artifact publication and the browser descriptor tool. Free space measured 11.002 GiB. The new build uses a release-mode model-only admission, with both browser variants to use the independently verified model when published.

## 19:08 UTC compiler admission and Fill persistence

The dependency collector's dry run planned zero generic targets and the optional Bun download-cache purge. The owner completed its lease-guarded purge. The immediate host sample showed only about 40 MiB additional free space, despite a 3.24 GiB allocated-entry estimate.

The component run owner dry run identified two settled Nest runs for report-only trim and one older settled Remodel run for retirement. Its actual run removed those three, reported 1.33 GiB recovered, and preserved the live Remodel run. The next host sample rose from 8.3 GiB to 9.63 GiB. The 7ab Nest model passed compiler-image admission and moved to its managed memory-growth gate. Both browser releases remain gated on its independently verified model receipt.

At 19:07, retired c4 Nest compiler lane p6ddd3d showed no owner records, build users, or compiler processes but retained its restart protection through 19:13:32 UTC. The scheduled stock exact-lane operator will recheck ownership and retention before any collection. It has not yet retired that lane.

On the authenticated diagnostic r5r4 site, a real idle 3D Fill run raised the placed count from 4 to 26, and its saved pallet independently showed 26 after cold reload. The first combined browser probe failed in its timing instrumentation after the reload reset its observer; its recorded placement result is still available. The timing window now closes before the page reloads. The same combined probe also timed out locating the correct stock inspector. Existing manual count and kind traces stand; an updated automated probe remains to run. The fresh browser release is still unpublished.

At 19:13 UTC the c4 lane restart retention expired. The exact stock operator reported p6ddd3d eligible and removed only that lane. The next physical free sample was 11.98 GiB, up from 10.48 GiB at 19:12:58 UTC, with other build work in progress. The first 7ab native pass reached 685 completed units and the managed tool automatically retried after compiler memory admission released unit locks. The source cut and verification requirements are unchanged.

## Exact model published at 19:33 UTC

The native model command exited 0 after a third compile attempt on the same immutable checkout. The previous 799-unit pass waited unsuccessfully for the 3D v1 unit's memory grant. Compiler-ceiling messages were informative under both live and pinned report policy; no policy threshold was changed. The successful attempt reused 799 compiled units and produced the linked component and model descriptor.

Independent readback verified 13191 source witnesses against checkout 7ab366af9544abf76a26359728857492deec5545ae4705b5c3221f4c6ad7a548, model generation 3721771cf1ebb87961cf1f1c, source tree 1955461ba9a7772514f8c0dc66ab83a1e5fb3e05ce3d152d92a4d8578453789a, and raw Wasm SHA-256 8966bd2253762d48b474751214776eb6b50e350b2bc8053edc08daf046b3e265. The checker also required the spatial fit correction, Curve changes, archive initializer and all three render generation consumers. Both browser release producers have started from this exact cut. No Pages installation has occurred.

## Browser descriptor gate and live source recapture

Both browser producers reached the exact held-model gate after compilation and native transpilation. Each rejected the JSON in frozen 7ab because its authored bytes differed from model generation 3721771. The released model producer had refreshed the live JSON and Pack, which now byte-match that model; the immutable 7ab snapshot correctly retained its earlier bytes and was subsequently retired by normal retention. A separate live comparison found six newer Rust source rows, so the existing model cannot authorize the next source cut. A new stock capture is in progress. The pair watcher now checks both authored descriptor files against the verified model before spending resources on browser packaging.

A clean independent mounted r5r4 run verified idle 3D Fill from 4 to 26 placements and all 26 after reload. The same run observed visible 2D copy-hover ink without selection and found that it did not clear on canvas exit. The current source likewise lacks a guest clear event on Canvas2D pointer leave. A separate coherent repair is in progress. r5r4 remains diagnostic and was not installed.

## Descriptor recapture and browser dependency checks, 2027-01-01

Stock capture 798f9be0ad0546a7fccc52f52f305fe19cbc08d52f2a6c526ace428e48276e80 sealed successfully. Readback matched that manifest digest and both authored descriptor hashes from generation 3721771. The old model still fails six source witness rows, as expected. The native producer is running against the explicit new immutable path. Its exact-receipt comparison, paired browser release and browser acceptance are independently queued. The Pages checkout has received no new installation.

The actual live distribution linker detected one unresolved import at 04:29 UTC. The natural file source imported the existing bounded Blob slice reader without its export. After restoring the export, live linkage resolved all 2,632 modules with no reported problems. The focused Canvas2dHost suite passed all 9 hover tests after binding the action names as SQLite values. The separate bounds suite passed all 15 cases and the SQLite hover-leave fixture passed 5. The native Nest2D leave action and visible clearing still require a mounted candidate that includes the new Rust dispatch.

Reading the preserved r5r4 browser receipts directly also confirmed the automated live stock-kind route on both variants. It created and deleted stock-1 in Nest 2D and container-1 in Nest 3D while the original numbered run reported Running at all three checkpoints. The separate quantity diagnostic and a repeated kind probe had locator timeouts, so the positive traces establish function for those runs without claiming repeatability.

At 04:37 UTC, the 798f descriptor prerequisite exited on E0004. Its immutable Store operation receiver predates the exhaustive PrefixedOctets arm and cannot compile against the newer Pack text enum in the same cut. Current live source already routes that segmented key through the existing unsupported borrowed-key result. Another source capture and native model run started from the live tree. Its watcher requires the exact Store arm and the 2D leave action in the immutable source before starting release producers. Browser acceptance for this attempt additionally checks real 2D hover ink clearing.

The active replacement checkout is 1cf3577b9e6f83483b6a22677a7d0a489f8a17ea7c7d872761fbf96d2d66d5ec. Its sealed manifest digest and both repair sites were independently read back. The previous model differs from this cut at 142 recorded source rows, so no old model was accepted. The standard descriptor prerequisite continues to compile, with paired browser release and acceptance jobs waiting on new evidence. The fleet scheduler still returned HTTP 401 and zero registered remote execution slots during the latest host check.

At 04:46 UTC, the replacement native prerequisite completed semio_os_store_one_item_operation_wire, the crate that failed on the earlier cut. The rest of the model build is still in progress. A separate install watcher waits for a successful, exact browser acceptance run before proving the staged files again and performing the transactional Pages copy. It requires the destination to match the recorded prior inventory and preserves the checkout metadata. The queued replacement has not been installed.

At 05:00 UTC, the descriptor-emitter prerequisite completed. The Wasm pass reported 14.7 GiB free with competing writes of 6.7 GiB, its own expected 6.2 GiB and 2.8 GiB reserved. The exact stock collector independently evaluated and retired only the obsolete failed Nest lanes q5d0252 (798f descriptor attempt) and pa84d5d (7ab browser attempts). Disk readback showed 15.92 GiB available and the active job moved from disk admission to the compiler memory-growth stage. The Curve priority working-tree implementation is outside this frozen release cut. Its independent schema, SQLite and source identity checks passed, and the 512 MB isolated solver test is queued.

### January 1 verification checkpoint

The exact `1cf3577b9e6f` local Wasm build is progressing and remains under its existing publication and install witnesses. The subsequent editable linked-mesh example, Curve processing-order inspector, and World3d late-content fix are outside its source cut and will require another verified build. Reclaimed 240,513,024 bytes from the obsolete generated `site-r5r4` stage in `20270101T052601113Z-908-w1d2kl`; kept both raw variants and their verification logs. The GitHub Pages checkout has not been updated by this stage.

The first `1cf3577b9e6f` Wasm pass returned 101 after the host denied two compiler growth requests. The release driver automatically reused 762 compiled units on its next pass. It is waiting for its 1,393 MB growth request, with no new product compile error identified. A scoped input-product collector removed 12 unheld cache generations and accounted for 777,220,096 additional reclaimed bytes. Physical headroom observed immediately afterward was 12,382,433,280 bytes. The fleet scheduler still answered 401 with zero execution workers and both candidate worker readiness requests could not read the fleet store. Native work continues through the existing handles.

At 05:40 UTC, the retry advanced past the initial growth request and issued another for 981 MB. Browser acceptance and installation still await the exact model proof. Inventory check `20270101T054051492Z-34134-w5ekxx` verified all 516 prior managed Pages files byte-for-byte, with the local README and Git metadata excluded from package custody. Next authenticated cuts can request the additional mounted `linked-mesh` and `curve-order-live` checks.

At 06:04 UTC the existing frozen-model worker remained live in an automatic memory retry. The stationary hover and Curve group removal edits are in the live tree after that model cut. The refreshed scoped repository limits run completed with six near rows and zero over. New authenticated cuts can now also request mounted `curve-hover-stationary`, `curve-remove-live`, `live-stock-count`, and `live-stock-kind` diagnostics.

### January 1 native model result and latest release start

The 1cf3577b9e6f native release completed successfully. It reused 804 units, compiled the final nine, and published model generation eae22f6b435271f9597000b9. Independent readback verified all 13,269 source rows and the model Wasm hash 2869c7f7e94892fdcdea36b9d632f7ecdb4876e44dcdaadb211399872b16342f. The frozen JSON descriptor differed from the retained model, so browser packaging and installation ended before producing a candidate. The live JSON and Pack pairs at 06:16 UTC both matched the new model.

Current WIP includes subsequent Curve and hover changes absent from that frozen checkout. Run 20270101T061622474Z-18910-o1c3x1 started a new stock native build through the sequenced exact release runner. It takes its immutable source cut after admission, checks the model, recaptures refreshed descriptors if needed, builds both site variants, and runs the mounted checks before any transactional installation. The existing destination baseline remains the previous Pages package. No eligible large ticket-only deletion was demonstrated by the scoped stock cleanup review.

The next capture was 396cb8c1bc8b. It included the corrected Curve inference schema and predated the final World3d event-source guard. The descriptor prerequisite was refused before compiling because compiler lane q2338bf lacked 1,660,738,601 bytes above the platform reserve. The repository's exact lane guard said the earlier descriptor-only lane q0ca56c was eligible, then reported it removed. Physical free space measured 11,127,054,336 bytes immediately afterward. The old model lane pac7e3b remains held and was preserved. The generic unit-cache dry run nominated another agent's earlier Remodel lane and no similarly large superseded Nest lane, so it was not run destructively.

Run 20270101T062402354Z-49507-5nl83y re-entered the stock native build after that cleanup. The browser package and installation still depend on successful native, descriptor, receipt and mounted checks. The fleet hosts section continued to report zero registered remote slots and HTTP 401 on the remote-execution scheduler. A separate bounded stock fleet test request is waiting for the local replica to publish a fresh source position.

At 06:28 UTC the stock snapshot owner retired the exact failed 396cb8c1bc8b checkout after checking its full manifest digest, origin, terminal owner and live-holder fence. Physical free space reached 12,039,643,136 bytes at 06:30 UTC. No other workspace's lane or source checkout was removed. The retry remains in the stock memory queue.

The mounted suite now includes Curve structure editing, stationary 3D hover departure and re-entry, and supported-workload 3D unpin/repin while the run reports Running. The stock count observer now selects the exact table row and checks both the edited and restored quantities after reselection. Synthetic 2D and 3D checks pass for that observer. The old Pages package reproduced the stale 3D hover failure and served as a baseline for fixing the stock probe. All newest-package browser checks still require an authenticated staged build.

The scoped 2D and 3D source limit run had seven near rows and zero over-limit rows. Both browser linkers passed after the shared renderer assets and WGPU natural-file implementation work. The explicit mounted fleet store made current worker-readiness records readable but still could not dispatch the focused Darwin typecheck. Recorded additional capacity evidence on existing fleet blockers g1-m18-1334 and g1-m07-994 and linked the duplicate Curve harness issue. All 516 previous Pages package files passed byte-for-byte readback in 20270101T063224638Z-98597-sp2r0h.

### Current release custody

The active retry is run 20270101T062402354Z-49507-5nl83y, session 26330. At 07:11 UTC its producer had been in the repository memory queue for 2,782 seconds because earlier requests had priority. It has not captured a source cut or started compiling. The background runner still owns the ordered native, descriptor, paired-browser, mounted and transactionally verified Pages sequence. It only installs after the mandatory browser gates pass. The independent Curve engine harness is session 27236 and likewise remains queued. The ticket stays open.

The prior native model succeeded and verified its source and Wasm but could not authorize a browser build because its frozen descriptor differed. The next cut reached an actual disk refusal and was retired through the stock owner after a terminal and exclusive-lease check. The current retry remains under stock admission. Local cache and fleet observations supplied no remaining safe eligible reclamation or scheduler route that could independently advance this exact release.

The current working source also includes the bilingual Curve-ready stage, consistent Curve ordering schema, stationary 3D hover refresh, and the renderer preview and native-picker linkage repairs. The documented standalone, focused browser and independent fixture checks passed. The newest native component, mounted interaction suite, and GitHub Pages installation remain outstanding. The existing destination inventory had all 516 prior managed files intact at the last full readback. Concurrent Fill on a regular Curve run still needs the durable parent-run and gesture fence described in active-fill-host-next-cut.md.
