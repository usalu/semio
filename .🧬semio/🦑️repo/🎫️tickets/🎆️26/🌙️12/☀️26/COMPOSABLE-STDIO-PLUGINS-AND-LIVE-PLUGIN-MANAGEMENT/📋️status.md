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

- All source work for the stdio partition, the shared group tags and the native, React and Browser WGPU lifecycle paths is in place. The authored and portable checks were rerun, including the actual React lockstep hook and Browser worker/host batch seam. The generated release assets and binary-backed checks are still required.
- The previous standard descriptor operation failed on source drift and a missing inherited Nx image. Its canceled retry left an orphaned supervisor. The verified process tree was stopped, normal dependency provisioning passed, and the repository now fails quickly if inherited Nx backing is missing. The standard snapshot-backed replacement and native smoke dependency runner are active. See [managed verification runs](verification-runs.md).
- Browser WGPU has an explicit, same-origin Hub discovery option and an authored mounted test. The Play relay does not yet issue the coupled variant-roster and relay capability that would enable it by default. See [the deployment boundary](browser-live-catalogue-discovery.md).

- WGPU group unload now retires independent resident members while reporting retained owners. Shared Bun planner cases and Graphlib checks passed. Compiled WGPU runtime verification remains queued.

- WGPU scoped discovery can be replaced or withdrawn through the owning mount. The worker applies availability before notifying Rust to clear stale rows and cancel scoped candidates. Both retained scope proofs and the extended mounted smoke source check passed. The managed mounted test and hosted Play issuer remain outstanding.
- GIS expiry now keeps both catalog and supervisor custody while the scoped SQLite task finishes. The SQLite/Ajv proof passed; the exact three-law Rust request is active.

- A prepared loopback WGPU server now has a scoped public module proxy and grant settlement recovery. The canonical loopback fixture and extracted worker race checks passed. The managed descriptor and native checks remain active.

- The ordinary and received-cut loopback Play launchers now issue discovery from the actual retained session when a Hub session is available. The final TCP/source proofs and source limits passed. The managed launch, dynamically reissued successor roster and advertised origin for wildcard devcontainer listeners remain open.

- Live Play receives roster changes on Refresh Hub list. A changed scope gets a fresh browser admission even when the Hub generation stays the same. Issued pages start without a scope request, and the real TCP proof passes transient failure and later refresh.
- Native generation waits now show the exact retained-capacity state without displacing existing actors. Real broker TCP cases passed.
- The descriptor publisher has a real source snapshot and its receipt followers are attached. Browser Wasm progressed to early compiler units and is managed through temporary admission retries. Published and mounted runtime results remain pending.

- Devcontainer WGPU discovery accepts loopback forwards with remapped ports. Actual wildcard TCP and authored scope tests passed, with the physical forward still to verify.
- WGPU group reload now partitions protected dependency closures on desktop and browser. Shared SQLite and Rust source proofs passed. Exact native tests remain queued.
- The broker now withdraws invalid pending offers and retries the current head while preserving accepted leases. The real TCP recovery passed.

- Browser staging now reports real discovered-closure progress with independent candidate deadlines. Twelve authored cases and the routed worker proof passed.
- Native pending advertisement rechecks the current roster and heads before preflight. The direct TCP race regression passed.
- Exact managed publisher, Wasm, native and follower handles remain live. Physical devcontainer forwarding remains unverified.

- Native pending offers reuse inspection after an abandoned response, with fresh roster and acceptance checks. The real TCP proof and source limits passed.
- The Browser WGPU compiler offload retry was interrupted. The local-only managed replacement is waiting for its compiler lane. Descriptor publication and its runtime follower remain live.

- The single-process Hub scenario now proves the exact split stdio roster and pins, with a second publication adding Office to spreadsheets. Six direct index cases passed independently. Real registry preflight remains pending managed generation.

- Native group reload now admits an independent replacement after it drops an old protected dependency, with nine direct graph cases passing.
- React mounted smoke requires a fresh reload outcome. The WGPU TCP proof preserved tags across a live scope change. Registered Chromium provisioning remains queued.

