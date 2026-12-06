# Retained shared-string cell replacement

The original cell revision includes the referenced shared-string entry. `StoreCellSource` currently rejects that shape before authorizing a coordinate. It must remain closed until the completed, authenticated revision proof is connected to its source identity and paid scratch lifecycle.

The original cell interpreter recognizes a shared-string index as `XlsxCellValue::SharedString`; the numeric replacement layout recognizes the original `t="s"` attribute. The inverse already stages the original XML node, preserving the original index. These changes do not authorize a shared-string selection by themselves.

`audit-xlsx-shared-cell-selection.py` compiles the actual interpreter and layout against an accepted shaped location, including reconstructed and authored paths. `audit-xlsx-shared-cell-replacement-oracle.py` uses XlsxWriter, OpenPyXL, ZIP and XML to validate a numeric edit, restoration of the original cell, and byte-identical shared-string data. `audit-xlsx-shared-original-revision.py` drives the actual replacement revision cursor with the same original node in both positions, including a shaped shared-string suffix, cancellation cuts and source identity checks. All three pass. The latter is not a native Store integration test.

Next the provisional source must project the exact worksheet and cell under the original snapshot, connect `ReplacementCellRevision` and paid `RevisionScratch` buffers before selection acceptance, compare the authenticated token with the original revision, and retire each owner on cancellation. A completed mounted Store undo/redo test remains necessary.

The provisional selector now drives a resident `SharedCellRevisionDrive`, grows its three scratch buffers under the Source issuer, and promotes only after exact paid projections and a matching completed token. On close, scratch and revision retire before the selection source. `audit-xlsx-shared-revision-drive.py` passed interruption cuts and foreign issuer with shaped child cursors; `audit-xlsx-shared-source-promotion.py` passed against the actual source locator and index cursor with a shaped authenticated token, including short-grant and foreign-source denials. These are separate compositional laws; a full native Store shared-string edit and undo/redo remains unverified.

Source admission measured 3,885/4,000 active lines and 254,505/262,144 bytes for retained-inverse, and 250,781/262,144 bytes for retained-store before final root wiring.

The root decision composition now also passes `audit-xlsx-shared-root-composition.py`: the actual selector and scheduler traverse a provisional shared state, promote it, and perform child-first cancellation and closure, with shaped location and native children. The exact source-promotion test includes a changed-token refusal. A mounted fixture can use `build_minimal_xlsx` with a shared-string pool and a `t="s"` cell; no mounted native run has yet confirmed the behavior or the resident Body size. Latest retained-store physical total: 253,517/262,144 bytes.

The mounted editor test `✏️editor/🧪️tests/🔌️mounted-store/shared.rs` now builds a real shared-string workbook, dispatches the registered SetCell action, checks the inverse index and retained node, and checks undo/redo snapshots, Calamine values, ZIP worksheet, and unchanged shared-string part. It is mounted in the existing test module but has not been compiled or run. Factory registration must be checked to determine whether this mounted case exercises the retained preparation rather than another registered path. Provisional projection is paid for both traversal and promotion.

The mounted Store factory currently chooses by mutation alone. Both shared-string-to-number and number-to-number use the same SetCell shape, so the existing route predicate cannot distinguish them. `SharedCellRoute` is now an independently tested, paid, original-source-bound classifier returning provisional Shared or Other and preserving cancellation; the factory does not yet invoke it. A correct factory integration must stage the original snapshot and mutation sources, run that classifier under native Work, hand those exact sources back, and admit the selected publication/replay owner while preserving its early quotes and retirement. The retained-store package is 259,978/262,144 physical bytes; further significant work needs a lower package split.

The classifier's Work quote reserves its own unit and passes `maximum - 1` into the nested locator. Its minimum is four, and nested `NeedWork` includes the extra unit. Stale and unsupported depth are separate outcomes rather than an implicit Other. The focused classifier law covers 3/4/8 Work limits, nested minimum, actual Work cap, both distinct diagnostic outcomes, foreign issuer, short grant, and closure.

`PagedOneItemPreparation` already stages both snapshot and mutation original Sources and lends them at its edit phase; `PagedOneItemEdit` is a possible source-aware dispatch seam for a retained-style edit. However existing cold publication is a distinct `ColdMutationApplyPreparation`, not a `PagedOneItemEdit`; replay uses `ColdReplayEdit` implementing `SemanticEdit`. Choosing a cold owner after classification therefore needs either a generic ownership handback/delegation facility in both publication and replay, or a separately implemented equivalent cold child, with exact paid original source recovery and retirement. The existing factory chooses by immutable mutation before these Sources are available. No unsupported cell route was changed.

