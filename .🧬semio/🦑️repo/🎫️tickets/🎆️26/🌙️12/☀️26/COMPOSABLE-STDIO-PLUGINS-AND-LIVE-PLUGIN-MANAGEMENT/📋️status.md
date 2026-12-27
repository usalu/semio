# Composable stdio plugins and live plugin management

The stdio component supplies shared protocol and catalog code. Each format family owns its native codecs and the editor or viewer apps it declares. The source split dedicates `stdio-office` to CSV, TSV and XLSX, moves DOCX, PPTX and IDML to `stdio-documents`, and moves AVI and MP4 to `stdio-video`. MP3 and WAV stay in `stdio-media`. App and playground IDs stay attached to their artifact, and the family components declare shared stdio prerequisites where needed.

The composition roster supplies the manifest tags. Browser and native catalog projections carry tags before activation. Plugin groups overlap. A dependency can be loaded on behalf of a selected group, and an unload is refused when it would leave an open session or an active dependent without its plugin.

React exposes group controls and cancellable progress in shell settings. WGPU exposes group controls in its marketplace. Native WGPU can replace eligible loaded bridge entries and resolves unload dependencies in memory. React stages its replacement handle and publishes its registry entry after admission. Browser WGPU unload retires the worker-owned handle and clears activation state. The browser Hub path now acquires immutable verified bundles, probes each declared component, verifies replacement bridges and prerequisite versions, and commits the group through a worker transaction. The worker also retains an externally admitted replacement as the deferred activation owner. The WGPU marketplace routes an individual update through the same admission path as a group. The browser wasm and deployed Hub journey remain to be verified.

## Verification

- `repo test-file` passed the final tag-selector suite with 30 assertions. The production TypeScript selector also passed six portable cases in Node, and its validator matched Ajv on nine valid and invalid tag arrays.
- The production TypeScript browser catalog receiver and Ajv agreed on all three catalog tag cases.
- The React group planner passed seven repo tests, including all six portable cases and an independent dependency-order check against Graphlib.
- `repo test-file` passed the four React group-step tests. The additional aborted-install case passed in a focused Node run. The isolated production hook wiring check passed for dependency order, load, unload, reload, refusal, suppression cleanup and progress. The React renderer suite and semantic typecheck remain unverified.
- Ajv admitted the 13-owner stdio composition roster. A supplemental check verified all ten format assignments, four affected owners' registration order, all generator marker pairs, and agreement between the ten affected library and component manifests and the Cargo workspace and lockfile.
- `repo test-file` passed the portable stdio composition ownership and tagging test with 38 assertions. The six natural-file roster tests passed with 365 assertions and verified the authored owners for all 91 editor routes. The two media browser fixture cases route to their owning plugins.
- `repo test-file` passed all six production-preparation tests with 299 assertions on the owner-aware inputs. Repo verified that all 387 files used by that run were unchanged in the shared tree.
- `repo test-file` passed 49 tests across the kernel asset cache, WGPU loader and turn drivers, and WGPU descriptor asset admission. Repo verified that all 978 files used by the run were unchanged in the shared tree.
- Native factory owner admission passed 31 portable contract cases against Ajv. The 35 current factories select the shared stdio provider and reproduce its published receipt projection byte for byte.
- `repo test-file` passed seven owner identity cases for the native provider contract against Ajv. The Rust suite for exact subset and cross-owner rejection stopped on the missing DWG package before compilation.
- The fleet verification request could not obtain a live replica cut. Local Rust, TypeScript and descriptor-generation requests have encountered memory admission and project-graph queues. The graph reported a missing file-drop stylesheet import, which now has its stylesheet at the imported path.
- Descriptor generation run `20261226T180516555Z-73038-3y6yjq` waited for host memory and then failed graph admission with `NATIVE_INPUT_ADMISSION` and reference `f7832746`. The shared DWG workspace lists four missing AC1024 member manifests. Fleet blockers `g1-m11-873` and `g1-m11-874` record the two failures.

