# Release admission routes

No verified complete graph-free Flow release route is currently available. The inferred site target depends on the release browser distribution and passes the declaration to the site publisher. The declared distribution script's `build flow react release` is the leaf bundler, explicitly expecting its browser components, engine packages, fonts and Canvas assets to have been staged by the build tool. It receives the issued Original invocation, checks release intent and checkout, acquires compiler capacity, and opens exact receipt-owned inputs before publishing its output. The site publisher likewise requires the finished build.

`repo run … --exclude-dependencies` is an official graph-free task route only when prerequisites have already been built. A read-only call to the actual distribution input selector, using release and the Flow site's flow/editor engines, found the Flow browser, editor and NodeGraph WASM package, font and Canvas publication roots absent in the current products store (run 20261226T185606081Z-68308-4cde7x). The distribution Vite output was also absent (run 20261226T185527829Z-58579-rc3nb9). Presence alone would not prove receipts current. `repo cargo build` can build WASM packages but does not independently create the full JS/component and asset publication set. Skipping prerequisites, inventing an invocation, or disabling admission would not be a valid release route.

The fleet operation `graph --graph-policy=fresh` can publish and adopt a sealed graph generation by digest, moving graph work to an eligible worker, but it has a declared 6144 MiB budget and no evidence establishes that an already waiting local plan will consume a concurrently adopted generation. The remote task still has its own admission. A `current` graph can be stale and is not evidence that this WIP's release plan is current. No graph or release build was launched.

The host capacity inheritance mechanism lends only a real current ancestor grant; quiet planning, already nested, foreign and lent grants are excluded, and an environment marker cannot confer compiler CPU authority. It offers no documented control to release this running wrapper's own 640 MiB reservation on demand. A read-only capacity sample at 18:59 showed an active graph-plan process with 1380 MiB reserved, 1567 MiB observed and an upgrade waiting toward 2048 MiB; its session identity was not established as the specific Flow run. Both existing sessions were left alive.


## Owner-alone prerequisite investigation

The declared React distribution target lists the session-flow plugin registry, plugin web support, infinite fonts, Canvas runtime assets, Flow browser-package wasm, selected distribution and playground engines, selected plugin components, and shared asset build as prerequisite targets. The relevant inference is in playground-targets/🟨️.mjs, especially the release target at line 349. These entries are a prerequisite set, not a fully ordered standalone execution plan. The selected components are determined through runtime admission, and each requires nativePreparation of its admitted Cargo closure (lines 215–216 and 252–256). Running only the visible component owners with dependency exclusion would skip those derived edges. A complete current closure and topological order therefore require a current authoritative graph; it is not established by the missing output directories alone.

Flow browser wasm is semio-framework-os-flow-browser-package:wasm. Editor wasm is @semio-tech/framework-editor-rs:wasm and NodeGraph wasm is @semio-tech/framework-os-node-graph-rs:wasm. All three route through buildAdmittedWasmWebV1; Flow also bundles its browser module before wasm publication. Inspection did not establish that these individual wasm commands internally resolve the full graph, so no such claim is made. Their visible script bodies do not prove that all transitive generated-source prerequisites have been met. A graph-free owner-alone sequence cannot be certified from the direct target list; in particular, the selected plugin component closure and native generator prerequisites remain unresolved. No build was started in this investigation.


## Live recovery recheck, 19:44 UTC

Read-only fleet status reports seven physically free hosts, but this is not capability or source readiness: the fleet eligibility reader returned “The fleet store could not be read” (exit 2), and the summary timed out its fleet and worker readers. No worker was established as eligible for the Flow release, and free host status alone is not evidence that a worker can execute and hand back this operation. The host has 12.3 GiB free versus the reported 22.8 GiB floor and the summary reports 19 memory waiters.

A fresh check of the exact previously identified release Vite output and eleven selected prerequisite roots under .cache/b/p/m found all still absent (run 20261226T194445483Z-94512-hjpc3i). No compatible ready artifact or new supported staging route was established; no build, graph request, Pages staging, or process mutation was initiated.