The source-aware classifier remains separate from the installed factory route. Its bounded Work and terminal stale/depth distinctions are validated by the compact actual-source `audit-xlsx-shared-cell-route.py`. The `SharedCellRoute` close returns Progress while the original locator is being retired, then Complete only after the outer owner is returned.

A possible internal seam is `PagedOneItemEdit`: the existing PagedOneItem owner lends both exact source refs before semantic advancement. `MutationApplyEdit` starts with Mutable Post except during retained preflight (Original); the cold replay edit requires Mutable. A source-aware child can classify before choosing its delegate and then request the selected Post mode. It must still provide an authenticated original Source turn to `SharedCellRoute`: a generic NativeDecodeControl `with_effect` is not evidence that such a turn was issued. It must hold and recover the real original effect action and propagate all pending receiving and close methods. Cold publication and cold replay currently use different preparation owners, so translating `ColdReplayEdit` into publication is a nontrivial semantic and retirement change, not a proven equivalent.

The existing native retained-owner fixture now has authored and reconstructed shared-string-original replacement cases, an unclaimed inverse retirement case, and an assertion that `RoutedXlsxPreparation<XlsxMutation>` fits the 4096-byte Body ceiling. These are native tests of the real owner, not factory routing; they require a fresh native run.

The concrete source-aware factory prerequisite is return of both staged originals. Existing `factory/owned` native tests already cover mutation `FactoryOwnedSourceAuthority` handback including held projections and exact factory identity. A new snapshot-read staging native test drives denial and reply/recovery of `take_authority_into`, then asserts the exact SnapshotRead lease, pointer, generation and revision authority are returned. This new test is not compiled or run. The two handbacks still need a composite native dispatcher and actual factory delegation.

The snapshot read handback law is now in the dedicated `snapshot-source-handback` integration test, avoiding the pre-existing oversized snapshot-read lib-test host (311,181/262,144 bytes; 37/32 files). It still needs a native run. The existing factory-owned mutation test covers original mutation/retirement-factory handback. No source-aware factory is installed until both owners can be composed and returned under their original native effects.

The snapshot-read staging owner is now parameterized as `OriginalSourceStaging<T,A>`, accepting an already-validated original Source admission. The SnapshotRead specialization retains its existing `begin` validation. The dedicated native integration test also stages and hands back a real `FactoryOwnedSourceAuthority<String>`, checking exact payload and retirement-factory identity and controlled retirement. Native run handle 44466 captured source seal `dba14d50c470` and passed source admission; it is running the target. No factory dispatch has been installed.

Native verification: source seal `dba14d50c470` compiled both cases and passed the factory-authority case; the snapshot case exposed a fixture cleanup assumption after its exact lease/pointer/revision checks had already passed. After correcting that assumption, source seal `8bc0cba26c0a` passed both native handback tests (2/2). The revised package planned 115 source units instead of 405; Cargo compiled 13 units. The live staging implementation, export, test and manifest match the successful seal. Source-aware factory dispatch and a registered retained-route mounted test remain outstanding.

## Native classifier witness

The mounted edit fixture proves workbook and history semantics but can succeed through cold SetCell. Added a separate classifier law to the existing `retained_replacement_native` integration target. It runs the production `SharedCellRoute` through native receiving effects and the existing framework fixture bank. It passes through each classifier's own physical progress and Work receipts and drives owner retirement to completion. The five neutral vectors distinguish a shared cell, a numeric cell, a stale numeric revision, cancellation immediately after admission, and a shared token whose revision remains unverified until promotion.

Rust syntax passed, the fixture path resolves, and the scoped limits check reported zero overages. The installed fast-xml-parser independently confirmed the decoded original cell shape and shared-string indices for all five fixture rows. The filtered integration run pinned seal `d17942c26380`. Its production classifier, native law and neutral fixture match the live tree byte for byte. The classifier law is a separate prerequisite from actual retained factory selection in a mounted editor.

## Dual original source staging