- Browser scoped unload now obtains and renews the current Hub admission. Worker, SQLite, host TCP and transport proofs passed.
- React group unload now retires admitted residents when provider listing fails. Hook regressions passed.
- The active Hub follower regenerates and checks the registry after descriptor publication. A real mounted WGPU harness is ready for the generated artifacts and pinned browser.

- React group unload now settles without waiting on optional provider discovery. Actual hook and neutral fixture checks passed.
- The WGPU mounted smoke now verifies Hub member actions even when a Hub-only row disappears from the local list. Six status cases passed.

- Native roster updates now defer branches that need a manually unloaded prerequisite while independent branches can proceed. Eight portable cases passed.
- Browser WGPU group staging keeps suppressed dependencies unloaded unless selected explicitly. Fifteen authored staging cases passed.

- React group cancellation respects the retirement commit boundary and reports the exact removed count even on cleanup failure. Direct hook and callback proofs passed.
- Broader module-loader verification discovered a missing live commit-order import. The existing commit-hold contract remains in the callers.

- Native unbrokered group staging now verifies the original tag selection again and checks the catalogue root, filter and broker mode before publication. Six SQLite cases and related native source checks passed.
- The restored React runtime helper unblocked the broader production reload, unload, directory close and lockstep proofs.

- React and native groups honor exact selected IDs when a required plugin was manually unloaded. React source events preserve manual suppression through async acquisition and retirement. Direct callbacks, six SQLite-backed selection cases and six native admission cases passed.
- Both WGPU shells show success only for settled, nonempty group operations. Five portable outcome checks passed. Managed descriptor, browser provisioning and Wasm checks still await admission.

- React source withdrawal now aborts and drains that plugin’s automatic work. The queue serializes each plugin’s changes, honors current operation owners, and aborts when its subscription closes. Eight portable regressions passed.

- Browser WGPU preserves the authorized Hub group snapshot across explicit reload cancellation. Scope changes still invalidate it. Portable checks passed.

- React group publication checks the committed source and exact tag selection. Three SQLite-backed cases and the production coordinator race passed.
- Both mounted smokes use the full Chromium launcher. The system Chrome WebGPU readback probe passed. The managed full Chromium provisioning, descriptor run and Wasm build are pending.

- Current descriptor bytes reject 13 owners. The tagged source routing and remount proofs passed. A pair diagnostic isolates the ten present JSON/Pack tag mismatches, the stale PDF protocol and two missing leaves.
- A stale replica watermark blocks fleet admission while local lanes remain capacity constrained. Source now renews the last settled cut during publish progress. Native compilation and activation are pending, and a live doctor watch remains armed.

- React group reload now merges exact replacements into the current resident roster, allowing compatible unrelated changes and refusing incompatible live dependents. Five concurrency cases passed.

- React single manual unload retains only reauthorized group metadata, including a coalesced refresh for multiple removals.
- Native WGPU accepts compatible unrelated resident changes during a group reload while rechecking exact tag membership and dependency identities. Six portable cases passed.

- Browser WGPU now preserves unrelated single retirement through a concurrent reload. Worker closure ownership and both shell grant checks remain enforced. Eight worker and six shell portable cases passed.

- Canonical four-entry Browser WGPU rendering produced eight artifacts from 591 exact modules. Chrome executed both emitted workers and verified the drag highlight lifecycle. Managed browser asset publication, Wasm, descriptors and mounted verification remain pending.

- Actual WGPU Vite worker serving, Chrome registration and clean teardown passed. Managed JavaScript generation is back in a durable native-run capacity queue. Wasm and descriptor gates remain open.

- The native Hub smoke now covers a mixed group replacement, all five group tags and withdrawal of retired module URLs. The ten-case portable oracle passed. Actual Hub startup remains gated by the generated registry and descriptors.

- Verified why the current deployed registry is empty. The descriptor audit rejected 75 channel-mismatched owners and found three missing descriptor files among the existing source rows. Both Hub preflight entry points now reject descriptor pairs whose forms or selected identity disagree.

- WGPU workers now validate before publication, and all four browser JavaScript outputs use atomic change-aware file replacement. The publication regression and real Chrome frame-worker proof passed.

- Real React Settings and group lifecycle code passed Chrome operations with fixture guest modules, including two-owner reload, cancellation and selective unload in one document. Managed releases and full Play mounting remain open.