## Host capacity diagnosis, 19:57 UTC

Capacity request 884a51ff849e12e1aebd8cbb7fdf3874 was first in the memory queue for 640 MiB. Both the root:dev mcp stdio grant and mcp staging grant have PID 89289 and the same process start time. A separate charges sample charged their respective grant IDs 8,536 MiB and 6,041 MiB: overlapping attribution of one process tree, not two independent processes. The tree is live: cargo PID 63502 contains rustc PID 41667 in running state, compiling semio_os_mcp_plugin_runtime, with roughly 3.0 GiB resident and 7:20 CPU at 2:56 elapsed in the sampled process table. This is not evidence of a terminal or wedged peer build.

The documented safe action is monitor repo capacity status --json --charges and allow the live build to finish; capacity help says grants are reclaimed automatically when their process exits. No documented safe repair of an active grant was found. No peer process was modified.


## Overlapping grant proof trace, 20:03 UTC

The active memory budget in 📏️decision/🎫️queue/🦀️.rs:225–235 sums each grant commitment after observation::credits. Credits combine physical observations only when validated PID/start/boot/scope proofs match. At 19:57, the charges report separately committed the two overlapping grants; their summed values therefore affected the managed budget.

At 20:03, the two live grant .stats files in ~/Library/Caches/semio/host-capacity/grants both contained observedTree proofs with the same PID 89289, start, boot and identical 4f53cda… scope (the empty exclusion list); each meets the current visible GrantStats/ObservedTree shape. Yet repo capacity status --json omitted observedTree and all sidecar statistics from both rows. Producer 🎫️gate/🟦️.ts:737–748,768 writes these proofs; current TS and Rust status readers intend to merge them (🎫️gate/📖️status/🟦️.ts:91–93 and 🦀️.rs:167–175). This establishes a boundary failure between live sidecars and actual status/decision output, but does not distinguish an older installed native reader from validation or another transformation. The current release request disappeared from the capacity queue during this inspection.

Existing 🧪️tests/👁️observed-tree/ TS/Rust fixtures exercise the credit algorithm; add a sidecar-to-native-status-to-charge integration fixture using two same-owner same-scope grants, unequal observation samples, and mismatched or absent proof controls. Fix the active reader/proof plumbing only after identifying its runtime version and rejection point; retain separate reservations and do not infer overlap solely from PID. No live process or production file was modified.


## Replica staged executable check, 20:25 UTC

The staged replica digest fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7 is the SHA-256 of /Users/ueli/Library/Application Support/semio/fleet/entry/native/repo, and adjacent gate.json records a passing check for that same hash. Its repo.digest names source digest e13d499a7060d1da740774c27e1b2a0114eadde899567bc6aecf284eaca4b527. Direct read-only capacity status --json --charges on this executable returned native-unavailable, so it is not established as a usable proof-aware capacity CLI.

The local CLI generation store has two existing repo executables. The currently used d9aaa87b… generation hashes e725982a…; it exhibited the missing-proof behavior above. The other generation 2ad85c22… hashes 4c190518… and the same read-only charges command returned native-unavailable. No existing tested executable was established as a working newer proof-aware reader. No executable, service or installation was changed.


## Disk recovery recheck, 20:29 UTC

A read-only allocated-block traversal of ticket generated output found wYN0N8i-source-blobs 75,218,944 bytes (6,388 files) and site 95,477,760 bytes (55 files). This is insufficient to provide the requested 0.5–1 GiB and the site folder may contain active acceptance artifacts; no eligibility for removal was established. repo cache status records 1,679,003,648 bytes for run-records, but lists owner run-record and a historical recording timestamp; repo cache gc help explicitly says owner-kept areas are reported rather than collected, so that figure does not prove reclaimable bytes. No measured eligible candidate or lease-safe exact-path deletion was established. No files or processes were modified.