`OriginalSourcePair` stages and hands back authenticated snapshot and mutation authorities, retains the exact invocation during an unfinished handback, and orders cancellation and paid terminal retirement. Its dedicated native integration test exercises both original identities and cancellation cuts. Native seal `d17942c26380` remains queued for host capacity and predates the final pending-invocation guard; a fresh seal is required for that guard and the admission-size measurement. The mounted editor still uses the existing cold route until source-aware factory composition is complete.

## Classifier receipt assertions

The native classifier harness now restricts each physical grant to two items. It compares all reported Work, including pending polls, with both the fixture bank debit and the native control's actual Work. Every construction acknowledgement also has to match the step's reported physical progress and fit the original quote. Fixed receive and close steps check their exact Work charges. This closes the earlier gap where a large successful fixture grant could hide excess or double accounting.

The active classifier run sealed the earlier case assertions. The new receipt assertions have passed Rust syntax parsing and require a subsequent native run.

The paired staging target completed with three passes on seal `d17942c26380`. This includes the original handback laws and the paired stage/handback test on that source. The final pending-callback guards and the admission-size witness were added after the seal, so they still need a native verdict before factory wiring can rely on them.

## Source-aware Store handoff

Publication `ArtifactStoreOneItemPreparationRequest` owns `SnapshotRead<P>`, the original raw mutation and its retirement factory. A resumable preparation can stage those exact owners through `OriginalSourcePair`, classify from both source references, close the classifier, then hand both authorities back and reconstruct the unchanged request for the selected factory. Factory preflight and birth quotes see only the mutation, so a source-aware SetCell route must first admit a bounded wrapper. Replay differs: `ArtifactReplayPreparationRequest` already owns `RetainedOwnedProjection<M>`; it can borrow that original projection and stage its snapshot read without creating a second mutation source. Both paths must reject stale or unsupported-depth outcomes and retain exact callback state across cancellation and recovery.

Native seal `d17942c26380` passed all three staging tests. Final guard and admission-size retry runs under handle 15175 with durable log `🗑️generated/snapshot-source-pair-guard-native.log`.

## Classifier test ownership

The old classifier run admitted 723 compiler units, including UI viewport code. Its integration target belonged to the XLSX mutation package and inherited that package's OS-kernel test feature set. The classifier uses retained-store, the XLSX model and source abstractions, and the framework's native fixture bank.

Moved the five classifier cases and their receipt assertions to the dedicated `shared_cell_route_native` target in retained-store. Only test dependencies and the owning XLSX lockfile entry changed. The mutation package's existing retained replacement tests remain where they were. The new target's syntax and fixture paths passed, and the scoped repository limit check reported zero overages and no lockfile mismatch. The 723-unit invocation was cancelled and the new target was started on a fresh named source lane. Its unit count and native result remain pending.

The unmounted editor `shared-route.rs` composes the actual paid SetCell field projection with the authenticated classifier. `audit-xlsx-shared-route-projection.py` compiles both actual source files against shaped native collaborators and passes grant denial, foreign issuer, and all four outcomes. It does not yet admit or publish an editor preparation; the paired owner and native receipt/handback driver still need integration.

## Retained insertion dependency boundary

The retained insertion package depended on the OS kernel only to name two aliases of `RetainedFieldPreparation`. Both aliases now name the same exported type in its defining framework crate. The retained insertion manifest and its XLSX lockfile entry now point directly at that crate. Rust syntax and the scoped repository limit and lock checks passed.

The [manifest-path audit](audit-xlsx-classifier-dependencies.py) confirmed this removes the direct retained-insertion-to-kernel edge. It also exposed a second path through the XLSX schema model. The relocated classifier still reaches the OS kernel and UI through that model, so the change does not establish a UI-free classifier target. The audit follows local manifest paths across all optional and target declarations and excludes dependencies' dev-dependency tables. It found 571 local packages reachable from retained-store and 576 from the mutation package. These counts are not target-specific compiler-unit totals.

The relocated classifier run is live on seal `8655c8649356`. The classifier test matches live source. The insertion manifest and type imports changed after that seal, so the native target can still verify the classifier while a new build is needed for the dependency-edge change.

Guard retry seal `b7bfa4e56630` stopped before Rust compilation because root Cargo workspace contained the same remote execution sidecar ready member twice (indices 670 and 684; reference `2cef4a24`). It therefore provides no guard or size result.