- `repo test-file` passed the WGPU browser replacement probe and transactional staging tests. Its final stage suite passed four tests and 20 assertions on the same-generation barrier, complete preparation, cancellation and retention of the old handles after failure. The WASM renderer check and the focused semantic typecheck are in progress.
- The native owner publication suite passed seven cases covering owner identity, publication location, digest and cross-owner refusal. The live producer now emits the full set of owner-specific receipts separately.

- The WGPU deferred remount regression passed independently and through `repo test-file` with eight assertions in run `20261226T195119864Z-3228-8gcjjf`. Repo verified all 401 inputs of that final run were unchanged in the live workspace. An earlier run exited 75 on a duplicate tag validator declaration that has since been removed.

- The fleet accepted the remote Cargo syntax for a targeted video build and refused placement because no compatible host had the required 2 GiB available. The targeted local Rust, WASM and descriptor checks are still queued.

- The WGPU semantic typecheck completed on an earlier snapshot and identified a missing `acquireHubPluginGeneration` import. The live frame worker now imports it from the worker asset module and a fresh targeted check is queued. The older snapshot used stale generated framework outputs and reported unrelated errors outside the scoped files.
- The production trusted catalog builder accepted all 12 live source publications. It confirmed the exact factory counts and the sole JSON editor target, and reported that all 12 release components were absent. An independent workspace audit checked all 156 stdio Cargo memberships and direct dependency names against the repaired Hub lockfile. It did not run Cargo resolution.

## Release status

The split requires fresh JSON and packed descriptor pairs from the component generator. Nine existing pairs have the current authored tags. The PDF and media pairs disagree with the authored tags, and the documents and video pairs are absent. Existing native descriptors still reflect the prior codec inventory. A full host smoke test remains necessary to verify the generated inventory and the lifecycle against the rebuilt Wasm modules.

The production generator now publishes 38 artifact definitions and 35 native codec receipts across 12 providers. Each receipt follows its artifact-authored component owner. The base `stdio` provider owns Markdown. The other providers are BIM (1), binary (2), CAD (3), documents (3), image (7), media (2), mesh (5), office (3), PDF (2), text (4), and video (2). The actual generated catalog passed strict Ajv validation. Independent checks verified all 36 published protocol digest references and kept the JSON editor target with the text provider. The generated guests declare their owned runtime assemblies, artifact kinds and catalog commitments. Rust and live host verification remain pending.

The three required DWG manifests arrived in the shared tree. An audit of 45 current DWG TOMLs found every workspace member, library root and explicit path dependency. Descriptor run `20261226T192243400Z-6237-j8cuo9` passed Cargo manifest admission and stopped graph planning with exit 75 on two imports of the absent backbone worker close receipt module. Fleet blocker `g1-m11-874` was resolved for DWG. The backbone close receipt parser and schema subsequently arrived in the shared tree. The component generator retry `20261226T193147713Z-24405-m4qfi7` captured a new source snapshot and started scanning the project graph after waiting for host memory. The first Rust manifest test failed on three test-only label conversions. Those fixtures now use explicit data labels and the rerun is in the host queue.

```sh
repo components describe stdio stdio-text stdio-image stdio-media stdio-video stdio-cad stdio-bim stdio-mesh stdio-pdf stdio-office stdio-documents stdio-semio stdio-binary --profile prototype --language=en
```

[Stdio family notes](📓️stdio-family-catalog.md) · [React shell notes](📓️react-plugin-groups.md) · [WGPU notes](📓️native-plugin-groups.md) · [Native codec ownership](📓️native-codec-ownership.md) · [DWG build blocker](📓️dwg-workspace-blocker.md)

[Codec family roster](📓️codec-family-roster.md) · [Native reload preflight](native-reload-preflight.md)

[React hook verification](📓️react-hook-verification.md)

[Hub workspace and lock audit](hub-stdio-lock-audit.md)

## Pending verification

- Component descriptor generation `20261226T193147713Z-24405-m4qfi7` advanced to graph store admission after the live owner scan.
- Targeted video component check `20261226T195440897Z-13971-ara1wi` and Hub locked metadata `20261226T195119887Z-3227-npoz7u` are waiting for native host admission.
- Browser worker WASM compilation and the corrected browser semantic check are also waiting for host admission.
- A live host smoke run still needs the regenerated component artifacts and matching descriptor pairs.

## Dependency lifecycle follow-up

