# Native installed-extension group integration

Plan: trace installed extension descriptor discovery and the native group batch's candidate, retirement, suppression, and publication ownership. Integrate verified store candidates into tag selection without publishing a registry entry during preparation; validate candidate identities and the complete dependency graph before any retirement; retain immutable package bytes and suppress automatic reactivation after a successful explicit group unload; permit only explicit selected members to clear suppression after successful admission. Exercise portable cases and actual lifecycle seams without starting duplicate managed builds. The native extension store file is owned by the coordinator, so changes there require coordination.


## Registry and remaining group wiring

The native extension registry now validates exact replacement and removal predecessors in one mutex transaction, rejecting duplicate or overlapping identities before mutation and retiring replaced entries after releasing the mutex. The focused registry test covers a foreign predecessor, overlapping replacement/removal, failed removal alongside an insertion, and successful combined insertion/removal. Native Store refresh now preserves suppressed records for discovery without automatically activating them. These tests have not run; existing managed builds own the compiler lane.

Full Store-backed group treatment remains unfinished. Native group catalogue preparation and the worker preflight must include verified Store records; retain their exact complete roster through a Store publication lock, include extension predecessors and removals in the same registry transaction, update the Shell extension projection/host during synchronous publication, and only then clear suppression. The brokered catalogue must keep its native generation lease separate from the Store roster. The group recheck must include newly inserted tagged records, not just validate candidates individually.

Resident Store extension group unload now captures the projected exact entry, pins Store custody, and removes all captured registry entries as one compare-and-remove transaction before suppressing and removing shell residents. It clears live extension projections and retires retained-tree hosts while the Store lock remains held; package generations and current pointers remain installed. Explicit group reactivation and discovery remain open. No Rust build or test has been run.


## Detached Store-backed load and reload

The native group catalogue stage now combines the accepted plugin catalogue with independently verified Store generations and rejects colliding identities. Its detached component preflight carries the complete Store roster and projected exact registry predecessors to final publication. The Store lock validates the full roster (including newly inserted and removed records), and the registry commits selected generations and retirements as one predecessor-checked batch before projecting hosts and clearing explicit suppression. Brokered catalogue custody remains separate. Automatic native generation excludes Store identities and rejects namespace collisions. Portable roster fixtures cover changed, inserted, removed, unchanged and empty records.

The full-roster equality check is conservative: an unrelated Store mutation during preflight aborts the group operation. Managed Rust compile/test remains outstanding; an attempted repo-owned rustfmt check waited on machine capacity and was cancelled without running.


## Native mixed-batch audit

The full Store roster is pinned and compared at publication, and registry replacements/removals compare exact predecessor bridge identities in one mutex transaction. Mixed unload/reload preflights the combined graph and retires non-replaced Store registrations before Shell projection. A disabled Store extension pulled in solely as an unselected dependency previously became enabled as a side effect of group publication; native selection now refuses that case before component preflight. Explicitly selected extensions can still be activated. The new language-neutral `🧪️native-store-activation.json` fixture covers disabled prerequisites, explicit selection and unrelated disabled entries. Managed Rust compile/test remains pending; no additional jobs were started.


## Native and Browser filesystem custody

Native Store public operations now interpret both default and explicit roots as a shared logical base and derive the native physical root `🧊️native` beneath it. The native package namespace, current pointers, publication lock, watch marker, receipt paths and advertised component URL stay within that child. Browser retains its base-level `📦️packages` namespace. A native test uses the same custom base and a Browser sentinel pointer, verifies native install/list/uninstall and checks the Browser pointer remains byte-for-byte unchanged. The namespace names are also in a language-neutral JSON fixture. Managed native tests have not run.


## Contended native group publication

Native load/reload preflight now acquires an owned Store publication guard on the detached worker by trying the shared file lock, awaiting a cancellable renderer timer on contention, and preserving the prepared candidates. Store-backed unload enters the same detached operation. The fresh Shell turn checks its selection and roster under that guard and retains it through the registry transaction and synchronous projection. The portable contention fixture and native lock law cover a held writer, acquisition after release, and exclusive writer exclusion until guard drop. Rust compilation and these tests remain pending behind existing managed jobs.