## Remote handback recheck, 20:35 UTC

Remote operation worker 👷️worker/🟦️.ts:160–162 returns a published sealed graph head only for the graph-generation adoption policy. Its artifact transfer path at 164–175 uses cargoWasmArtifactsV1 for named Cargo wasm files, not a site tree or publication receipt. The remote sidecar adoptGraphReadV1 reattaches to its own detached graph reader; this does not establish that the already-waiting local release automatically adopts a fleet graph. A read-only g1-m21 readiness request did not return during this inspection. No new complete compatible release handback route was established; no build was started.


## Carried-source fallback, 20:43 UTC

The live schema registers cargo carried with --source, action check/build/test, package selection and one workspace. Sender 📤️send/🟦️.ts:39–51 rejects any non-directory, non-regular file. The actual checkout root contains symlink CLAUDE.md and is therefore ineligible. Exclusions cover .git, .cache, node_modules, target, .DS_Store and the ticket subtree only; they do not exclude .🧬semio/🔗space, Users, .agents, .claude, .codex or root 🗑️generated. A partial eight-second no-content scan found 135,876 included files and 3,172,287,958 logical bytes before completion; it proves neither final total nor that remaining paths are safe. Do not ship the root.

The declared local sent ledger .cache/f/remote-operations/carried was absent; f092 therefore was not established as a renewable carried-source manifest. The installed native repo binary contains neither literal cargo carried nor carriedSource; since routing may load live scripts dynamically, that alone does not establish support or non-support. No upload-free invocation was found that proves the end-to-end CLI/worker capability, and no viable exact command is recommended. No upload or source mutation occurred.


## Selected graph checkpoint and slice grant, 20:50 UTC

For a selected graph, 🕸️graph/📥️load/🟦️.ts:269–275,335–339,385–386 opens the scope-keyed owner checkpoint, attempts recovery per owner half, validates/rebases records, and flushes progress. Retrying the same scope can reuse valid persisted owners; the reported 72 flushed checkpoints do not guarantee all will validate after current edits and are not themselves a sealed graph head. repo run --help documents --snapshot=last or an exact digest only for snapshot-source tasks, refusing when the lane cannot be reused. This failed release’s exact snapshot/lane eligibility was not verified.

The slice pool 👷️slice-pool/🟨️.mjs:141–149,173,180,252–287 automatically requests reservation growth and applies bounded admission and run-alone rules before reporting plan-grant-unfundable. repo run --help has no documented per-slice grant flag. repo capacity run --memory reserves an outer command; no evidence establishes that this changes the inner plan ceiling, so it is not a justified higher-grant route. An eligible larger-memory worker with matching current source and graph-generation adoption remains a supported conceptual route but no eligible worker, exact matching sealed head or handoff to the waiting release was verified. No build was launched.


## Fleet compiler and headroom diagnostic, 20:54 UTC

Fleet workers status reported g1-m18 ready but degraded with frozen Cargo exit 101 reference 8c2e9220; g1-m14 was working in dependencies stage with cache-custody compile failure. Supported fleet mesh log tails did not expose the underlying compiler diagnostics for either failure, so neither shared-source nor machine-local cause is established. The g1-m14 readiness log repeatedly reports that its remote-execution-worker dependencies partition is not attached and it joins without a worker.

Fleet hosts reported g1-m16 registered (5/10) and 7.5–8.2 GiB physical available, but its readiness record separately reports its dependencies image needs 27,890 MiB with only 19,040 MiB available. g1-m21 was registered with 3.6 GiB physical available; that is not 3.3 GiB admissible after host floor and other reservations. No registered worker was proven able to admit the required graph allocation. Telemetry and readiness are separate time-varying reports. No remote build was launched.


## Scratch copy custody recheck, 21:03 UTC