- The shared planner cases exposed two React issues. A running plugin prevented its on-demand dependency from unloading, and an unavailable on-demand dependency prevented an ordinary load. The production planner now uses required edges for closure, ordering and retirement. Seven portable cases and an independent Graphlib ordering comparison passed through the repo-hosted production runner.
- Browser WGPU now retains the exact URL, required dependencies and version of each verified replacement. Remounting resolves its admitted dependency graph, refuses a mismatched pinned dependency before mount, and uses the committed replacement version for active dependencies. The production remount regression passed with a newly required decoder, refusal of the wrong version and recovery after verified dependency replacement.
- The shipped-fleet law now checks the actual native codec owner inventory for every package separately from hosted document-runtime coverage. Its Rust execution remains pending.

[Runtime dependency audit](runtime-group-edge-audit.md) · [Descriptor build route](descriptor-route-audit.md) · [Shipped fleet law](📓️shipped-fleet-native-ownership.md)

## Native descriptor follow-up

- The previous descriptor carries duplicate logical kind rows for GIF and PDF, one per standard. The newly split guests would have emitted the same duplicates, which their exact native owner admission rejects. The generation path now selects exact authored factory IDs and consolidates identical logical kinds through the same Rust projection used by the catalog. It rejects conflicting specifications for a single kind ID. The production corpus regenerated and all 11 generated family branches with factories matched their actual trusted receipt rosters. Rust execution of the dedicated multi-standard law remains pending.
- Hub lock cleanup removed four obsolete direct dependency references. The missing archive-byte-references test module was added with query-shape, bounded-output and budget-refusal tests for its mounted functions. Focused `repo limits` then passed for 10 files, 3 manifests and 4 compile units. The Rust execution remains pending.
- The previous fleet build declined a stale source cut. A fresh cut from this machine was observed and run `20261226T202239735Z-8739-3j56ta` requested the exact video Wasm component and passed the cut check. It cancelled before worker execution after 1080 seconds in pinned source and lock preparation. An existing typecheck source snapshot had no complete workspace tree to carry as an alternative.

[Native build recovery](native-build-recovery.md)

- The native manifest compiler finally ran and exposed one more old `LocalizedLabel` conversion in the tag test fixture. The fixture now uses `LocalizedLabel::data` and the corrected Cargo run selects the current exact test name, `plugin_tags_tests::selects_unique_plugin_ids_by_exact_tag`. No passing Rust result is claimed yet.

- Both corrected native tag test routes stopped at the shared compiler lane limit after the localized-label fixture fix. They required about 4 GiB for a new lane and only about 2 GiB of idle lanes were eligible. The old-cache dry run found zero reclaimable entries in the selected areas, so no cache or active build was removed. The dedicated retry was cancelled after repeated admission refusals.

## Group reload follow-up

- React group reload now replaces the selected plugins only and installs missing prerequisites in dependency order. A loaded prerequisite outside the selected group is preserved. The direct hook regression showed the previous unwanted reload and now passes both shared-prerequisite cases. All nine portable plan cases and the Graphlib comparison passed through the production planner.
- The isolated native compiler built the production ordering and native-kind functions in a small standalone test harness. Its two tests passed for the earlier shared group cases and the distinct/multi-standard kind behavior. This is native algorithm verification and does not compile the application crates.
- Current release audit confirms eleven existing pairs are from an earlier generation or contain obsolete tags and two pairs are absent. No fresh component binary or complete release was established.

[Current release-pair audit](release-pair-audit.md)

## Live metadata and watcher follow-up

- React now selects groups from the current resident manifest and retains source-listed programs across unload. The production hook check covers changed tags and dependencies, locally installed programs, source withdrawal, and source withdrawal during retirement. Five portable roster cases agreed with Ajv.
- WGPU browser group display and dependency planning now use admitted manifest metadata after reload, and retain the last verified reloadable generation across unload. Native WGPU also builds its group roster from the actual local catalog and refreshes it after a successful operation. Six portable metadata cases matched the independent JavaScript oracle and Ajv. The extracted native roster function compiled. Its execution was cancelled after it queued for capacity.
- Native automatic reload now admits only changed local resident entries through the explicit reload path. Four portable watcher cases matched Ajv and the independent JavaScript oracle. The native watcher and full renderer runs remain pending.
- The manifest tag fixture now exercises omitted tags and both Rust packed admissions. The TypeScript selector follows the Rust UTF-8 ordering, including when a supplementary-plane ID sorts after a private-use ID. The focused production TypeScript and Ajv check passed 13 admission vectors and four tag selections. The isolated Rust checker passed two tests against the previous portable fixture snapshot. The full serde and controlled packed decoding run is still queued.