A separate Store-change refresh path remains synchronous: deferred menu reconciliation can call native list and individual admission while holding the Shell checkout. It requires its own detached roster reconciliation rather than merely changing list locking.

Store-change notifications arriving during native group catalogue loading or preflight are now coalesced in PluginState and consumed after the group settles. This avoids entering the separate synchronous refresh while the pending operation needs to paint or receive cancellation. Outside a group operation the refresh still uses its existing synchronous native Store path.


## Detached automatic native Store refresh

Native boot and watch refresh now schedule a detached, cancellable Store reconciliation. The worker snapshots the roster using nonblocking shared-lock attempts, verifies and preflights changed unsuppressed generations, then reacquires the same publication guard and retries on roster changes. The Shell compares the captured projections, residents, suppression, root, and roster before a single registry batch and synchronous projection. Existing session, opening, resident actor, import and dependency owners gate retirements; a lightweight topology fingerprint retries after the gate changes without retaining old runtime handles. A group operation cancels an in-flight automatic refresh and requeues the notification to avoid lock handoff deadlock. A portable JSON owner-gate law was added. Direct user install/file picker remains on its existing path.

No managed Rust compile or test was started in this lane; the existing managed compiler jobs must verify the new code.


## Native automatic refresh retry audit

Confirmed stuck retry: `deferred-menus/🦀️.rs` computes `requested = store_changed | deferred_native_store_refresh`, then suppresses the refresh whenever the protected set and resident fingerprint equal the previous gate. A fresh Store-change notification does not invalidate this gate. If a candidate first fails graph validation because a prerequisite is missing, and a later Store publication supplies that prerequisite while resident/protected state is unchanged, the new event is consumed and the fixed Store roster is never retried. The same issue prevents retry when an invalid changed package is corrected without changing active topology. The safe narrow fix is to let a fresh `store_changed` bypass/clear the prior gate while preserving coalescing for deferred-only retries.

The native retry gate now distinguishes a fresh Store event from a deferred-only retry. A fresh event always starts reconciliation, while a deferred-only retry remains parked until the protection/topology gate changes. A language-neutral four-case retry fixture passed an independent JavaScript parse and decision check; the native Rust test using the same fixture remains pending in the managed compiler lane. Browser’s existing `browser_store_refresh_should_run` already has the correct fresh-event behavior.


## Native resident descriptor retry

The deferred native Store gate previously recorded only resident plugin ID, package ID and component digest. A resident descriptor may change its manifest or dependency version requirements while those three values and the dependency-owner set remain unchanged, leaving a now-admissible Store refresh parked. The gate now snapshots and compares the resident manifest as well, without retaining its runtime handle and without serializing manifests each frame. A portable three-case fixture covers unchanged, manifest-only change and component change; an independent JavaScript check passed. Managed Rust compilation and tests remain pending. A concurrently overwritten Native fresh-event helper was also restored and its existing fixture retained.


## Independent native Store branches

Automatic Store reconciliation now partitions all changed and withdrawn owners using incumbent and candidate dependency edges. It admits independent safe replacements and withdrawals while preserving the original projection and runtime for protected dependency closures. The Store publication guard accepts only a subset of its already prepared owner IDs, checks exact predecessor registrations for that subset, and applies its replacements and removals in the existing single registry transaction while the full Store roster remains pinned. Deferred branches retain the existing protection/topology retry gate.

A three-case neutral fixture covers a protected closure with an independent replacement and withdrawal, candidate/incumbent edge closure, and later owner release; an independent JavaScript implementation of the planner passed all three. A native guard law exercises unknown, duplicate and empty selected subsets. Managed Rust compile and test remain pending. Limitation: the detached worker still prepares and preflights every unsuppressed changed candidate before partitioning, so an invalid unrelated candidate can still fail the complete refresh before a safe subset is selected.


## Independent native candidate failures