- Actual React descriptor loading and activation registry publication passed in Chrome. A group can no longer replace a foreign registration for a newly discovered plugin. The browser test proves refusal, release, subsequent group admission and selective unload.

- Browser WGPU now publishes an admitted group in one activation transaction. The exact worker bundle and focused staging, foreign-owner, deadline, and scoped Hub cases passed. Managed builds and real Play mounts remain open.

- Ordinary Browser WGPU install protects live activation entries. Dynamic extension updates now stage a lease for shell admission, preserve the prior owner on refusal and serialize same-owner retirement and replacement. Seventeen repository cases passed. The fleet Wasm attempt ended with a stale cut after local tooling capacity timeout.

- Chrome exercised the complete extension lease sequence in the declared WGPU worker and verified the old handle survived refusal and cancellation. The fixture used served canonical receipts and did not open guest actors.

- Failed WGPU actor retirement retains the exact registration and blocks new work until retry succeeds. Shell uninstall waits for retirement and verifies the Store acknowledgement. Actual loader retry and emitted Chrome worker tests passed.

- Installed browser packages now publish immutable digest-qualified generations. The actual browser materializer preserved the old URL through a same-version update and withdrawal. Native integrated verification, retained-generation reclamation and full Play remain open.

- The WGPU mount now receives Store snapshots and wakes its shell to reconcile the current install roster. Real loopback stream, Chromium Worker, localized label and browser materialization checks passed. Native and browser Wasm compilation remain pending.

- The managed descriptor retry is live in memory admission. A follower is armed for its exact receipt and subsequent Hub checks. Video WASI reported a stale Hub workspace lock, and the managed workspace-only lock reconciliation is queued.

- Cross-process Browser Store publication, actual watcher reconfiguration, browser receipt admission and the React group test passed. WGPU discovery survived an initial transient failure. The ProgramBridge exact-registration predicate passed seven portable cases and still requires compiled execution.

- Store signal failures now preserve the prior roster and cancelled readers leave the publication queue. The Native Store has detached admission and a lock-pinned roster for group publication. Frame-driven native retirement and the shared request-actor custody fix landed. Store-backed plugin group integration remains in progress on native, WGPU browser, and React.

- React and the emitted WGPU worker passed Store-backed group unload and explicit reactivation. Native Store group publication now compares the complete locked roster. The final focused suite passed 40 tests. The browser Store grant through commit is in progress. Native and WASM compilation, the exact descriptor fleet, and complete Play and Hub verification remain open.

- Browser Store now uses a durable roster revision with ordered WGPU admission. Actual Chromium refused a stale or unchecked group and restored an explicitly selected Store plugin. React retains and retries detached request-actor retirement. Native and Browser file custody are separated, and native group lock waits run off the shell turn. The exact descriptor launcher and follower are confirmed live. See [ordered Store and retirement verification](ordered-store-and-react-retirement.md).

- Native automatic refresh now prepares Store generations off the Shell turn and defers changes affecting protected owners. Browser WGPU uses the worker's exact active Store-owner roster and retries when work settles. Both React and WGPU preserve a completed close across actor-release retry. The emitted worker and the 41-test focused suite passed. See [active-owner verification](store-active-owner-verification.md).

- React automatic source changes now wait behind active requests and document ownership. Single-plugin reload publishes against the exact registry predecessor before cleanup. Chromium exercised individual and grouped changes in one document. The native retry fix handles genuinely new Store notifications. All 13 current stdio descriptor pairs still fail production admission, and managed builds remain live.

- React publication now occurs before detaching the exact admitted document owners. The refusal kept the old document attached in the production retirement proof. Chromium passed after the per-shell selection context migration. The emitted WGPU worker blocked group changes during a real Store-backed opening. See [retirement commit verification](retirement-commit-verification.md).

- React and Browser WGPU refuse fresh work on a displaced handle before disposal. Chromium also exercised React group reload and unload protection during an application opening. Native automatic refresh now partitions protected or invalid branches from verified independent changes. The managed Rust and descriptor runs remain queued.