The root workspace duplication was repaired by removing one identical ready-sidecar member; the full `members` and `exclude` lists now have no duplicates. Fresh native retry uses handle 16584 and durable log `🗑️generated/snapshot-source-pair-guard-retry-native.log`.

## Paired handback retry and workspace validation

The guard retest on `b7bfa4e56630` stopped before compilation because the root Cargo workspace listed the sidecar readiness package twice. The duplicated entry was removed, and an independent manifest read found all workspace members and exclusions unique. The scoped retry pinned `70766d63b2e9` and is still active. The 3/3 result on `d17942c26380` remains the paired staging baseline.

## Classifier workspace retry

The relocated classifier run on seal `8655c8649356` stopped before compiling because it included the duplicate root Cargo workspace member. The live duplicate has been removed. The root manifest independently validated 711 unique members and 256 unique exclusions. Started a clean scoped classifier retry through the same retained-store target. It will cover the exact receipt assertions and the narrowed insertion dependency when its seal is current.

Fresh seal `70766d63b2e9` compiled the final paired reply guard and passed 3/3 native tests. Its measured `OriginalSourcePair<String, SnapshotRead<String>, String, FactoryOwnedSourceAuthority<String>>::receive_demand()` is **16,000 copy bytes**, exceeding the 4,096-byte Body. The current inline pair is therefore not suitable for the production wrapper without bounded resident field construction and paid handback.

A bounded prerequisite now exposes `SnapshotRead::source_admission_birth()`, using the actual 1024-byte-seeded `RetainedCloneSourceAdmissionBirth` with the same original-root validation as the existing admission. A new native test checks 4,096-byte quotes and exact cancellation at cuts 0, 1 and 3. This test remains uncompiled; completing the pair also requires keeping each resulting boxed admission in resident staging and paying its eventual release.

The bounded path now includes boxed admission staging, exact empty-box proof release, and `ResidentOriginalSource`, whose large vacant fields are initialized in 1024-byte native template turns and which keeps the actual published source at its resident address. The consolidated native test adds partial-birth cancellation, live-box release refusal, same-address staged cancellation, and published-source handback with 4,096-byte copy quote assertions. These new paths are parser-checked only and await native compilation. A two-resident coordinating pair and its ordered cancellation remain unfinished.

For the remaining bounded pair, both authority births must finish into independently boxed admissions; each resident must be reserved and vacant-seeded before its pointer is paid into staging. Publication can then borrow both exact sources. Cancellation must unwind any partial birth or vacant seed, close each resident stage, recover any selected pending handback on the same invocation, clear each terminal source header, and transfer/release each original resident box. A direct `OriginalSourcePair::receive` cannot satisfy the Body bound because it copies both inline admissions together. The existing native test asserts every real resident-source quote is within 4096; if the source header itself is larger, it requires another bounded owner split rather than a larger grant.

The consolidated bounded pair run (handle 69899, `🗑️generated/snapshot-source-bounded-pair-native.log`) failed before admission because the required consistent fresh source snapshot could not be captured. It produced no new native verdict. The actual-source classifier bridge is now mounted in base store-preparation with direct retained-inverse/store manifest and XLSX lock edges; the shaped classifier law passes and `repo limits` reports no near or over row for that package. Its factory selector is still unchanged pending the validated resident pair and complete publication wrapper.

## Actual source admission scopes

The classifier retry sealed `a6a050623b01` and completed source admission for 714 Cargo units, including the final `semio-ui-viewport`. This is direct target evidence that relocating the test reduced the earlier selection from 723 units while leaving the UI closure reachable. The inferences package itself imports the OS façade for inference traits, cold diff absorption, and SnapshotRead. Removing those imports alone leaves the independent XLSX model and physical-commit paths to the same façade. The model also mounts concrete SQLite and binary Store ownership, so those need their exact trait owners or a deliberate split.

The bounded-pair retry sealed `e5e9bc0f37ea` after the previous invocation failed to obtain a consistent source capture. It passed source admission and began compiling dependencies. Its original invocation then waited to rebook the 1,536 MB orchestration reservation under active swap pressure. Both native tests remain pending.

A supported fresh retry captured seal `e5e9bc0f37ea` and entered native compilation under handle 96023. The classifier bridge is mounted; all eight consuming lockfiles contain its exact direct dependency edges. After that seal, a Drop invariant was added to the resident-pair binding so an unresolved original reply cannot be abandoned; that guard requires its own later seal.