Both /private/tmp/claude-501/flowapp and formsapp have mounted APFS images at .cache/b/{l,o,d,t,p}/m, each backed by its corresponding fixed.dmg as confirmed by hdiutil info. Both node_modules entries are symlinks. As of the sample, both l/fixed.dmg had mtime 20:59:39 UTC, so old top-level timestamps do not prove inactivity. The d backing files each reported approximately 3.34 GB allocated and t each approximately 1.12 GB, but mounted backing and unverified custody preclude a safe direct reap. A nonprivileged global lsof sample found no matching path; it cannot establish that no process or lease holds the images.

repo fleet collect --what=leaked-images --dry-run is the documented inspection route for declared ticket/scratch images; its documented eligibility excludes attached images. It was not invoked here and cannot be claimed to select these mounted images. No deletion, unmount, move or process action was performed.


## Graph service growth and plan, 21:11 UTC

A current capacity snapshot shows graph-service kpVtc09qQJPGVBh_526XCw running with 391 MiB and upgradedAtMs 1798319490327, so the earlier in-place growth is no longer waiting. The subsequent graph-plan request has its own ID 3NlUy7_ZsZCRJJu_o2JQEw, interactive priority and 2,048 MiB minimum / 3,071 MiB preferred; it is waiting for memory and reported 1,837 MiB short. The older cargo growth request has distinct ID H5T8K3MftryWQxtNR22SmQ and 3,358 MiB request. The earlier scheduler priority operation named the service grant, not the later graph-plan waiter. repo scheduler prioritize can target an individual waiting memory request, but priority cannot supply missing memory; no priority change or process action was performed. No implementation defect is established by the current memory refusal.


## Downstream release preflight, 23:12 UTC

The inferred release distribution target declares semio-framework-os-flow-browser-package:wasm and semio-framework-canvas:stage-runtime-assets as dependencies (playground-targets/🟨️.mjs:340–350). The Flow wasm producer explicitly publishes flow_core.js and flow_core_bg.wasm; distribution/🧩️engines/🟦️.ts:21–35 maps the package to the published products location and requests the corresponding artifact, so absence of flow_core.js in source alone is not evidence of a broken import. The Canvas target depends on @semio-tech/assets:build and invokes publishCanvasRuntimeAssetsV1 in its canonical producer. These source declarations do not establish that the real graph executed or those outputs exist.

The Canvas target explicit inputs omit the producer file, but target inference project-assembly/🟨️.mjs:463–464 appends the generic command import closure to cached source targets, and its script statically imports the producer. This intended automatic inclusion makes an unqualified missing-input claim unjustified; no manifest edit was made without an actual expanded-input counterexample.

The component build-site target depends on the distribution build and calls the site publisher; site/📜️script.ts separately registers promote with candidate and pinned receipt SHA-256. These declarations describe distinct stages, not proof that the real bundle was built, accepted or promoted. No concrete additional delivery blocker was proven and no build or production mutation was performed.


## Flow graph scope preflight, 00:34 UTC

The Flow component Cargo.toml points to ✏️s/🧑‍💻dev/🎭️variants/🌊️flow/🧬️schema/🔣️.json. That contribution has Vite config and browser entry but omits browserSessionFactories. The actual Flow Vite config explicitly supplies browserSessionFactories: [], and its browser entry does not add custom factories. The graph engine prerequisite selector (playground-targets/🟨️.mjs:277) and distribution BuildScript (🚚️distribution/📜️script.ts:57) both already normalize a present contribution’s omitted factories to []. The site engines remain flow/surface/editor/graph.

The separate 🎮️playground-targets/🎯️release-source.mjs tests optional length !== 0. Undefined therefore intentionally falls back to orchestrator metadata; explicit [] activates the existing freshness runtimeSourceEntries boundary for Vite config, browser entry and React entry. Sibling 🧪️release-source.json and 🧪️release-source.test.ts verify both branches and use Ajv against project schema. Adding browserSessionFactories: [] to the Flow contribution matches its authored Vite behavior and is the smallest metadata change to select this existing boundary. A real-Flow fixture should also compare its config declaration and verify engine-owner and distribution-artifact input parity for omitted versus empty factories. This identifies one scope choice; it does not prove that it caused all 1,035 owner admissions or explain the root repo CLI closure. No live source was edited and no build run.