Detached native Store refresh now collects per-owner shell-record, package-evidence and compiler-preflight errors, continues preparing other candidates, and marks failed IDs as blocked selections. Partitioning uses incumbent and verified-candidate edges, so a failed predecessor, its changed dependents and changed incumbent prerequisites remain deferred while disconnected verified candidates publish under the full pinned roster. Failed records are excluded from projection without being mistaken for Store removals, and fresh Store notifications trigger a new attempt. The neutral candidate fixture and expanded dependency fixture passed independent JavaScript checks (2 and 5 cases). Rust tests remain pending. A malformed Store roster or owner/pointer receipt still fails the whole scan intentionally, because roster identity and completeness are then unavailable.


## Queued native extension invocation custody

Native Store refresh ran before queued extension invocations in the same deferred Shell turn but did not include their targets in the protection set; it could therefore publish a replacement before the queued request selected its owner. Native automatic refresh now protects queued invocation IDs. Explicit and automatic native group retirement also include these IDs in dependency partitioning and recheck them before commit, allowing unrelated branches to proceed. A three-case neutral fixture covers a queued selected owner, an unrelated owner and an empty queue; an independent JavaScript check passed. Native Rust tests remain pending the existing managed compiler lane.

The deferred-action loop takes queued invocations into a local batch before dispatching actions, so the queue-only check was insufficient for a group action in that same turn. Native now retains the IDs of that draining batch in PluginState until those invocations finish; group partitioning, retirement preflight and automatic refresh include both queued and draining IDs. The neutral fixture now includes this same-turn case; all four cases passed an independent JavaScript check.


## Shell decomposition fixture synchronization

Regenerated the existing component table from the live mounted Shell module tree using the repository-owned Rust tokenizer and module-tree reader. The independently installed tree-sitter Rust grammar agreed with every field, including cfg-gated fields, across all 15 components and the 15-field composer. The fixed uniqueness count is now 325; all 325 fields occur once, and the existing direct `ShellState` field-access law found zero offenders. No assertion was weakened. The two readers and all three fixture checks were executed directly against the same source; the full managed Vitest command was not started because existing build lanes own capacity. Temporary transpiled reader artifacts were removed individually.


## Repository graph live-member witness unblock

`🕸️graph/📥️load/🟦️.ts` imports and consumes `buildGraphWitnessedMembersV1`, but the authoritative workspace module lacked the export. The new function reconciles each path using the existing observed `lstat` capture, returns kept/absent members and the exact missing or retyped observations from the same probe, and yields/checks cancellation between bounded batches. The portable regression covers a present file, an absent member, a directory in place of a file and invalidation when the missing member appears. TypeScript parser diagnostics are empty for both changed files.

The isolated repo-owned Bun runtime check is queued as run `20261227T105157551Z-81825-ap6ea3` (session 89778), waiting for a 1 GiB command admission behind existing jobs; no runtime pass is claimed.

The isolated Bun check never entered execution after 109 seconds of capacity wait (1 GiB required, 29 earlier requests and negative reported spare). Its own queued request was cancelled and its scratch script removed; the regression remains in the source test suite.

The coordinator subsequently ran the exact snapshot/live membership test through repo-owned Bun: 14 cases passed, run `20261227T105527681Z-681-is72ba`. The current production Store stream (at least 12 cases) and emitted WGPU runner independently imported the graph successfully, so the former missing-export blocker is cleared. The portable witness fixture is `🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🫥️snapshot-membership/🪪️witness.json`, exercised by the adjacent `🟦️.ts` test.


## Native and Browser Store call-surface review

Reviewed current Native group publication, selective Store guard, ownership of the detached lock, Browser Store candidate/delta signatures and manifest graph error variants against their defining Rust sources. No additional definite signature or ownership defect was established in this source-only review. Tree-sitter Rust parsed the five inspected Shell/ProgramBridge source files with zero error or missing nodes; this is a syntax check, not a Rust typecheck or runtime test. Managed Rust verification remains outstanding. After the Browser detached-refresh field landed, the Shell decomposition fixture was re-extracted to 326 unique fields; the repo tokenizer and tree-sitter agreed and the composer/direct-access laws passed.