[React live group roster](📓️react-live-group-metadata.md) · [WGPU live group metadata](📓️wgpu-live-group-metadata.md) · [Tag admission](📓️plugin-tag-admission.md) · [Native watcher](native-watch-reload.md)

- Native app activation and PDF source intake now verify the exact bytes used for compilation against the selected descriptor's component pin. Four portable cases agreed with Node's SHA-256 implementation. All four tests in the combined isolated Rust regression suite passed. They cover nine portable group-order cases, four watcher-selection cases, four generation-pin cases, and multi-standard native kinds.
- The latest production catalog run admitted 38 definitions and 35 receipts across the 12 native codec owners. It generated a 30,207-byte catalog projection. The released components and their descriptor pairs remain pending.

[Native component pin](native-reload-preflight.md)

The parser accepted all 13 current Rust files checked across live group planning, watcher dispatch, activation pinning and manifest admission. The repository diff scan reported existing whitespace changes elsewhere in the live workspace and none in the changed native activation, watcher or manifest files checked for this pass.

## Mounted source recovery

- A scoped source check exposed seven missing module files through eight path declarations. Three DSL declarations now point to the same recovered authored test bank. Its source is unchanged and scoped repo limits passed.
- The deleted original-storage test mount belonged to a superseded copy of the allocation implementation. The active allocation-return crate contains the complete migrated tests and its portable receipt law. The obsolete source was removed and scoped repo limits passed. Both typography test mounts now contain substantive coverage. Their Rust execution is pending. The widget kit also contained two dangling declarations with no implementation or callers. The declarations were removed, the existing synchronous APIs remain available, and scoped repo limits passed.

[Mounted source audit](mounted-source-audit.md) · [DSL test bank](dsl-test-bank-repair.md) · [Original storage source](original-storage-source-repair.md)

[Typography test mounts](typography-mounted-tests.md) · [Unimplemented widget cursor declarations](mounted-wgpu-cursor-audit.md)

Scoped repo limits passed for the current manifest tag and React lifecycle files after the repairs. The React hook also passed the dependent-arrival regression during group unload.

React replacement candidates now validate their resident required closure, dependency pins and active dependents before retirement. Eight portable cases and the Graphlib comparison passed through the production guard. Full React hook and type tests remain pending shared capacity.

[React candidate dependency admission](react-candidate-dependencies.md)

The fleet reported fresh worker heartbeats. A new exact video Wasm build was requested on g1-m14 as run `20261226T211744289Z-1644-ehkd4c`. The original local descriptor run continued through the second owner planning round. Neither has published the release pairs yet.

The request to g1-m14 exited 2 before worker execution because this checkout had no live replica cut. Local replica status confirmed a fresh daemon heartbeat, so the daemon was left running. The scoped native kernel, group action and typography source gate passed with 36 files and three compile units.

The admitted browser worker check exited at the authentic compiler launcher gate. It had been invoked through the lower-level Cargo tool route. A replacement check is running through `repo cargo --store=shared` against the Framework workspace. The earlier offline Hub metadata request failed because it could not find `geo` in the local index. A dedicated online video Wasm build now uses the same managed launcher. Neither result is evidence of a source compile failure.

The managed test snapshot exposed an absent renderer-entry registry imported by both Vite and playground release inference. Restored the two declared paths and verified both production consumers against the portable Vite fixture.

[Renderer entry source registry](renderer-entry-source-repair.md)

The React local lifecycle now reserves admitted prerequisites through replacement publication, waits for unrelated in-flight prerequisites with cancellable dependency wait edges, and rejects cycles. Automatic acquisition respects previously suppressed prerequisites. The direct production checks passed. The focused source gate passed across 23 React lifecycle and renderer adapter files. The full callback, renderer and component generation runs remain pending.

