# TCS7: library typecheck, fourth pass

Measure: raw program of `🗑️generated/tcs7/lib.tsconfig.json` (library + shared-worktree, same program as the checked-in `🔬️typecheck/📊️library/🧭️tsconfig.json`, `bun --smol x tsc -p`, 12 GB heap). Doctor count (`repo doctor --only=typecheck`, cached measure 397 s old, not remeasurable here): 126 (40 product, 86 test), unchanged by me because it only reads the last whole-library run.

| | before | after |
|---|---|---|
| raw tsc | 303 | 129 (133 after the declarations alone, 129 after the product work, other lanes edited meanwhile) |
| doctor | 126 | not remeasured |

No cargo run, no git command, no flight was live. Scratch: `🗑️generated/tcs7/`.

## Done
- 31 missing `.d.mts` (TS7016 x97 gone): emitted from the sources with `tsc --allowJs --declaration` (source JSDoc and emoji docstrings preserved, unicode escapes decoded) for project-nodes (+ farm service, watchdog, owner-pool child/inference), walk-farm, fact-rows, exit-log, read-parent, row-paths, manifest, observation field/verified/timing/directory-stamps, trampoline fallback, stamps conformance, memory sampler, implementation-drift, native-manifests projection, dependency-edges, target-policy, playground-targets, revision, process identity, nx-plugin, test child. By hand: `testing/browser/executables/🟨️.d.cts`. Where tests call with fewer arguments than the source declares, the unused parameter is optional in the declaration (`neverHere`, `refsFailureV1`, `remember`, `derive`, `openDeriverV1`).
- Origin family (test-first, tests green x3: origin 2/0, short-origin 3/0; lane+pool suites 70/0 x3): `Lane.origin` in the lane record, `enterLaneV1(..., origin)` refuses a changed origin, pool plan never reuses a lane of another or unknown origin (`sameFocus`, warm/lru/twin/duplicates/requester), `acquirePooledLaneV1({origin})`, component lane takes `sourceRoot` and derives `componentOriginIdentityV1(sourceRoot).digest`, driver-stages passes `sourceRoot`. `origin.test` now uses `os.tmpdir()` (it assumed a ticket folder that does not exist).
- Capability family (2/0 x3): `nativeLeaseCapabilityResultV1` (exact canonical refusal, status 2, no signal, empty stderr) and `requireNativeLeaseCapabilityV1(directory, control, start?)` (probe with a malformed request, cancellation rethrows the signal reason, refusal `cargo.native-lease-unavailable`); `defaultStart` renamed.
- Cut-retention family (cut-retention 3/0, cut-roots 1/0 x3, supersession 6/0 x3, staleness 6/0 x3): schema `Entry.cut` and policy `gc.staleness.cuts` (retained 4, maximumAgeMilliseconds 48 h, maximumReceiptBytes 64 KiB); `publishUnitV1({cut})` records `cut` with `publishedMs`; judge input `roots` (TS); new `supersession/✂️cut` (`validUnitCutV1`, `retainedUnitCutsV1`: snapshot root, receipt digest and origin, rows file hash, expiry, newest 4 distinct cuts, declared sources proved against the cut files); `retireStaleUnitsV1` roots those entries.
- Others: generator receipt (`generatorSourceFilesV1`, `discovered` from taxonomy `inputDiscovery`; receipt tests 4/0 x3, generated-inputs 2/0 x3); sealed recovery (`workspaceSources` passed to capture, `pinRoot` for the candidate door and launch; typechecks, not run); replica `ConsolidationFaultV1` and `ModuleHoldV1` constructors without parameter properties.