## Native publication outcome custody

A detached native reload previously cleared its progress record and document recovery before the fallible pinned Store/registry commit. A stale roster or foreign predecessor could therefore leave the user with no failed operation and an incorrectly cleared recovery. Conversely, asynchronous settings or contribution errors after a successful synchronous commit prevented the accepted native catalogue from being updated. Publication now distinguishes precommit refusal from postcommit reporting: refusal retains recovery, records failure and restores a previous pending offer; a committed batch clears selected recovery and progress only after synchronous publication, and updates catalogue custody even if subsequent reporting fails. A neutral three-case settlement fixture passed an independent JavaScript check; tree-sitter found no Rust syntax errors. Managed Rust compile/tests remain pending.


## Native registry tenure custody

Native mixed Store batches formerly compared only the `ProgramBridgeEntry` handle. Re-registering the same cloned handle creates a distinct registry tenure and can install a different actor while preserving that handle, so a detached predecessor could otherwise evict the successor. Registry batch comparison now checks an opaque per-registration tenure together with the handle under the same mutex; newly published tenures are returned by that same transaction and retained in Native Shell extension projections. Group and automatic refresh capture those owned witnesses before detached work. Native direct install, toggle and single/group retirement also use the owned witness, so a later retry cannot adopt a foreign same-handle tenure merely by observing it. Batch publication includes enabled state, avoiding a second unchecked registry mutation.

A native regression re-registers the identical bridge entry and verifies stale batch removal, toggle and retirement all fail while the successor remains; the current witness can toggle and then retire. A language-neutral three-case tenure fixture passed an independent JavaScript check. Tree-sitter found no syntax errors in the ten touched Rust source/test files. Managed Rust compile/typecheck and native tests remain pending behind the existing compiler lane.


Known boundary: registry compare/replace and returned tenure are atomic within the registry mutex, but synchronous Shell projection follows after that mutex is released. A foreign same-handle registration in that interval can leave a stale Shell projection; the retained witness makes later Native toggle/retirement fail rather than evict the successor, but the registry and Shell projection are not one cross-thread atomic publication. Also, a same-record direct-load no-op does not currently recheck the tenure, so it can report success for a stale projection without changing the winner. The existing generic public unregister/enable APIs are not the Native Store path; Native Store toggle and retirement use exact-tenure APIs. These limits need a coordinated registry-to-Shell publication design and Rust compilation before claiming stronger custody.


## Native direct-load no-op tenure

A same-record Native `load_extension_record` no longer returns success solely from the Shell projection: it requires the retained bridge handle and registration witness and checks the current registry owner and token together under the registry mutex. A missing, foreign, or same-handle newer tenure is refused without mutating the winner. The existing native registration tenure fixture now includes the no-op outcomes; four cases passed an independent JavaScript check, and tree-sitter parsed the changed source/test files without errors. Rust compile and test remain pending. The separate registry-to-Shell publication gap remains as documented above.


## Native registry-to-Shell publication authority

A general synchronous Shell projection callback under the registry mutex was not used: current projection paths can call `docs.uninstall_plugin` and inference-runner cancellation, and an unconstrained callback can synchronously reenter the non-reentrant registry. Source search across the product, framework modules and extension workspace found the unscoped registration, unregistration and enable functions are used in wasm production and Native unit tests, with no Native production caller. Those four unscoped mutation exports are now wasm-or-unit-test only; Native production registration, toggle and retirement use exact opaque tenure witnesses. The new tenure is created and returned inside the same registry transaction and is not published to a foreign caller before Shell receives it, so an old or absent witness cannot install a post-commit winner in the registry-to-projection gap. This removes the demonstrated production foreign-writer path without holding a registry mutex across Shell callbacks.

A neutral mutation-surface fixture covers the four restricted APIs and Native guarded APIs. An independent tree-sitter source oracle confirmed each function and facade cfg, and found no syntax errors in the changed Rust files. The existing actual Rust same-handle re-registration, stale batch and toggle/retirement laws remain pending managed Rust execution; no duplicate build was started. This finding assumes mutation goes through the checked-in Native production interface; a holder deliberately given the current opaque witness remains authorized to act.