## Inference dependency ownership

The inference production package now names the defining `semio-os-command` traits `Inference`, `InferenceSpec`, and `InferenceFieldSpec`, `semio-framework-mutation-diff::ColdMutationDiff`, and `semio-framework-value-snapshot-read::SnapshotRead` directly. Kernel remains a dev dependency for the existing law target. All eight consuming lock blocks match the manifest including that dev edge, and every new local manifest path resolves. This preserves the same defining types; native and WASM compilation remains unverified. A requested Cargo metadata check was cancelled while waiting for capacity under swap pressure, before it ran.

The manifest-path classifier audit still reaches `semio-os-kernel` and `semio-ui-viewport` through the XLSX model. It reports 572 reachable local packages for retained-store and 577 for mutations, across all optional and target declarations, not compiler units. This is not a UI-free classifier claim. The model also depends on workbook-physical-commit, whose retained post/candidate preflight explicitly names the kernel.

The model cannot be converted by simply changing one root alias: its diff uses mutation algebra and retained reply/settlement from replication and retained owners; binary and SQLite snapshot implementations use `ArtifactStoreSnapshot`, `ArtifactSqliteSnapshotHost`, codec types and typed settlement through the Store space-history export, plus framework SQLite snapshot and IO schema, OS pack/format, and retained native encode/decode owners. Those concrete implementations must retain the exact trait identity used by the Store. A cohesive extraction requires mapping these owned exports and the separately mounted physical-commit imports, then verifying native and supported WASM builds; no model ownership was changed here.

Seal `e5e9bc0f37ea` passed native source admission and compiled the bounded resident production source; its integration test failed at fixture-only `E0282` because the second admission birth needed explicit `<String, FactoryOwnedSourceAuthority<String>>`. That annotation is now fixed; runtime bounded-pair verdict remains pending. The subsequently added mounted `SharedCellSelection` passes the focused actual-source shaped law for all outcomes, exact issuer, denied recovery, cancellation, short grants, Work cap and dynamic minimum. It is not yet a registered Store route.

The bounded handback attempt on `e5e9bc0f37ea` compiled the production resident and pair code. The fixture failed with Rust E0282 for the generic admission constructor. Its explicit String and FactoryOwnedSourceAuthority type arguments have been added. One fresh warm retry is running under handle 85533. The actual-source shaped selector law passed all four classification outcomes and paid lifecycle controls. Ordinary mounted SetCell still selects cold until the selector is installed in its registered preparation factory.


## Workbook physical commit dependency ownership

The physical-commit package no longer directly depends on the OS kernel. Its only kernel references were the retained `slot`, `conclude`, `settle`, and `retained_routed!` helpers. Kernel re-exports these through framework replication, which in turn re-exports the existing `semio-framework-replication-retained` dependency and its retained-field owner. The package now names that same existing retained dependency directly; no public type identity or native/wasm gating changed. Twelve consuming lockfile blocks match the package manifest and all local manifest paths resolve. The production files contain no remaining kernel reference. Native and WASM compilation remains unverified.

The manifest-path audit still reaches kernel and viewport from physical-commit via `semio-s-artifact-stdio-xml -> semio-os-kernel`, and retained-store via its model. It visits all optional and target declarations and reports 560 local packages from physical-commit and 573 from retained-store, rather than actual compiler units. Removing the direct edge therefore does not establish a UI-free classifier or physical-commit build.


## XML root dependency ownership

`semio-s-artifact-stdio-xml` is a root re-export facade: its three kernel aliases (`dsl`, `protocol`, `store`) had no references in the root or its single mounted SQLite test. The root production kernel dependency and unused aliases were removed. The test directly names the kernel SQLite, Store serialization, and IO types and retains its existing kernel dev dependency with test features. Because Cargo lock entries include dev dependencies, all 70 live consuming XML lock blocks retain the kernel edge unchanged; archived ticket snapshots were excluded. Root/test alias usage and the production/dev manifest split were checked. Compilation on native and WASM remains unverified.