The shared temporary proof folder was cleared before the ticket finished. The tracked regression files, reports and completed run records remain available. The final direct React dependency and renderer-entry checks were recreated and rerun.

The current authored tests were rerun directly. All 48 test bodies passed across React lifecycle planning, Browser WGPU generation staging and stdio/tag contracts. Separate React Testing Library and JSDOM checks passed for the production install, unload and reload hooks, including mutual dependency cycles and cancellation. The full renderer builds and release artifacts remain outstanding.

[Current authored tests](current-authored-test-execution.md) · [React hook runtime](react-hook-runtime-verification.md) · [Base guest audit](BASE-GUEST-CATALOG-SPLIT-AUDIT.md) · [Native admission audit](native-replacement-admission-audit.md)

The base guest now uses the prepared schema catalog and keeps its binary, Markdown, EPW and IDF runtime contributions. The heavy authoring catalog remains available to the native trust and receipt paths. Eight direct producer tests passed, including authored order, generated-file equality and native factory selectors. The Rust definition and complete descriptor parity tests are pending.

Browser WGPU now discovers required candidates from the selected generation, verifies the exact closure and pins in Rust, and publishes prerequisites first. The ten directly executed browser test bodies passed. Native WGPU now admits candidates through its existing worker compiler before retiring resident entries. A direct source law passed, but the Rust tests could not obtain a compiler lane. The native parser checks the actor ABI and does not guarantee component import linking. Native shell progress and cancellation are being moved off the held interaction checkout.

[Browser candidate closure](browser-candidate-closure.md) · [Native worker preflight](native-preflight-implementation.md) · [Managed partition recovery](managed-partition-recovery.md)

Managed test run `20261226T212107610Z-81572-bnm5xh` ended with both workers past their deadline and no reported test progress. Both authored bodies passed in the direct runners. The managed full callback and renderer requests remain separate.

The scoped source gate for the base catalog, composition producer, worker and native kernel passed across 78 files and four manifests. The renderer actor protocol still needs actual Rust execution. A freshly written replica cut was observed, but it was already stale when checked for a new fleet request, so no additional stale-cut run was started.

A direct detached sequencing fixture observed correct task setup, frame polling, current entry identity, cancellation, stale-state refusal and watcher retries at the source boundary. Native UI interaction and Rust execution are still pending. The native launcher’s current retained product source cannot publish a replacement into its already leased root, so a separate model generation feed is being evaluated.

The latest direct suite covers 61 authored test bodies across React lifecycle planning, Browser WGPU staging, stdio contracts and the regenerated composition producer. The browser now detaches replacement preparation from UI interaction, separates installation from reload cancellation, and checks exact resident JS handle identity at publication. The native source prototype passed bounded custody sequencing against a mock; the managed launcher still needs an authenticated generation and lease handoff. No new release pairs are present.

The later scoped source gate also passed across 22 files and three manifests for shell actions, plugin state, native frame application and the base catalog. The rust-only setup, descriptor generation, browser worker check, video Wasm build and formal callback suite are all still live. The managed doctor removed one dead zero-byte publication record without touching held artifacts. The ticket remains open.

[Completion audit](completion-audit.md) records the current evidence and pending deliverables. The six direct production and authored-test runners were rerun successfully on the current worktree. A fresh replica cut triggered a new exact video Wasm fleet request.

The managed fleet retry passed replica-cut selection, chose a worker and opened its content session. It is now preparing the source pins and lock. A direct worker-door run passed staged cancellation, separation from lazy installs, cleanup and completion wake. The browser check still does not exercise the rendered cancel control.

- Native generation bootstrap and offer fixtures now pass two portable tests, each comparing the repository validator with Ajv. The scoped graph collector recovered 292.50 MiB and the exact descriptor generation was resubmitted. Production broker loopback tests cover lease transfer and asynchronous rejection/shutdown with a controlled model source.

- The ordinary native launcher now passes the authenticated generation bootstrap through its existing owned auxiliary descriptor. The renderer consumes broker offers from its frame path and uses the existing mtime watcher for launches without a broker. Full native handoff, Windows descriptor inheritance, refreshed topology, component descriptors, and browser/UI verification are still open.