## Native settings unload: queued independent branch

Confirmed from the normal WGPU settings route: `🚶️session/⚙️settings-and-dock-persistence/🦀️.rs:354–358` offers `unloadPluginGroup` whenever the tag has a resident owner, and `🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:275` dispatches that action to the group planner. In `🧩️plugins-chat/🦀️.rs`, `plan_group_unload` protects active sessions, opening work and runtime actors, but omits both `pending_extension_invocations` and `draining_native_extension_invocations`. Its subsequent `preflight_plugin_retirement` does check those IDs and rejects the whole proposed list. With two independent resident tag members A and B and a queued (or same-turn draining) invocation for A, the planner selects both; preflight rejects A and consequently B never unloads. The reload planner already includes these two invocation sources in `reload_blocked_owners`.

Narrow fix: include both Native invocation owner lists in `plan_group_unload`’s protected roots before `plan_plugin_group_retirement`. Keep the existing final preflight so an invocation that arrives during detached admission still refuses stale retirement. A regression should assert that A stays resident, independent B unloads, and an incumbent dependency of A is retained; after the request drains, A becomes eligible on a later explicit unload. No runtime source was edited in this audit.

The Native settings unload planner now includes both queued and same-turn draining invocation owners in the existing retirement planner’s protected roots. Its existing final retirement preflight remains in place for new work arriving during detached admission. Three neutral cases cover queued and draining owners, protected prerequisites, an independent unload, and eligibility after the request drains; an independent JavaScript planner check passed all three, and tree-sitter found no Rust syntax errors. Managed Rust tests remain pending.

### Browser partial group publication review

`plugins-chat/🦀️.rs:854–872` commits prepared entries and replaces `plugins.plugins`, but does not update the corresponding Store `extensions` record, program, or load status. A Store reload can leave the predecessor in the projection, and a reactivation can leave `program` empty. The Store refresh currentness check in `plugins/📨️command-dispatch/🦀️.rs:498` depends on that projection. Publication must update it from the exact committed candidate and record in the same synchronous settlement.

The retirement preflight at group start and after planning includes all selected or staged IDs, including nonresident candidates. An unchanged resident dependency on an absent candidate would be rejected as if the candidate were being retired; reachability depends on whether such a runtime graph is allowed. The planner also validates all installed manifests, so an unrelated unresolved resident edge would block the whole batch; no deployed witness has been established.

### Browser group Store projection repair

`plugins/📨️command-dispatch/🦀️.rs` now validates each selected Store candidate against the fresh roster before commit, rejects duplicate IDs, version mismatch, conflicting resident owners and projection capacity overflow, then applies the validated records and enabled flags synchronously to extension registry, host and projection without altering the resident plugin list. The calling group settlement owns the resident list and must apply this plan immediately after successful commit.

Portable source invariants passed by direct Node REPL; `browser-group-store-projection-proof.ts` records the source oracle and focused model cases. Managed run `20261227T115305641Z-10992-k8zief` waited for a 2 GiB admission and was stopped while waiting; no Rust compile or managed test completed.

### Browser group follow-up review

`frame-worker/🟦️.ts:333` treats only suppression and local/Hub unavailable failures as independently admissible. A Store preparation or identity failure aborts all candidates before the Rust failure partition sees it, even when another branch is independent. A fail-closed classification should admit independent candidate failures while retaining terminal authority and lifecycle failures.

`plugins-chat/🦀️.rs:818–820` validates all candidate manifests, but lines 902–910 preserve disabled Store projections and remove them from the final resident roster. A selected enabled A depending on disabled Store B can therefore validate and publish with B absent from the final roster. Plan against effective enabled state, or explicitly make group Load enable B before validation and publication.

The apparently missing Store roster for scoped grants is not a reachable mixed-source case: `frame-worker/🟦️.ts:250–261` rejects Store IDs under an admission ID and does not source Store candidates in that mode. No Rust build was run.

### Browser partial-admission regression input