This does not remove kernel from XML production closure: XML inferences, snapshot, schema, mutations, valid schema and both test-named packages are themselves normal dependencies with direct kernel dependencies, as are other paths through plugin and contract. Physical-commit now has an independent shortest manifest path through workbook-selection -> zip-opc -> kernel -> viewport. Manifest reachability follows all optional and target declarations and remains 560 local packages for physical-commit and 573 for retained-store; it is not a compiler-unit measurement. A useful next cut is to analyze an individual XML subpackage and its mounted imports and native snapshot codec type owners; changing the umbrella alone cannot eliminate these other paths.

## Focused physical-commit verification

An independent manifest check confirmed that all local physical-commit dependency paths resolve, its production sources contain no kernel import, and all 12 consuming lockfile blocks match the current package dependency set. The test scripts for workbook root authority and physical commit now compile through the `repo` tool registry. Importing the root-authority fixture into another check no longer runs a second compiler. Both checks are queued explicitly under one 256 MB grant and record to `🗑️generated/xlsx-workbook-commit-defining-crates-native.log`. No new Rust verdict yet.

The warm bounded handback retry captured `f9b9fab9e86d` with the fixture annotation, resident-pair reply guard, and selection owner. Its original invocation waits for capacity. The Office descriptor prerequisite and retained classifier continue on their earlier admitted cuts.

## Publication request custody and mounted refusal

The Store preparation crate now includes the private request custodian as a module. The source-shaped law passed 20 cancellation cuts with the same operation, generation, snapshot lease and root, mutation, and both retirement factories returned. It also checked rejected Work and issuer grants, and completion only after both births or the full handback. The real copy-quote law checks the request capture and reconstruction, admission births, and authority returns against the 4,096-byte Body. That law has yet to execute against the actual native types.

An independent manifest check confirmed all three new direct dependency definitions and an exact dependency match in each of eight consuming lockfiles. The mounted shared-cell test now includes stale-revision refusal and retry, with Calamine and snapshot/history/lease checks. It awaits native execution and does not by itself identify the retained route. The factory still needs to choose its child from the paid classifier result.

## Mounted stale revision witness

The mounted shared-cell test now obtains a valid revision from a real earlier edit of the same cell. It undoes that edit, computes the restored address, and submits the old revision. The test checks refusal, unchanged snapshot and history, unchanged outstanding Store reads, and independent Calamine readback. The identical value then succeeds with the restored revision and is exercised through Undo and Redo. This avoids using a fabricated malformed revision as the stale-source control.

The scoped repository limits check exited 0 with no overages. The nearest Base lib-test bounds were 3,787 of 4,000 active lines, 29 of 32 source files, and 233,321 of 262,144 source bytes. This check is separate from execution of the dedicated mounted Store integration test. The paid resident handoff and request reconstruction changes remain under development, so this fixture does not yet prove retained route selection.

## Resident handoff and fleet claim observation

The publication request custodian now hands each paid boxed admission to its exact resident. It implements cancellation before pair binding, scoped handbacks from a bound pair, and paid resident binding release before request reconstruction. The new tests cover cancellation with one resident, both-resident handback, and wrong-resident refusal. The managed shaped run is waiting for its 256 MB grant. The warm native pair run remains live at the capacity gate. The factory still has to call this lifecycle from a registered SetCell operation.

The running classifier logged that another machine claimed a pack-format unit while the local compile waited. The scheduler parks claims during local admission and rechecks the verified cache when a claim is lost before proceeding. The log therefore establishes a reclaimed claim and another local admission wait. It does not by itself establish that both machines compiled the unit. This is relevant to performance measurements for the current closure.

`PublicationInputCustody` is mounted privately with direct framework job, snapshot-read and factory dependencies and the eight consuming lock blocks. Its source-custody cancellation law passed before resident handoff methods were added. The new handoff/pre-pair cancellation law is queued under a 256 MB managed grant (handle 98084); the full actual-size native assertions and production registration are still pending. The warm bounded-pair native run remains queued as handle 85533 on seal `f9b9fab9e86d`.

The request custodian now hands each exact admission into its resident and supports both paired handback and independent cancellation after one handoff. A new unmounted native handback driver freezes side, resident/pair addresses, Body, demand and Work, then resumes the original native receipt before paid selection release. The combined shaped handoff/driver audit is waiting under the existing 256 MB grant; no new result is claimed. Shared classifier and custody resident-handoff markers were corrected to charge their copy bytes without counting a second owned item over the nested child. Pair reply-scope marker accounting remains under review against the framework contract.