- Native hot swap now reacquires the published playground roster after startup and checks candidate source rows against the actual live checkout. The managed renderer’s exact published ABI is checked against every candidate. Source checks passed across six touched TypeScript files, both portable wire tests passed, and the real TCP broker passed metadata-only and superseded-offer races. Full typecheck, compiled Rust, and runtime verification remain open.

- Native reload now has a dependency-aware deferral planner to isolate active sessions and actor-held closures from independent replacements. Its seven portable cases agree with SQLite. The protected Hub launcher passed a real macOS combined fd3 delivery test. Exact Rust, descriptor, and Windows verification remain open.

- Native boot artifacts now use immutable generation directories. Actual repository lease tests prove an old generation stays readable while a successor publishes and concurrent writers preserve the retirement ledger. The accepted catalogue retains deferred insertions until they can mount. Descriptor publication, compiled verification, and Windows handle verification remain open.

- Native generation loading now reports progress from receipt validation through compile admission. The localized Cancel control targets the rendered operation, and the accessibility mirror announces progress. The compiled Rust exact-tag test and seven compiled deferral cases passed. Full renderer and descriptor verification remain open.

- React group controls now identify the tag in each accessible button and announce progress and results in a persistent live region. A real DOM check passed in English and German. The Hub lock repair completed with four local dependency rows and no external package updates. The protected launcher suite passes again. Descriptor and full runtime verification remain open.

- The compiled Rust broker passed 24 wire cases and real accept/retire custody. React group unload now works with a missing prerequisite and releases provisional suppression after cancellation. The 35 direct lifecycle cases and the focused actual hook check pass. The owner-only descriptor attempt still failed on a missing Canvas command owner, while the independent browser-tools owner is restored and schema-tested.

- The missing Canvas command owner is restored and the standard 13-component descriptor rerun passed command import checks before entering graph capacity admission. The isolated Canvas publisher and Ajv fixtures passed. The compiled macOS Rust pipe proof passed ten cases with the production Bun and Hub senders. Full descriptor publication, renderer smoke and Windows pipe inheritance remain open.

- The canonical descriptor verifier rejects all 13 current pairs, and the managed descriptor graph is scanning owner checkpoints. React hook tests now pass when disposal rejects after retirement, preserving committed suppression, reflecting the failed operation, and clearing shell bookkeeping.

- Browser WGPU now stages cancellable lazy installs with per-ID cleanup ownership. The direct race probe passed. The managed descriptor inventory completed initial admission and advanced to owner inference.

- Two-member React group retirement now makes one source read. The live hook test covers a source withdrawal during the shared read. Native artifact-open routing found a startup-catalogue bypass after broker acceptance, and the renderer owner is correcting it.

- The native artifact-open continuation now reads verified activation claims from accepted descriptors and retains the original open across detached closure preparation. A byte- and metadata-equivalent leased entry can open a new actor while startup actors stay on their original handles. These Rust changes still require compilation and a live open test. The browser accepted-generation unload/remount test passed.

- The standard 13-component descriptor run sealed a verified graph with 17 stale tasks, then entered the framework prerequisite after gaining capacity. The missing browser command blocker g1-m11-892 is resolved. No descriptor pairs have been emitted yet.

- Current managed run handles and the release verifier are recorded in [verification-runs.md](verification-runs.md). The framework and native transpiler prerequisites passed. The descriptor emitter, video and browser builds remain active under host capacity pressure. Native runtime tests have not executed, and the documents-only fleet request was refused before compilation. The goal and ticket remain active.

- The 3D group now has a shared validated tag across stdio and twelve other Hub plugins with 3D editors. React provides a cancellable refresh for newly listed group members, and the public trusted Hub index carries descriptor-derived tags. Direct source, fixture, and hook checks pass. The new dev WGPU roster cannot yet acquire IDs absent from its issued browser model. Production Hub live generation rotation, managed descriptor publication, and full runtime verification remain open.