`wgpu-browser-partial-admission.cases.json` and `wgpu-browser-partial-admission-oracle.ts` model a failed selected root and healthy selected root sharing a staged-only prerequisite, and a disabled Store prerequisite beside an independent branch. The independent model passed both cases through Node REPL; it does not call Rust. An authoritative planner test must separately supply selected root IDs and staged manifest IDs and assert the shared prerequisite is committed but never reported as a selected root. A failed candidate is absent from `prepared.entries()`, so tests should also exercise any separately available incumbent/metadata edge rather than assume the failed candidate manifest is returned.

### Browser Store group discovery without a resident

`PluginState::plugin_group_metadata` merges the static catalogue, retained in-memory groups and resident manifests; it does not inspect installed Store records. `browser_group_members` consequently cannot discover a fresh, suppressed, or failed-to-mount Store package with no retained metadata. The `extension-store-list` host request fetches a base `?roster=1` response, whose strict Worker and Rust record parsers exclude tags and dependencies. The Store watch computes receipt-verified group metadata from each immutable `packageHash` generation (`installation/🏷️metadata/🟦️.ts`), but `host-io/🟦️.ts:37–49` discards the snapshot payload and signals only a refresh.

A clean separate schema-owned projection can carry `{storeId, revision, groups:[{extensionId, packageHash, tags, dependencies}], failures:[{extensionId, packageHash, error}]}` beside the unchanged base roster. Join on exact Store identity, revision and complete owner/digest set; verify descriptor pair and component receipt for each generation; bound and report invalid evidence per owner rather than reuse stale metadata or retire a live predecessor. Derive and synchronize the projection alongside the roster, maintain a separate current Store group catalogue, and check its owner/digest/metadata again at group settlement against both the fresh roster and prepared manifest. The existing generic extension-snapshot schema does not require the full generation identity.

### Browser Store discovery implementation

Rust now reads `extension-store-groups` with cancellable bounded host I/O, parses the paired base roster and validates one metadata outcome per exact owner and package digest, bounded tags, distinct pinned dependencies and host-first ordering. `PluginState` retains the accepted typed snapshot independently from runtime owners, removes prior retained Store rows on replacement or withdrawal, merges verified current metadata for unmounted packages and overlays resident manifests. Failed observations invalidate prior unmounted metadata; boot and detached Store refresh both synchronize the exact base roster before accepting metadata, including a failed preparation. `BrowserStoreGroups` exposes the base roster and candidate-manifest comparison for the group settlement owner.

The portable generation-binding fixture has four cases and its model and source checks passed via Node REPL. PluginState source and Shell decomposition fixture agree on 44 fields. Neither the Rust compiler nor the browser host producer has been exercised together; managed compilation remains pending.

### Browser group membership during Store revision

`plugins-chat/🦀️.rs:834,876–884` refreshes the Store group catalogue only when the staged admission already contains a Store owner. If a local group operation starts with ordinary A and a new Store B with the same tag is installed while A is staged, the automatic Store refresh was preempted and cached group membership can remain unchanged. Since the staged IDs contain no Store owner, A can commit without seeing B. Refresh and recheck Store tag membership for every unscoped tag-group operation when Store authority is available, even when no initially staged candidate is Store-sourced. Compare the captured exact source generation or recompute selected tag membership under resident precedence. A missing initial snapshot must also be handled explicitly rather than treated as permission to skip comparison.

### Native direct Store replacement bypasses group graph protection

`dispatch-app-switch/🦀️.rs:432–440` invokes `PluginState::load_extension_record` directly after Store installation. `plugins/📨️command-dispatch/🦀️.rs:242–266` then calls native `install_native_extension` and replaces the resident projection; `ProgramBridge/🧰️native-extension-store/🦀️.rs:504–509` verifies the Store generation and exact predecessor registration but does not check the current resident dependency graph or protected owners. For example, resident A pins E at `=1.0.0` and a user directly installs E `2.0.0`: E can be replaced while A remains resident with an unsatisfied exact dependency. Typed tenure protects against a foreign registry winner but does not protect A. The direct replacement should use the existing detached guarded admission and graph/owner checks, retaining the incumbent on refusal. Source audit only; no runtime reproduction or build was run.