- React group discovery now follows source announcements and fences selected module URL changes. The Store stream supplies descriptor-verified metadata for unloaded extensions. Browser WGPU now has a mixed replacement and withdrawal transaction, with focused mixed cases and a real removal-only Chromium proof. Native preserves queued invocations across Store changes. See [live discovery and mixed publication](live-discovery-and-mixed-publication.md).

- Browser WGPU prepares Store deltas off the Shell frame and cancels them without affecting a manual reload. React group reload retains failed dependency branches, commits independent updates and keeps predecessor cleanup off the group completion path. Both Chromium fixtures and the 601-module browser projection passed. See [detached refresh and branch isolation](detached-refresh-and-react-branch-isolation.md).

- React group unload completed all three exact registration withdrawals in Chromium while disposal remained held. Browser WGPU manual group staging proceeded in Chromium while a cancelled automatic Store download was held. Native settlement passed portable checks and still needs a compiled run. The managed release and compiled jobs remain queued. See [exact withdrawal and manual priority](react-group-withdrawal-and-priority.md).

- React group unload now revalidates manifest-only tags across in-flight discovery and cancellation after a committed withdrawal. The portable and production-hook cases passed for overlapping listing, source update and Store withdrawal. See [exact withdrawal and manual priority](react-group-withdrawal-and-priority.md).

- React keeps valid branches eligible when other candidates cannot claim required plugins. Single and group reload cancellation release claims before unpublished candidates finish disposal. The emitted WGPU Worker and production Store watch transport delivered a second page's install and converged through a fixture scheduler. Managed Rust compilation and the full release roster remain pending. See [React lifecycle checks](react-group-withdrawal-and-priority.md) and [WGPU watch convergence](wgpu-store-watch-convergence.md).

- React refuses a superseded group before catalogue discovery finishes and checks any newly staged prerequisite before publication. Chromium verified the held-source case. The Browser WGPU Worker releases cancelled manual reservations immediately, and Native production now requires an exact tenure for extension writes. Managed Rust and published roster checks remain pending. See [source announcements and manual cancellation](plugin-source-announcements-and-manual-cancel.md).

- React loads valid branches beside unavailable prerequisites. Native unload protects queued invocations while allowing independent members to retire. Browser WGPU publishes a checked healthy subset with exact Hub grant order and follows it with the matching Store projection. The Chromium Worker and portable graph checks passed. Managed native and Wasm compilation, descriptor publication and full mounted Play and Hub remain pending. See [independent plugin-group branches](plugin-group-branch-isolation.md).

- React keeps independent unloads moving while another operation waits. Both replacement planners retain shared new prerequisites needed by healthy branches. Browser WGPU now exposes receipt-verified group metadata before mounting and fences it at settlement. Chromium, loopback and portable source checks passed. Managed publication and compiled native, Wasm, Hub and Play checks remain pending. See [prerequisite custody and Store discovery](plugin-group-prerequisite-custody.md).

- Browser WGPU rechecks known Store group membership when only bundled plugins were staged. Chromium verified the Store roster race through the emitted Worker and exercised React reloads during independent and selected source withdrawals. Managed native and Wasm compilation, descriptor publication and full mounted Play and Hub checks remain queued. See [group membership during source changes](plugin-group-authority-refresh.md).

- Browser WGPU now advertises bundled group reload on static hosts and preserves configured Store authority across failed initial discovery. Native and browser direct replacement paths check unaffected resident dependencies. The emitted Worker and portable checks passed. Managed compilation and full mounted Play and Hub checks remain queued. See [source authority and resident pins](plugin-source-authority-and-resident-pins.md).

- Browser and native group unload now include known dormant owners, protecting prerequisites of retained residents. The emitted Worker proved suppression, the portable cases passed, and the managed Browser bundle closure remained exact. Published descriptor, compiled native and Wasm, Play and Hub gates remain pending. See [dormant group retirement](plugin-group-dormant-retirement.md).

- Browser Store-backed unload now uses fresh verified membership and a cancellable detached observation. Chromium verified a newly tagged dormant owner in the mixed retirement receipt, and native/browser dependency selection passed the expanded portable cases. See [fresh Store membership before unload](plugin-group-fresh-unload.md).

- React now settles each dormant unload separately. Chromium exercised dormant-only 3D group unload without fetching the CAD descriptor. Twenty planner tests and the portable lifecycle cases passed. Full native, Wasm, Play and Hub verification remains queued. See [React dormant retirement](react-group-dormant-retirement.md).