## Not done / remaining (129)
- Playground (about 45): missing plugin product (`withHeldRunSourceCutV1`, `withRetainedComponentDemandV1`, `receivedPlaygroundSuccessorV1`, `retainedBrowserSource`, describe emitter/host-guest-contract/model-reading exports, `signedLayoutFixtureChildArgumentsV1`, `matchingCatalogRootIndexesV1`, `playgroundChildEnvironmentV1`, `readPlaygroundChildHelloV1`).
- Replica `🟦️.ts` lines 358/413/501/623 (4 parameter-property constructors, TS1294): file changed 18:01, skipped under the 20 minute rule; plus `deletion-guard` `resolveHeldV1`/`held`, snapshot advance tests (7), custody cut tests (12, destructured callbacks), `load/🟦️.ts:384` half type, owner-recycle `flushOwnerProgressV1`/`ownerVouchFileV1`, cache-gc `runCasCollectionPhasesV1`/`runCacheDedupePhaseV1`, resident pressure `criticalSeconds` fixtures, funding/elastic `imageMaximumBytes`, `deferAutomaticRustRetirementV1`, `repositoryPartitionBaseDirectoryV1`, `fleetInstallAwaitPaceV1`, `judgeWorkerResultV1`, `ordinaryWasmDiscoveryRecordV1`, selector `automaticRustReclaim`, native cleanup command arg.
- Rust twin of `roots` in the staleness judge (`Input.roots`, `rooted`) and its 4 call sites are edited but NOT compiled or run (more than three cargo runs were live); the Rust unit-hashes retire pass does not know cuts yet. The sealed `pinRoot`/`workspaceSources` options and the lease probe against the real launcher (store defaults) are untested beyond tsc and the fixture tests; no new test for the two sealed options.
- Tests using `retention.test` of lane/retention failing "missing ledger" is pre-existing (unrelated).

INSTALL REQUEST (TCS7): 31 new `.d.mts` + `executables/🟨️.d.cts`, unit-cache lane/pool/component/schema/store/supersession(✂️cut), lease, staleness 🟦️.ts + 🦀️.rs (+ tests/retire call sites), driver-stages, sealed launch/promote/promoter, generated-inputs, replica consolidate/module-hold, origin test.

## Round 2 (TCS7)

### Done
- Raw library tsc (`lib.tsconfig.json`, same program as `🔬️typecheck/📊️library/🧭️tsconfig.json`): 303 baseline -> 130 at round 2 start -> **107** now. Doctor figure (126: 40 product, 86 test) is the cached last whole-library run and was not refreshed.
- Item 5 (lane `retention` "missing ledger"): root cause was the test using a non-canonical tmpdir on macOS (`/var` symlink to `/private/var`), so the physical target binding was refused. Fixed with `realpathSync(tmpdir())` in `unproduced` test; unproduced 1/0 x3, retention dir 6/0 x3.
- Item 2 (replica TS1294): `replica/🟦️.ts` was older than 20 min at 18:23; four parameter-property constructors replaced by explicit fields. Replica dir: 22 pass x3, 2 fail x3 (retirement gate schema `#/definitions/RetirementGate` unresolved, and native daemon gate text; not touched by this change, belongs to the retirement lane).
- Item 3 (partial, all run 3x green): `cargoWorkspaceProgressLabelV1` plus six progress operations (control test 1/0 x3); `capturedLoaderTransportHoldsV1` and `maximumLoaderBytes` in the closure policy (loader-bound and entry-schema 5/0 x3); host-platform describe cache (driver-owned, `cache:false`, optional empty outputs; 1/0 x3); pressure test typings (`criticalSeconds`, warn-over cast, `undefined` in sample type); `readCgroupEventsV1` declaration; custody cut test implicit-any callbacks.

### Not done / remaining
- Item 1 (playground, 39 errors): the retained browser model, completion, materializer and source-cut exports do not exist in product code. They exist only as ticket patches and tests under `GET-BIM-PLUGIN-WORKING-END-TO-END` (`browser-retained-*.patch/.test.ts`). It is a separate feature needing its own lane; not started.
- Item 4 (Rust): not compiled. Machine load was ~34 with 4 cargo processes live, over the limit of three. The Rust `Input.roots` change and the unit-hashes `roots: None` call sites are written, uncompiled. The retire pass is not yet cut-aware in Rust.
- Custody cut test file `custody/📸️cut/🧪️tests/🟦️.ts` still fails 2 of 5 tests (callback-before-lease-release assertion, and a module resolution of a path that doubles the workspace root when run from that directory; passes 3 when run from repo root). Typing fixed, behaviour not.
- Closure launch test (`🍞️bun/🚚️launch`): `capturedLoaderTransportHoldsV1` test passes; the first test (digest change message) still fails, pre-existing.
- Remaining raw errors: graph/inference 13, snapshot advance 7 (`witnessed`/`missed`), caching/storage enforcement 7, graph/load 4, module-references 3 (`optional` on the reference type), bootstrap cli 3, others small.