### Browser group unload and nonresident suppression

`plan_plugin_group_retirement` (`plugins-chat/🦀️.rs:396–411`) filters selection to residents; the unload path returns before Store refresh preemption when the filtered set is empty (`:665–681`). Worker `retirePluginBatch` refuses absent owners and records suppression only after disposal (`frame-worker/🟦️.ts:145–148,173–181`). Thus an installed, discovered but unmounted Store member is not suppressed by group unload and a later Store event may automatically mount it.

Keep the full exact group selection separate from resident retirement; preempt overlapping Store preparation before no-op exits and partition resident and nonresident members using protected dependency closures. Worker should validate source and current ownership, atomically withdraw eligible resident registrations and suppress eligible absent owners, then dispose detached, reporting protected or failed members without suppressing them. Existing `publishWgpuPluginBatchV1` (`plugin-module-loader/🟦️.ts:28–49`) checks exact predecessors and publishes registration changes in one batch; Worker staged replacement uses that transaction with detached retirement reservations (`frame-worker/🟦️.ts:315–331`). Current unload awaits each owner disposal sequentially instead, so that path does not provide the same immediate publication behavior. Source audit only.

### Native group unload and dormant Store members

`apply_native_plugin_group` (`plugins-chat/🦀️.rs:1203–1217`) sources unload members only from the resident plugin list; if a tag is known only through retained metadata it returns success without setting suppression. Native Store refresh (`plugins/📨️command-dispatch/🦀️.rs:640–649`) skips only suppressed owners, so a discovered dormant Store member remains eligible to mount on the next event.

The unload planner traverses the resident graph and returns only selected IDs present in it (`plugins-chat/🦀️.rs:396–411`). Its retained traversal records an ID only if that ID has its own resident graph entry, so it cannot protect an absent prerequisite merely by including it in the selected set. Normal reachability of a resident with a missing mandatory prerequisite was not established. A safe correction would gather the exact current catalogue and Store roster in the detached group path, partition selected resident and dormant IDs over incumbent and source edges, recheck current ownership and roster, then pass eligible IDs into the existing synchronous suppression publication (`:1612–1617`) while withdrawing registrations only for actual residents. Reject stale in-flight Store refresh by its suppression fingerprint. Source audit only.

### Native group catalogue failure isolation

The new tag unload starts `begin_native_group_catalog`, which calls `prepare_native_extension(...)?` for every Store record before it can select the target group (`plugins-chat/🦀️.rs:1192–1211`). A single independent unreadable or invalid Store package aborts the whole operation, including unloading otherwise healthy resident groups. Automatic native Store refresh already collects per-owner preparation failures and partitions independent branches (`plugins/📨️command-dispatch/🦀️.rs:640–652,696–706`). The group catalogue needs equivalent failure custody; invalid metadata must remain unavailable and must not be interpreted as an empty tag set or silently suppressed. Source review only; no compile or runtime test.

### React dormant group unload comparison

`usePluginLifecycle/🟦️.ts:172–178` gives selected dormant IDs provisional suppression, but `:198–199` does not schedule an idle dormant ID as a step and `:250–261` commits it only when the entire group outcome is complete; any refused or failed independent branch causes `finally` to release it. `group-plan.ts:48–54,67` limits protection and blocked reporting to active IDs, so it does not propagate through a required dormant chain: a protected active A depending on dormant B and C can leave B/C provisionally suppressed and, if another branch completes, permanently suppressed. Carry the protected required closure across the combined source/resident graph and settle independent dormant suppressions by branch.

React Settings does expose dormant-only unload: `ChromePanels/🏪️marketplace-panel/🟦️.tsx:104` disables the action only during progress. Extend its existing `🧪️tests/🟦️.ts:54` control test and the lifecycle/group-plan fixture/proof with dormant-only selection, an independent dormant success beside a refused resident, and a protected A→B→C dormant chain. Source audit only.


### Native group Store failure isolation