- The production React installer now rechecks a newly listed ID with the same cancellation token used to acquire it. The direct hook proof passed both accepting a newly listed ID and cancelling its lookup before acquisition. Multiplexed listing also honors the same first-source priority as acquisition. The live handles in [verification-runs.md](verification-runs.md) were re-polled, including the authored-tag Rust request. No new descriptor publication, compiled renderer result, or Windows execution was established.

- React reload now completes after an approved retirement even when the directory worker close rejects. The actual reload and directory close regressions pass. The Hub audit traced generation-local codec selection and identified the remaining global IO and store registries that production rotation must account for. See [the reload audit](react-directory-reload-audit.md) and [the Hub rotation audit](hub-trusted-catalog-rotation.md).

- The portable Hub ownership probe passed after the boot state migration, and all 22 changed Rust source files parsed. An exact native clone-and-replacement test is under managed execution. The Hub still requires production rotation and revocation work. Browser WGPU's manual unload was found to invalidate on-demand state without retaining suppression, so its follow-up is active.

- The staged Browser WGPU fix now retains manual unload intent through failure and cancellation. The exact bridge owns its settlement, which prevents a late result for the same plugin ID from publishing or withdrawing a successor. Focused runtime proofs, authored staged checks, syntax and limits passed. See [the suppression report](browser-manual-unload-suppression.md).
- All outstanding managed build and test handles are still live. The dependent publication runner will start the remaining 13 tagged owner descriptors only after the stdio run succeeds and its output passes semantic verification. Running Hub rotation, new-ID Browser WGPU admission, published descriptors and live renderer verification are still open.

- The trusted Hub index now preserves exact dependency version pins and its real closure resolver rejects a pin mismatch before loading. Eighteen authored resolution bodies, the cache and list checks, and portable Ajv vectors passed. See [the dependency audit](hub-trusted-index-dependencies.md).
- Detached Hub verification, cut-bound browser demand and opt-in same-origin browser discovery now have direct exercised ownership paths. Production rotation and new-ID group admission still require full integration. See [the rotation audit](hub-trusted-catalog-rotation.md) and [the scope audit](browser-hub-scoped-discovery.md).
- The activation registry's compare-and-publish batch is used by normal registration and catalog startup. Eight direct tests passed. Prepared React candidates and exact retirement sets are in place, with joint roster and session publication still in progress. See [the manifest audit](activation-manifest-batch.md) and [the React lockstep audit](react-lockstep-reload.md).

- The actual React hook now replaces a coherent inactive group in one registry and resident-roster step. The A1/B1 to A2/B2 proof passed, and refusal and cancellation retained both predecessors. Active-owner protections and broad-group progress are being checked separately.
- Exact manifest ownership now persists across actor opening, extension cascade and checkpoint resume. Direct regression and existing component and asset suites passed all 31 cases. A stale actor is retired or refused when it has lost its admitted manifest.
- The scoped Browser WGPU worker can stage and publish only under the host's exclusive lease. Direct worker and host-router tests pass; the Rust shell action remains under implementation. The compiler has produced fresh units under the original managed command, and all 26 release pairs still need complete verification.

- Running Hub startup now starts the non-GIS catalog watcher. The watcher prepares and fences exact pointer revisions, swaps one complete generation, and retires old document grants and sessions. The captured generation controls protected writes and public readiness. GIS rotation still requires committer and recovery fencing. See [the rotation audit](hub-trusted-catalog-rotation.md).
- Browser WGPU Marketplace now exposes scoped discovery, per-plugin admission and tag controls. Direct worker and host tests cover a two-plugin publication and a partial retirement with an exact reported prefix. The mounted browser and managed renderer runs remain pending. See [the Marketplace audit](browser-hub-marketplace.md).
- The archive intent test mount was restored. The subsequent document-media test compile-unit budget warning remains under audit. The active descriptor emission still has fresh compiler receipts, but the verified published-pair checklist is open.

- GIS idle catalog transitions are connected to the watcher. Current-authority drain, exclusive quiescence check, parking, restoration and shutdown are implemented in source. The direct ownership and SQLite checks pass; the native drain laws and live publication smoke remain open. See [the GIS process audit](gis-inference-process-owner.md).
- The public archive tests moved to the existing integration target. Scoped compile budgets report zero over, and native laws remain queued. See [the native admission audit](native-replacement-admission-audit.md).