### Doctor caching
`repo doctor --only=typecheck` reads the last whole-library `repo typecheck` result ("measured N s ago"); there is no force flag. Only `repo typecheck` re-measures, and it can take very long.

## Round 3 (TCS7)

Raw library tsc: 107 (round 2 end) -> 37 (tsc6, includes other lanes' concurrent work). Playground left to BRW (11 of the 37).

### Done
- module-references: `optional` flag on `ModuleReferenceV1`, classified from the guarded sites; test compares to the `Map` keys. 14/0 x3.
- snapshot advance: witness scan on the journal path (`witnessed`/`missed` on the advance and on the acquire receipt, schema extended). 52/0 x3.
- graph load: epoch-bound owner vouch file (`ownerVouchFileV1`), `reason` on the vouch counts, `flushOwnerProgressV1` in owner-recycle, stale-report `half` accepts `"commands"` (the `load/🟦️.ts:384` TS2322, file was older than 20 min by then). Owner-vouch/recycle/flush 23/0 x3, stale-report + vouch 13/0 x3 (the `👷️child/📜️script.ts` helper is not a test).
- bootstrap CLI: `automaticRustReclaim` protocol row, `requireRustReclaimDispatchV1`, `automaticRustReclaimSourceCandidateV1` in the snapshot door. 3/0 x3.
- caching storage enforcement: maintenance defer rules, generation-directory consumers (root data, tool resolution, full image), elastic `partitionNeedBytesV1` param type, volume test narrowing. 8/0 x3.
- fleet-fetch: `fleetInstallAwaitPaceV1`, minimum read from the schema policy. 20/0 x3.
- custody cut: 1 of 2 (the tracked preparation callback anchor). 4 pass / 1 fail.
- closure launch digest-change: `capturedLoaderTransportHoldsV1`, spaced loader messages, `maximumLoaderBytes`. 3/0 and 5/0 x3.
- replica: `RetirementGate` schema definition, retirement gate text anchor, Rust gate (`retired: Option<bool>`, `retirement_allows_work`, latch) with the test callers updated.
- graph inference: `ClosureStoreV1` declares `remember/travelled/rememberNeutral/travelledNeutral`, `summary()` on the adopt counters, `retirementIntentOfV1` exported from the failure module (remount-identity test now runs but still fails on its own expectations, see below). `ownerInputsV1` / `sortedGeneratedV1` were added by GRF2 meanwhile.
- reader: `judgeWorkerResultV1` extracted and used by both worker paths. 6/0 x3 (projection dir).
- rustc-gate: `sourceDigest()` exported from `🚀️ensure`.
- replica adopt: removed the spurious fifth argument of `normaliseNamesV1`.
- warn-over test: `as const` on the pressure row.
- Replica daemon `cargo test -p semio-framework-replica-daemon`: 45/0 (`cargo-daemon.txt`).
- Rust staleness `Input.roots`: compiled, 9/0 incl. the shared `cut-roots.json` vector (`cargo-stale.txt`).
- Rust retire pass cut-aware: new `🥀️retire/✂️cut/🦀️.rs` (twin of the TS cut retention: age, root id, receipt size/digest/origin, rows sha256, newest 4, declarations substituted), schema `retire.cuts`, `Options.cut_base`, hash dependency, and a test over the shared `cut-retention.json` vectors. unit-hashes 62/0 (`cargo-unit.txt`). `local()` passes `cut_base: None` (the Rust twin of the volume-aware checkout short base does not exist yet), so it fails closed to the old behavior.

### Verified by
Bun suites run 3x (counts above), `cargo test -p semio-framework-repo-remote-cache-staleness` 9/0, `-p semio-framework-repo-cargo-unit-hashes` 62/0, raw tsc (tsc6 = 37).

### Not done
- Deletion-guard (`resolveHeldV1`, `status.held`, held events): the whole feature is not wired into the replica; 7 tsc errors. Needs its own ticket.
- rustup-query: schema `probeTimeoutMilliseconds`/`readOnly` and Rust `read_only_verification` missing (feature).
- Missing product exports: `lanePoolVerdictV1` (placement), `ordinaryWasmDiscoveryRecordV1`, `runCasCollectionPhasesV1`/`runCacheDedupePhaseV1`, `cleanPlanTicketGeneratedPurge`, sealed promotion export, replay `sourceRoot`, the `steps` test (stale `cargoTestPlanV1` API).
- custody cut "real exclusive lease" (playground-coupled), remount-identity expectations, `installsBinary`, workers row typing, cleanup command 170, command-halves argument typing (GRF2 area), `owner-vouch` fixed but `load` area otherwise owned by GRF2.
- Playground (BRW).

## Round 4 (TCS7)

Flight rule note: I read the FLIGHT 84 start line (18:55) only at about 19:04, after my last cargo run (lanes, finished before) and after these product edits made during the flight, for the coordinator to re-check or revert: cleanup `candidate-discovery/🟦️.ts` (cleanPlanTicketGeneratedPurge), cache-gc `⌨️command/🟦️.ts` (runCasCollectionPhasesV1, runCacheDedupePhaseV1), sealed `📤️promotion/🟦️.ts` (stableLiveFileV1, verified capture, retry round) and `🧪️tests/🗂️store/🟦️.ts`, `📥️caller/📋️contract/🟦️.ts` (sourceRoot?), publication `🟦️.ts`, lanes `🧪️tests/🏊️pool/🦀️.rs`. No product edit and no cargo since. The cargo check on unit-hashes (pid 55160/55212) was not mine (my last cargo ended earlier; both pids are gone).

### Done
- Daemon 45/0 in the Round 3 section.
- Rustup-query: schema `probeTimeoutMilliseconds` and `readOnly`, `read_only_verification` and `probe_timeout` on the probe (tool-report), verify plan refuses a non-read-only Rustup query, `observe` honours the timeout. bun 1/0 x3, tool-report cargo 13/0. repo-cli (verify module) NOT compiled yet.
- lanePoolVerdictV1 plus Rust `room_verdict`/`Verdict`, `Room.waiting`, `poolWaiting` text, waiting acquire loop, `verdict` vectors in room.json, own Python oracle `🚦️verdict/🐍️.py`. bun 2/0 x3, lanes cargo 32/0.
- ordinaryWasmDiscoveryRecordV1: 2/0 x3.
- runCasCollectionPhasesV1 / runCacheDedupePhaseV1: 4/0 x3.
- cleanPlanTicketGeneratedPurge: 21/0 x3.
- Sealed verified capture: stableLiveFileV1, re-read of moved files, no quiet window when verified, retry round on a transient proof failure; verified-capture 5/0 x3, store 24/0 x3 (obsolete "captured again" expectation updated).
- replay `sourceRoot` on `NativeBuildCallerCapabilitiesV1`.

### Decision, remount-identity
The product is wrong, the test is right: `directoryIdentity` keeps the device (`slice(0,3)`), `durableStamp`/`durableDriftV1` do not exist, and the persisted plan schema must be device-free. Fix to apply after landing: identity `slice(1,3)`; `durableStamp` drops the leading device; `durableDriftV1(persisted,live)` same/touched/moved over the device-free form (a persisted stamp with a device is moved); RetirementPlan schema regexes device-free.

### Not done (blocked by the flight, product edits)
- remount-identity fix above; `steps` test rewrite (the framework `🧪️testing/🦀️cargo` module has no `cargoTestPlanV1`/`cargoTestCompilerArgumentsV1`/`cargoTestExecutionArgumentsV1`; they are only imported by that test and by `native-build/📥️inputs/🧪️tests/📥️consumers`); Rust checkout short base twin so `local()` honours cuts; repo-cli compile of the verify change.
- Open and not mine: interleavings corpus (🐍️.py and 🔣️.json being edited by someone), single-flight wait tests (>=300 ms), replay memo tests.