## Flow owner admission and unrelated plugins, 01:00 UTC

Flow component Cargo metadata declares app s.flow.flow@1/*#editor and guests [note]; Note is therefore an explicit runtime guest, not safely removable as unrelated. Neither the Flow component Cargo.toml, its parent semio-hub-flow manifest, nor the framework umbrella manifest directly names Puzzle or CAD. This does not exclude indirect dependencies. The inferred build-site target is an uncached source task with the site publisher command and a direct task dependency on @semio-tech/framework-os-dev:build-flow-react (playground-targets/🟨️.mjs:83–90). It has no freshness annotation of its own. Admission defaults selected source roles to compile (🚪️admission/🟦️.ts:120–122), while owner discovery adds every selected command’s transitive script-closure file (🔎️owner-discovery/🟨️.mjs:458–465); admission/🟦️.ts:312 maps each such file to its deepest owning project and admits it unless a valid foreign-file seal applies. A heaviest-admitter count measures who first admitted owners, not executed task dependencies. This is a concrete route for the publication owner to fan out, but exact files that first admitted Puzzle and CAD were not captured in the bounded trace.

The Flow Vite config imports the shared specificOsDevBuildInventoryV1, which imports generated complete plugin and playground rosters. Those rosters contain CAD and Puzzle rows, and the Flow browser entry calls composeSpecificOsCatalogV1 without its optional session filter. This establishes broad catalog data in the bundle path but does not by itself prove a graph file edge into their implementation owners or prove their wasm components are needed. The current explicit empty factories metadata narrows the downstream release target’s freshness observations; the independent publisher root remains unannotated. The graph’s existing foreign-file sealing and source freshness/runtimeSourceEntries contracts are possible precision boundaries, but neither proves safe omission without an observed file-to-owner trace and complete publisher read oracle. No edit or build was performed.


## Budget edge diagnostics, 01:11 UTC

The retained .cache/f/runs/20261226T230831239Z-9081-5m0ygz/output.log contains the aggregate 1,658-owner verdict and heaviest admitters but no Puzzle/CAD first-admitting file path. In 🚪️admission/🟦️.ts:248–253 the live origin map stores only {by, kind}; line 312 has the actual file but passes only the destination and file kind to admit. 💰️budget/🟦️.ts:113–114 turns heavy rows into via: [], so the path is discarded before refusal. There is no basis to reconstruct it from that log.

A small future diagnostic extension would carry a bounded deterministic selection of workspace-relative first-admitting file edges through OwnerClosureTraceV1 and verdictFromTraceV1. refuseOverBudgetV1:96–98 already renders nonempty via, and the separate declaration-only judge caps via samples to five. An explicit bounded destination-owner filter or structured edge selection is needed to guarantee a requested Puzzle/CAD edge rather than merely the first few samples. Cover selection/task/file distinction, duplicate-owner first edge, bounded output and refusal rendering with a language-neutral fixture and appropriate independent oracle. No edits to implementation or builds were performed.


## Phased release contingency, 01:14 UTC

The established complete route is repo run semio-hub-flow-component:build-site:release with the authorized scratch destination; the generated target orders @semio-tech/framework-os-dev:build-flow-react:release, and that normalized alias uses the same release distribution command and prerequisites (🎮️playground-targets/🟨️.mjs:83–90,340–357). The publisher consumes that Vite output and later promotion is gated on an accepted pinned receipt. The documented --exclude-dependencies owner-alone option preserves the named task invocation but intentionally does not infer its dependencies. It is equivalent only after all current selected component/native generators, engine wasm packages, session catalog, web support, fonts and staged assets have been produced and validated in declared dependency order. The graph derives parts of that closure from admitted runtime component and Cargo native preparation; no authoritative complete pre-staged closure was found, so no alternate phased command sequence is certified.

At 01:14 a read-only existence check found infinite fonts, Canvas compiler fonts and the editor wasm package directory present, while Flow browser package, NodeGraph wasm package and the exact release Vite output remained absent. These are presence observations, not receipt or freshness verification, and may change under the live release. No build was started.


## Compiler restart-hold source replication, 01:33 UTC

The imported rebirth/restart-holds.ts was absent at 01:31, then appeared with mtime 01:32:26. Its two relative imports resolve and the used lane APIs including laneRestartHeldV1 are exported. The guard signature (imageRoot: string) => void matches the funded-child retirement beforeRetirement callback. It maps the mounted image root through unitCacheRootV1, validates directory and lane metadata shape, and refuses unexpired restart holds. The storage owner invokes this callback under the actual exclusive mounted writer just before retirement (native-build/storage/🌐️platform/🟦️.ts:203–206). This is a read-only source-level compatibility check; tests and all potential lease races were not verified. No production source was changed.


## Scoped live catalog import, 01:46 UTC

The activation runtime imports readCutScopedPluginRosterV1, readScopedPluginRosterV1 and registerScopedPluginRosterV1 from registry/🎮️playground/🧭️session/📇️live-catalog, but that directory is absent and scoped search found no definitions of those symbols. Related session/👓️reading/🟦️.ts exports readPlaygroundSessionV1 and readCutPlaygroundSessionV1 returning verified session/projection data; these are not the missing roster and stream APIs. The reader and importer both have mtime 01:21:25 UTC; the reader’s 📸️cut-check.ts has mtime 01:33:53, a concrete later related change. Thus related WIP is visible but whether a missing module is still in replication cannot be established from timestamps. No edits or builds performed.


## Production route recheck, 02:53 UTC

No verified equivalent graph-free route was found. The old site/README-build.md describes a frozen copy, omits Surface from its Flow engine stages, and explicitly says session/catalog/bundle/native stages were never proven. It cannot establish current production bytes or bilingual acceptance. Generated repo run semio-hub-flow-component:build-site:release remains the proven orchestration declaration; the selected component/native preparation closure, including any Flow/BREP requirements, must be derived and admitted before an owner-only sequence is equivalent.

A read-only products presence sample found all seven Canvas stage trees, infinite fonts and editor wasm directories present, but Flow browser package, NodeGraph wasm and exact release Vite output absent. Presence is not receipt validity or freshness and the running build may change these observations. Browser acceptance and receipt-pinned promotion remain separate required stages after a complete candidate. No build or source mutation occurred.


## Frozen POC candidate inspection, 02:59 UTC

The frozen /private/tmp/claude-501/flowapp has release Flow core JS/wasm, editor and NodeGraph wasm packages, release fonts and a Flow session artifact, plus descriptor-emitter and native-transpile tool directories. It has no exact Flow Vite output, no Flow activation runtime and only shard/vendor in browser/release/modules. Its Flow session plugins JSON lists Flow, BIM, List and Note; the generated session TypeScript names Flow, BIM and List with defaultAppId undefined. These two views have different roles, so the difference alone is not proof of corruption, but they do not prove which materializations a runnable Flow app needs. The artifact marker inspected lists owner and filenames, not a source-cut digest.

The only visible frozen Cargo lane u/l/p5ad3c/t-ce555540/wasm32-wasip2/release contains only locks and examples, no named Flow component wasm. Incremental build directories exist but do not establish matching reusable binaries. The prior README-build recipe declares ten components and itself says key stages were not proven; it cannot certify an internally matched four-component POC or exact shortest owner-alone sequence. A supported live prototype target is repo serve start @semio-tech/framework-os-dev:dev-flow-react-prototype --wait-ready, but it orders session, support, fonts, wasm engines, boot components and activation and may compete with the ongoing release; the serve-only target auto-activates if no receipt exists. No build was started.


## Missing live notice and image census, 03:57 UTC

repo dev playground --help reproduced root 📜️script.ts:135 failing to import remote-cache/🛰️fleet/🚧️refusal/🪞️store-read/📣️notice/🟦️.ts. The caller expects noteSilentStoreV1(workspace, environment, callback); the existing store-read main file exports readStoreFilesV1 and does not implement that notice. The exact notice path was absent in live source, two old scratch copies and four visible sealed Cargo-source generations. No equivalent prior implementation was established.

The other missing image/🔁️detach/🔬️census/🟦️.ts appeared during inspection at 03:56:41 UTC and exports the exact nativeImageSystemCensusV1 and NativeImageFileCensusV1 symbols used by detach. Its undefined-on-unavailable behavior matches the caller fallback contract at source level; tests and compilation were not run. Its arrival is evidence of ongoing replication, so no peer-owned source was changed.


## Packed reader replication, 03:59 UTC

The missing CAS module is 🗄️cas/🗜️packed/🎓️reader/🟦️.ts, a sibling of 🗃️store. It appeared at 03:59:07 during the read-only check and exports casReaderReadsPackedV1 as imported by store and sync. It returns false unless the installed generation declares packed support. Store-read policy 🔣️.json appeared at 03:57:48 (1,500 ms deadline, 60,000 ms closed interval); its 📣️notice/🟦️.ts remained absent. These source facts do not prove a stable complete capture or compilation. No edits.


## Playground preflight missing import, 04:08 UTC

Root 📜️script.ts:147–151 imports 🎛️commands/🛠️dev/🚦️preflight/🚪️gate/🟦️.ts only for dev playground without an existing script invocation. Its expected export is await preflightGateV1(WORKSPACE_ROOT, args), returning undefined to continue or a status passed to process.exit. The gate directory and export were absent in live source and in both old scratch copies; no equivalent definition was found in the dev command owner. The adjacent 03:45 UTC bilingual preflight texts describe catalogue, lock, storage, Cargo source and TypeScript checks, making a fabricated no-op inappropriate. Root script mtime was also 03:45 UTC. No edits or builds performed.


## Attachment pressure diagnostics, 04:58 UTC

repo leases status reported an attachment-blocked waiter buWPPrP6tHR1UjeMQ7YUMQ and several live shared image leases for MCP services. repo leases status --all --json is the documented machine-wide lease diagnostic; its normal status policy ignores and removes dead registry entries, so the report is evidence, not permission to detach an image. repo cache gc --dry-run is documented to avoid live leases and recent units and to reclaim idle image blocks, but does not promise freeing attachment slots or preserving every reusable artifact. The separately running fleet collect cache-images dry run is the relevant collector eligibility check. No independent safe exact-image detach route was established; no process or image was touched.

## Stale attachment release at 05:04 UTC

The managed host intermittently refused command admission at 32 attached disk images. The standard orphan collector dry run found no missing backing files, and the fleet collection dry run timed out without an owner decision. The direct repository image census identified nine attached compiler shard devices with zero mounted volumes. Their backing files were over 57 hours old in the checkout’s old Rust shard directory. All nine had their shard receipt, no matching entry in the machine-wide repo lease census and no open holder of their backing file or device (run `20261227T050403952Z-73325-vhbst3`).

Through the repository’s bounded image port, rechecked each exact shard, age, physical path, same device, empty mount list, lease census and process holders immediately before a polite detach. The first detach reduced the exact attachment census from 32 to 31 (`20261227T050431212Z-74256-ne1flw`); the remaining eight reduced it to 23 (`20261227T050444247Z-74595-7mmmo6`). All nine image files and receipts still existed after detach. No mounted or leased build partition was selected. The host scheduler’s cached sample can lag the direct image table.

The native preview test run `20261226T201414266Z-13116-9wl5xb` was cancelled at its admission wait to give the browser proof priority. Its two test cases did not compile or run and still need native verification.