- Native Store group discovery now isolates individual generation preparation failures while keeping promotion tied to the complete observed roster. Four SQLite oracle cases and the source checks passed. Compiled Stack and Store integration remain pending. See [native Store group integration](native-store-group-integration.md).

- React now accepts the exact descriptor generation confirmed during discovery and preserves newer announcements across stale listings. Chromium verified successful publication and refusal when a selected source or its tag was withdrawn. The managed release and compiled checks remain pending. See [React acquired source confirmation](react-group-acquired-source.md).

- Nine authored stdio tests pass, including the composition output witness and the full catalogue boundary. The absent unused ProgramBridge module declaration was removed and the scoped source check passed. All 13 published descriptor pairs still fail canonical admission, and managed runtime verification remains queued. See [Stdio source gates](stdio-publication-source-gates.md).

- Native Store settlement now checks the full current roster under a publication pin before withdrawing failed dormant metadata. The five portable regression cases passed. The Hub rotation scenario now covers all 13 stdio owners, with 12 portable cases passing. The original registry generator failed during graph planning and the current exact descriptor producer is still waiting for host admission. See [native Store settlement](native-group-failed-roster-audit.md) and [Hub rotation coverage](hub-live-catalog-scenario.md).

- Native group unload uses verified Store metadata without compiling components. Chromium verified the production Store worker admission and ran scoped cancellation and atomic retirement with two fixture-owned handles and the real host grant. Fresh descriptors, compiled Rust and Wasm, and full mounted Play and Hub verification remain open. See [native unload and browser admission](native-unload-and-browser-admission.md).

- Native load and reload now preflight only the selected mount closure after full Store verification. Verified compiler failures retain tags, and a changed resident prerequisite invalidates preflight settlement. Chromium verified same-Worker replacement after stale scope refusal using fixture descriptors and host grant authority. The compiler and published product gates remain queued. See [native selected preflight](native-selected-preflight.md).

- The release follower now runs the mounted React and WGPU checks against its isolated live Hub after both publications settle. Fixture Chromium runs exercised all five groups in each shell. WGPU verifies the issued Hub origin, exact generation and scoped membership before the browser work. The descriptor publisher is still waiting for host capacity. See [mounted Play release gate](mounted-play-release-gate.md).

- The running release follower now requires the complete stdio snapshot invocation and corresponding run receipt. The publisher remains alive before admission. No eligible alternate producer or reclaimable lease was found. See [exact descriptor handoff](descriptor-release-handoff.md).

- WGPU groups now allow manual retry after terminal notices and window local tag rows. Browser scope admission uses the shared tag contract, accepts the full issued response and retains its byte bound. The loopback discovery and real Shard JavaScript actor proofs passed. Managed compilation and descriptor publication remain open. See [Marketplace retry, scope and Shard](marketplace-retry-scope-and-shard.md).

- Browser WGPU now starts its live scope handler while the roster is unavailable and retains the exact configured live Hub origin through a readiness timeout. The reader retries under server custody, and browser boot rejects foreign HTTP pages that carry the scope marker. The real TCP rotation and forwarded origin checks passed. Descriptor publication, compiled components and the mounted release check remain open. See [WGPU live scope recovery](wgpu-live-scope-recovery.md).

- React keeps progress, Cancel, and the terminal result visible through last-member withdrawal. Canonical controls passed in English and German and Chromium exercised withdrawal and cancellation during a real descriptor request with fixture inputs. The mounted React release check now verifies every member named by the trusted Hub index. The earlier exact publisher ended before admission and its ordered replacement is live. Current compiled artifacts, generated publication and mounted integration still await that pipeline. See [group withdrawal controls](react-withdrawn-group-controls.md) and [mounted membership and descriptor recovery](mounted-membership-and-descriptor-recovery.md).

- The canonical runtime catalog is a single versioned projection. The production reader accepted mixed plugin and playground rows before the change. It now reads a whole generation in live, prepared and direct session paths. Concurrent tests passed, including 200 alternating publications and the two-writer staging regression. The following verification records the shared writer custody for the auxiliary build files and receipt. See [atomic runtime catalog](atomic-runtime-catalog.md).