Native group catalogue loading now keeps the complete roster separately from successfully prepared candidates and per-owner failures. It obtains the roster with the same cancellable, nonblocking publication-lock loop as Store refresh, preflights each package independently, and blocks failed IDs and dependency-connected selected branches while allowing independent healthy members to proceed. Failed generations do not clear suppression or replace incumbents; stale dormant metadata is removed. Direct admission still requires its exact requested record to be successfully prepared. Publication compares the complete captured record roster, including failed owners, under the held lock before the registry transaction.

Four schema-owned cases passed an independent SQLite graph oracle. Tree-sitter parsed both modified Rust sources and focused source assertions found full-roster custody, exact direct-record selection and the pinned publication path. The Rust test, compiler and an end-to-end corrupt-package execution have not run; no duplicate managed compiler was started.

Isolation begins after the authoritative roster scan. Malformed or duplicate Store pointer/owner metadata prevents constructing that roster, so the existing scanner still fails closed for the whole operation; package receipt, component preparation and component preflight failures are isolated.

### Native per-owner grouping sanity

`store_expected` follows the valid `prepared` list; selection and the pinned publication apply the same order-preserving mounting filter, while the full original record roster is compared independently under the publication lock. No parallel-vector mismatch was found by source inspection. A dormant component that still fails preparation or preflight is also refused by automatic Store refresh; after repair it remains unsuppressed and can mount on a subsequent event because its group membership was not verifiable.

The isolation boundary is narrower than all corrupt Store data: `try_pin_current_native_extensions` calls `scan_native_extension_records` before per-owner prepare, and malformed owner markers, current metadata or generation receipts, and duplicate IDs still reject the complete roster (`native-extension-store/🦀️.rs:68–98,484–500`). No build or runtime test was run.

### Native Store catalogue failure settlement race

`poll_native_group_catalog` (`plugins-chat/🦀️.rs:1258–1281`) removes retained group metadata for a failed dormant Store candidate before the later exact Store roster pin (`:1435–1440`). If the Store writer replaces or repairs E after the detached task captured its old record, the stale failed result can erase newer retained metadata, even when later publication refuses the changed roster or the group returns before entering publication. Move metadata withdrawal under the same exact current-roster custody, or compare the current owner record and its retained generation before mutating; a stale failure must not withdraw a newer winner. Source evidence only; no runtime reproduction or build.

### Native group catalogue progress gap

`begin_native_group_catalog` (`plugins-chat/🦀️.rs:1206–1247`) performs sequential preflight for each Store record but starts `ShellPluginInstallPhase::Resolving` with no progress and does not publish per-record completion. `poll_native_group_catalog:1253–1255` returns false until the entire detached task resolves. The cancellation token is passed to preflight and the turn is detached, but intermediate success/failure counts are not visible. The later native admission task already demonstrates an atomic completed/observed counter and host wake per candidate; use an operation-scoped counterpart for catalogue stage, publishing the total once the roster is captured and incrementing for each settled record. The existing `native-group-catalog-proof.ts` checks detachment, cancellation and ownership but does not check intermediate progress or stale-operation isolation. Direct source assertions passed; no runtime/build was run.

### Browser WGPU scoped unload remains blocking

The new detached Store-observation retirement path applies only when Hub admission is absent (`plugins-chat/🦀️.rs:657–665`). A Hub-scoped group unload still awaits `retire_js_plugin_group` inside `apply_browser_plugin_group` (:779–781). The Worker scoped branch (`frame-worker/🟦️.ts:184–210`) awaits each remote scoped grant and then each owner disposal sequentially, with no group progress callback or caller cancellation path. The current unscoped branch uses synchronous batch publication and detached disposal (:152–182), but the scoped branch does not. Move scoped authorization and retirement through an operation-scoped cancellable mailbox, preserving exact grant and predecessor fences and committed-prefix custody. A mounted test should hold the host grant and delay disposal, then verify visible progress and user cancellation while the Shell can paint. Existing `wgpu-group-unload-proof.ts` is planner/source evidence and does not establish that mounted interaction.