- React now drops prior discovery results and group operation status at source rotation, including when a source object is reused. Two actual hook regressions went red and passed after the source ownership change. The Chromium lifecycle regression passed again. Both real catalog writer entry points now share an exclusive lease through rendering, atomic output replacement and receipt verification. The replacement descriptor publisher and its exact follower were alive before admission in `20261227T152031150Z-50451-hvi6pe`. See [React source rotation](react-group-source-rotation.md) and [atomic runtime catalog](atomic-runtime-catalog.md).

- Native load and reload now keep unrelated healthy roots when a selected source or dependency branch fails admission, while revalidating the final resident graph. Six portable cases passed against SQLite and the production wiring was checked. The descriptor release plan now discovers the full authored dependency closure, including Flow and Sourcing. The Hub rotation gate checks exact expected tag membership and requires an actual retired digest. The real WGPU frame Worker and Shard Chromium fixture verified scope rotation, progress, replacement, retirement and a fresh load. The catalog plans now use one committed generation across source owners, playgrounds and diagnostics. Production pairs and full compiled and mounted verification remain open. See [native admission and release closure](native-group-dependency-admission.md), [Hub rotation gate](hub-live-rotation-gate-audit.md), [WGPU Shard integration](wgpu-shard-group-audit.md) and [catalog selection generation](catalog-selection-generation.md).

- Play boot now re-admits only its required closure. The current catalog probe requested Space and left 76 optional diagnostics alone. React and WGPU Marketplace identity regressions passed. The restored React planner and lockstep fixture passed actual hook and Chromium checks. The Hub gate now preflights and publishes all 26 authored group owners in its third live generation. Managed publication and mounted verification remain open. See [Play boot, Marketplace identity and React group recovery](play-boot-marketplace-and-react-progress.md) and [the full mounted Hub stage](hub-full-mounted-stage.md).

- React rejects stale staged candidates after a selected source withdraws and returns at the same URL or announces a newer mutable build. A fresh request succeeds after the owner returns. The dev provider now supplies the observed build and a fresh cache key. The 42 canonical focus tests and Chromium fixture passed. The Browser WGPU dormant scoped-unload gap and native remote Hub discovery gap are recorded and remain open alongside production publication. See [same-URL plugin withdrawal and rebuild](same-url-plugin-withdrawal-and-rebuild.md).

- Native Store group selection now reads executable bytes only for selected owners and required candidates. The Hub and Directory client have an authenticated roster discovery slice with one shared wire contract. Actual native artifact delivery, compilation and mounted hot-swap remain open. The Hub store two-tab Chromium custody test passed. See [native Store and Hub roster progress](native-store-and-hub-roster-progress.md).

- Native Marketplace Settings now reaches the authenticated Hub roster, renders its tag groups and rejects a prior space or session tenure. Its focused source and SQLite checks passed. Bounded package acquisition and cancellable staging are in place as separate steps. Native group actions and mounted verification remain open. See [native Marketplace discovery](native-marketplace-discovery.md).

- Native WGPU Settings now sends scoped Hub group load, reload and unload to the runtime. The detached closure stage rechecks the roster and publishes resident changes and source-qualified ownership together. The stale-offer and publication order cases passed their SQLite/source checks. Browser WGPU mixed provenance passed on the actual emitted Worker and Shard. Managed Rust and real mounted verification remain open. See [native Hub group lifecycle](native-hub-group-lifecycle.md).

- The native Marketplace progress banner now reports the package, stage and byte progress in both shell languages. The retained native smoke also has a protected-session group driver for load, reload, cancel and unload. Its SQLite contract checks passed. The managed descriptor publisher failed with a sealed host implementation digest mismatch and the workers-off retry is queued. One of thirteen published pairs currently verifies. The native Cargo registry is fully hydrated and compilation is queued for memory. See [native staging progress](native-hub-stage-progress.md) and [native mounted group gate](native-mounted-group-gate.md).

- Native Hub group actions now distinguish full refusal from a partial commit. The SQLite outcome cases passed and the native test consumes the same fixture. Fleet denied its Cargo check because the replica cut was unavailable. The managed local verification remains queued. See [native Hub group outcomes](native-hub-group-outcomes.md).

- The production Hub test now has a protected native mode that holds the verified Space runtime and test executable through the spreadsheet group lifecycle. Its three evidence checks and release selection passed. The replacement managed publisher progressed past the implementation-digest failure into prerequisite planning. See [protected native group process verification](native-mounted-group-protected-run.md).

- Publisher planning reached all owners and exposed missing Forms and Energy playground inputs. Both required sites and local assets are restored. Six focused tests passed, including the independent Ajv checks and native smoke evidence checks. All four declared path kinds resolve across 28 playground owners. [Release prerequisite recovery](release-playground-prerequisite-recovery.md)

- The current exact publisher snapshot `fef703b3dbff` contains both sites. Their regression uses the real static publisher on the framework shell fixture and verifies both language titles and assets. The six focused tests passed with 31 assertions. Fleet submission reached worker selection for the focused check, then its three offered workers declined execution. The managed local publisher and native Rust law are still queued.
- The shared site suite passed Flow, Forms and Energy publication, and the final two focused native evidence files passed four tests with 31 assertions. The exact local publisher and Rust group law were left running in their managed capacity queues. The publisher follower remains responsible for descriptor and catalog parity, the mounted Play checks, and the protected native group run after capacity and publication settle.

- The descriptor publisher advanced from its outer memory queue into managed graph planning while the native Rust law remained alive. The native mounted gate now covers three 3D actors and verifies the unrelated spreadsheet actor stays resident with the same identity through load, reload, cancellation and unload. Four focused evidence tests passed with 39 assertions. The actual mounted gate remains queued downstream. [Native group process verification](native-mounted-group-protected-run.md)
- The managed native gate builds and pins its own test executable through the repo compiler owner. The artifact stays leased through credential delivery and child exit. The published-descriptor verifier at 02:08 UTC accepted the base and declined 12 extension pairs. The exact local publisher is now processing graph slices. The native Rust test is still live, and the final focused custody and evidence run passed six tests with 776 assertions.

- Native group membership now uses one selection rule through detached staging and publication. Eight portable cases cover current and withdrawn residents with an independent SQLite comparison. The authored 3D and video probes also passed. [Resident group membership](native-group-resident-membership.md)
- The standard clean completed and found no eligible output or cache units. The bounded follow-up collector kept the live products image and stopped when its storage admission required quiescence. The exact publisher stayed live and reached stdio preparation with 527 completed owner checks.

- WGPU Installed group unload now remembers the owning Hub for a Hub actor. Chromium verified it with the emitted frame Worker and actual grant bridge on fixture actors. Scoped cancellation, atomic retirement and unrelated authority separation passed. The managed descriptor publisher moved into reading owners across the sealed graph inventory. [WGPU retirement source](wgpu-retirement-source.md)

- The native mounted gate now uses the same retained-source selection as the browser gate and drives all five tags under one Space session. The 26 authored owners and their dependency plan agree with the independent checks. The native membership vectors include a newly authored arbitrary tag. The exact publisher reached 1,506 of 1,596 owner records taken at 02:39 UTC and remained live. [All mounted native groups](native-mounted-all-groups.md)

- The ordered mounted release check now verifies React, browser WGPU and the protected native shell against one full Hub catalog publication. The native Hub must serve the exact generation verified by the browser Hub. The separate browser and native checks remain runnable. Source sequencing, the SQLite closure and the native evidence cases passed. [Shared mounted Hub publication](shared-mounted-hub-publication.md)

- The mounted gate now provisions or verifies full Chromium through the repo before acquiring the retained Hub. Browser setup checks passed, and the managed publication and Rust test remain live. [Mounted Chromium provisioning](mounted-browser-provisioning.md)

- The release follower now waits for publisher success and verifies the final matching receipt. A failed or still-running replacement cannot trigger the mounted checks. The retry cases matched SQLite and the mounted ordering check passed. [Descriptor retry handoff](descriptor-retry-handoff.md)

- The WGPU mounted release driver now observes asynchronous Hub discovery before paging the Marketplace. Chromium reproduced the prior race and passed the delayed discovery, windowed group lifecycle, and terminal failure cases after the fix. [WGPU mounted discovery gate](mounted-wgpu-discovery-gate.md)
