# Crate Boundary Headroom

Blocker: `repo-mcp:install` refuses a Rust crate whose closure exceeds its source boundary and warns from 90 percent. Latest warnings: `semio-framework-io-base64` 4 of 4 files, `semio-framework-io-sqlite-snapshot` 237691 of 262144 bytes, `semio-framework-job-context-step` 243809 of 262144 bytes.

## Measure

`measure-boundary.ts` and `measure.sh` in this folder call `limitsReadCrateV1` and `limitsMeasureCrateV1` of `🏗️build/🚧️limits/🦀️crates/🟦️.ts` with the kinds `lib,bin,build` (the install flight's numbers match exactly). `KINDS=lib,bin,build,lib-test,test` adds the test closure, `LIST=1` prints the closure files. The limits are per crate in `[package.metadata.semio.rust-source-boundary]`; the policy default is 262144 bytes, 32 files, 4000 active lines.

## io-base64

The limit of 4 files is a hand-set tier in the crate manifest (`maxSourceBytes = 32768`, `maxSourceFiles = 4`), written when the codec was one file. The closure is the lib, `🎮️cursor`, `🎮️encode` and the package mount: 4 files, 27109 bytes. A split into a crate pair would only add a crate boundary for a 27 KB codec, so the tier was moved to the existing 8 files and 65536 bytes tier (11 crates use it). Now 4 of 8 files (50 percent), 27109 of 65536 bytes (41 percent). No code change.

## io-sqlite-snapshot

Cut: `🔁️transfer/🫴️receiving` (physical SQLite page and record receiving frames, 42377 bytes) became the crate `semio-framework-io-sqlite-snapshot-physical` that depends on the snapshot crate. It was the only large part with no inbound use from the rest of the crate: `artifact` and `transfer` call each other, and `artifact::receiving` has about 20 external users, so those stay. The 17 record-format helpers of `transfer` it needs (`Result`, `invalid`, `overflow`, `sum`, `bound`, `ValueRef`, `serial`, `varint`, `value_size`, `read_varint`, `field_length`, `put_u16`, `put_u32`, `u16_at`, `u32_at`, `local_payload`, `PAGE_SIZE`) became `#[doc(hidden)] pub`, like the sibling `artifact::receiving` helpers. No re-exports: the `pub use` lines of `transfer`, of the lib root and of the package root were removed, `semio-os-io` (`🧭️io-mechanism`) and the companion test now name `semio_framework_io_sqlite_snapshot_physical::...`.

Registration: crate folder `🔁️transfer/🫴️receiving/📦️packages/🦀️rust/Cargo.toml` (lib path `../../🦀️.rs`, workspace `🧰️framework`), member of `🧰️framework/Cargo.toml`, entry in `📋️build-owners.json`, path-only entries in `Cargo.lock` and `🧰️framework/Cargo.lock` (package plus the dependent lists of `semio-os-io` and, in the framework lock, `semio-framework-io-sqlite-snapshot-tests`), dependency lines in `semio-os-io` and the companion `Cargo.toml`.

Before 237691 bytes, 14 files (90.7 percent). After 195387 bytes, 13 files (74.5 percent); the new crate has 42377 bytes in 1 file.

## job-context-step

Cut: the plain accounting state of `StepContext` became the crate `semio-framework-job-context-ledger` (`⏱️context/📒️ledger`), below `semio-framework-job-context-step`. Before 243809 of 262144 bytes (93.0 percent), 12 files. After 188440 bytes (71.9 percent), 12 files; the new crate has 63855 bytes (24.4 percent), 4 files. The facade `semio-framework-job-context` has 64049 bytes, 8 files.

Why not `🎟️source` and `🛬️owned`, as the first analysis suggested: `OriginalCallerSourceParent` cannot leave the crate of `StepContext`. The `define_original_job_native_source!` macro of `job-receiving` expands inherent `impl OriginalCallerSourceParent` blocks that read its private fields and name `StepContext` inside dyn-safe traits (`OriginalNativeRetirement::close_on_source(&mut self, cx: &mut StepContext)`) that about ten crates implement. `🛬️owned` is 41 KB of `impl StepContext` methods over the decoder owner. Only state with no inbound need of those can go down.

Design. `StepContext` is now `{ledger: StepLedger<'a>, original_decoder, source_parent, native_weak_parent}` and derefs (`Deref`, `DerefMut`) to `StepLedger`. `StepLedger` (lower crate) holds every other field with public (`#[doc(hidden)]`) fields and all methods that need only that state: fuel, clock stride, deadline, retained grant and posted spend, reserved return progress, work counters, cancellation and payload ledger references, Source turn, return budget loan, the park state, turn floor and reserve, `with_original_effect_at` (generic over `H: DerefMut<Target = StepLedger>` so the callback still receives the `StepContext`), the silent gate diagnostics with `LawHygiene`, `NativeEncoderWork`, `OriginalCallerSource`, `NativeReadinessWitness`, the receiving quota arithmetic (`quota`) and the plain return origin types (`origin`: `OriginalReturnSourceInput`, `OriginalReturnSource`, the budget and credit aliases). Method call sites do not change because of the deref. Everything that touches the decoder owner, the Source parent, the Weak parent, a `*mut StepContext` loan guard or hands `&mut StepContext` to a callback stays in `step`.

Use sites updated directly, no re-exports from `step`: the facade `pub use`s the moved names from the ledger crate and composes `original_return_source` from `ledger::origin` and `step::original_return_source`; `StepContext::silent_gate_text`, `clear_silent_gate`, `silent_gate_detail_text`, `silent_gate_ring`, `note_silent_gate_owners` and `note_silent_gate_unscoped` became `StepLedger::...` (static functions are not reachable through deref; 15 files); `OriginalReturnSourceInput::capture(cx)` became the free function `capture_original_return_source_input(cx)` (it reads the Source parent); the testkit imports the moved paths.

Things the deref changes, for the next person to cut a state out of a context: (1) an inherent method on `StepContext` shadows a trait method, a deref method does not, so the nine names that `JobPayloadStep`, `JobOutcomeContext` and `OriginalFailureContext` also declare (`is_cancelled`, `should_yield`, `retirement_should_yield`, `retained_grant`, `consume_retained`, `consume_fuel`, `operation`, `generation`, `original_retirement_active`) got one-line inherent delegators in `step`, and so did every public `&mut self` ledger method (30 delegators, about 3.4 KB): `cx.charge_work_units(.. cx.fuel_remaining() ..)` borrows `*cx` mutably through `DerefMut` before its arguments run and fails the borrow check (two-phase borrows only apply to a method of the receiver type itself); the workspace check found it in `semio-plugin-interpreter-instance` and `consume_receiving_retained` in `job-testing-caller`; (2) a trait impl that called `StepContext::name(self)` on a moved name now calls the trait method itself and recurses forever (rustc warns `function cannot return without recursing`, the tests hang in a spin); `OriginalFailureContext` now names `StepLedger::name(self)`; (3) struct patterns `let Self{..}=self`, `cx.mut_field` next to `cx.other_field` borrows and raw `(*ptr).field` writes need `self.ledger.field` paths (disjoint fields, no autoref through a raw pointer).

Registration: crate folder `⏱️context/📒️ledger/📦️packages/🦀️rust/Cargo.toml` (lib path `../../🦀️.rs`, workspace `🧰️framework`), member and `[workspace.dependencies]` entry in `🧰️framework/Cargo.toml`, entry in `📋️build-owners.json`, path-only entries in `Cargo.lock` and `🧰️framework/Cargo.lock` (package with its 11 dependencies, plus the dependent lists of `step` and `job-context`), dependency lines in `step` and the facade. The about 170 per-artifact `Cargo.lock` files of the plugin and bridge workspaces that embed `step` still lack the path-only ledger entry (22 were already refreshed by the lock stage); they need the usual lock refresh.

## Verification

Env `RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check`, `timeout -s KILL 2400`, `--offline`.

| Crate | Result |
| --- | --- |
| `io-sqlite-snapshot-physical` | `cargo check --tests` ok, `cargo test` 0 tests (its tests live in the companion) |
| `io-sqlite-snapshot` | `cargo check --tests` ok, `cargo test` 8 passed |
| `io-sqlite-snapshot-tests` (companion) | 60 passed, 4 failed |
| `semio-os-io` (dependent) | `cargo check --tests` ok |

The 4 companion failures are `original_fixed_limit_tests::..._receiving_scope_preserves_nested_and_stage_authority` and three `original_physical_receiving_tests::*`. They fail the same way with `--test-threads=1` (so not allocator interference). One does not touch the moved code (the fixed limit test never names physical or transfer items), and the physical ones fail with `original failure birth must precede the general effect` raised by `🌱️value/🛬️decode/♻️retirement`, a layer this change does not touch. The diff in the module only changes visibility, paths and `use` lines. I could not run a clean baseline in the shared worktree, so treat these four as pre-existing until someone checks them on a tree without this change. Logs: `comp.log` and `comp1.log` in the session scratchpad.

### job-context-step split

Same env, `cargo ... --offline`. Baseline run before the change, then again after.

| Crate | Before | After |
| --- | --- | --- |
| `semio-framework-job-context-ledger` (new) | n/a | `cargo check --tests` ok, 0 tests |
| `semio-framework-job-context-step` | `cargo check` ok, `cargo test` lib test target does not compile: `🛬️owned/🧪️tests` imports `held_scope_headroom`, which `🛬️owned` no longer has | `cargo check` and `cargo check --features testkit` ok, the same single test compile error |
| `semio-framework-job-context` (facade), 14 test targets | 63 passed, 4 failed in 13 targets; failures `an_unadmitted_quote_runs_nothing_and_charges_nothing`, `original_context_charges_child_construction_and_enclosing_semantic_once`, `original_context_retirement_after_cancel_keeps_ledger_deadline_fuel_and_exact_heap`, `law_1::actual_native_receiving_posts_the_same_source_span_once_before_semantic_settlement`; `original-native-progress` does not compile (missing fixture and three methods) | 63 passed, the same 4 failed, `original-native-progress` identical compile errors |
| `semio-framework-job` (`--features testkit`, lib and 22 test targets) | not run before the change; the Dec 14 note `job-construction-deadline-fix-2026-12-14.md` lists the same failures | 74 passed, 5 failed: lib `deadline_interrupted_construction_resumes_the_original_candidate` (the `declined_clock` fix of that note is not in the tree), `original-close-context::effect_close_yields_on_a_narrowed_turn_that_cannot_fit_then_completes_on_a_wider_one`, three `original-fixture-caller` tests; `original-core-budget` and `original-native-progress` do not compile (stale `SILENT_GATE_*` import, missing fixture) |
| whole `🧰️framework` workspace, `cargo check --workspace --keep-going` (libraries only) | not run before the change | 1588 artifacts, no error from this change; 3 crates fail for other reasons (`semio-ui-wgpu-engine-surface`: `publication_ready` missing, `semio-framework-io-control-testing`: `OriginalRetirementFailure::to_value_error` missing, `semio-framework-replication-retained-selection-index`: `RetainedDiagnostic*` constructors missing) |
| other direct dependents (`job-testing-caller`, `job-failure`, `job-receiving`, `job-continuation`, `job-native-turn`, `job-native-encoding`, `job-park`, `job-capture`, replication `retained` and `transition`, store `one-item`) | not run before the change | `cargo check` of every library ok; their test targets fail to compile for reasons outside the moved names (features, fixtures, other APIs) |

Chasing a hang after the first cut found the recursion in `OriginalFailureContext`; no tests hang now.

### Per-artifact lock refresh (Dec 19)

The cargo manager of the repo (`🔌️managers/🦀️cargo/🔣️.json`, operation `lock`) is `cargo update --workspace --manifest-path <manifest>`; `repo dependencies lock` regenerates lock files for package-manager owners only, so for these standalone artifact locks `refresh-split-locks.py` (this folder) applies the same operation with `--offline`, like `wedge/lock-keeper.sh`, with the fixed env (`RUSTC=rustc`, no wrappers, `CARGO_NET_OFFLINE=true`, `CARGO_TARGET_DIR=~/.cache/semio/fleet-opt-check`). `list` prints every tracked `Cargo.lock` that holds `job-context-step`, `io-sqlite-snapshot` or `replica-engine` but lacks the child crate (`job-context-ledger`, `io-sqlite-snapshot-physical`, `replica-engine-*`); `refresh` updates those and `refresh all` also takes locks with a split parent that still fail `cargo metadata --locked --offline`. Each lock is restored when any `source`/`checksum` entry would change; none did.

Result: 152 locks lacked the new path entries (139 ledger plus physical, 13 ledger only; none lacked a replica-engine child), 152 refreshed. 16 more locks of the `🧩️extensions` workspaces (process, cad, playbook, imperative) held a split parent and failed `--locked` for other path-only drift; refreshed too. Afterwards all 185 locks holding a split parent pass `cargo metadata --locked --offline`. `cargo check --locked --offline` of `🪵️wood` passes (7 min cold). Nothing could not be refreshed. No registry or git entry changed in any lock.

## Dec 20 round: value-native-decoding, ui-contract-values, repo-tool-spawn-policy, replica-engine

Blocker: the latest install warned `semio-framework-value-native-decoding` 261474 of 262144 bytes (100 percent), `semio-ui-contract-values` 251294 bytes (96 percent) and 3699 of 4000 lines (92 percent), `semio-framework-repo-tool-spawn-policy` 30 of 32 files (94 percent) and `semio-framework-replica-engine` 237996 bytes (91 percent). None of the four limits is a hand-set override (all are the policy default 262144 bytes, 32 files, 4000 lines), so all three splits below are real crate splits. Measure with `bash measure.sh <Cargo.toml>` (the script takes the manifest path, not the crate name).

| Crate | Before | After |
| --- | --- | --- |
| `semio-framework-value-native-decoding` | 261474 bytes (99.7 percent), 19 files, 1567 lines | 162626 bytes (62.0 percent), 16 files, 1003 lines |
| `semio-ui-contract-values` | 251294 bytes (95.9 percent), 3699 lines (92.5 percent), 21 files | 178960 bytes (68.3 percent), 2775 lines (69.4 percent), 16 files |
| `semio-framework-repo-tool-spawn-policy` | 30 of 32 files, 153652 bytes, 3571 lines (89 percent) | 24 of 32 files, 109777 bytes (41.9 percent), 2625 lines (65.6 percent) |
| `semio-framework-replica-engine` | 238303 bytes (90.9 percent), 11 files, 2960 lines (74 percent) | unchanged, see the last section |

New crates (folder-local `📦️packages/🦀️rust/Cargo.toml`, member of `🧰️framework/Cargo.toml`; the spawn crate also of the root `Cargo.toml` like its parent):

| Crate | Folder | Size |
| --- | --- | --- |
| `semio-framework-value-native-decoding-loan` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan` (lib path `../../../🦀️.rs`, the existing `♻️retirement/🦀️.rs` and `🔒️close`) | 68050 bytes, 2 files, 422 lines |
| `semio-framework-value-native-decoding-continuation` | `…/🛬️decode/🫴️recipient/🔁️continuation` (lib path `../../🦀️.rs`) | 31419 bytes, 1 file, 135 lines |
| `semio-ui-contract-values-compare` | `…/🖱️ui/🧬️contract/🌱️values/⚖️compare` | 16937 bytes, 1 file, 378 lines |
| `semio-ui-contract-values-copy` | `…/🌱️values/📋️copy` | 17057 bytes, 1 file, 366 lines |
| `semio-ui-contract-values-original` | `…/🌱️values/🌱️original` | 37653 bytes, 3 files, 173 lines |
| `semio-framework-repo-tool-spawn-policy-raw` | `…/📚️library/⚖️laws/🚷️raw-process-spawn` | 64908 bytes, 13 files (7 shared spawn-source helper files are counted in both crates), 1509 lines |

`📋️build-owners.json` has entries for the decode and spawn crates (the UI crates have no owner entries, like their parent).

### value-native-decoding

Cut direction: up. `NativeDecodeControl` and `NativeDecodeContinuation` are the state types every other module wraps, so nothing could go below them. What could go above is the code that only uses their public surface: `♻️retirement` (the retirement loan `NativeRetirementDecodeControl`, the sealed cleanup trait `NativeDecodeCloseControl`, the trait `NativeDecodeWithRetirement`) and `🫴️recipient/🔁️continuation` (`NativeRetirementDecodeContinuation`, `NativeDetachedRetirementDecodeContinuation`, `NativeDecodeFrame`, the traits `NativeDecodeContinuationWithRetirement` and `NativeDecodePauseWithRetirement`). A trait of the new crate may be implemented for the foreign type, so the impls moved with their traits. The continuation crate depends on the loan crate (it names `NativeDecodeWithRetirement`), neither is named by the decoding crate.

What stayed in the decoding crate because of the orphan rule: `impl NativePreparedDecodeControl for NativeDecodeControl` (foreign trait of `semio-framework-value-native-decoding-retirement`, foreign type for the new crate) moved to the decoding root, and `♻️retirement/🎟️continuation` (impl of `RetireOwned` for `NativeDecodeContinuation`). The inherent `NativeDecodeControl::close_retirement_recipient` was a byte-identical duplicate of the trait method and was removed (callers import the trait, as before for `with_retirement`).

Visibility, the way the earlier splits did it: `#[doc(hidden)] pub` on the fields `NativeDecodeControl::{construction, source, stage, depth}`, `NativeDecodeContinuation::{receiving, maximum_bytes, stage}`, on `validate_continuation`, `validate_continuation_work`, `continuation`, `with_work_recipient_matching` and on `allocation::Binding`. No re-exports: the 9 moved names disappeared from the decoding crate root and from the facades that re-export it by glob (`native_owned::native_decoding`, the test companion), so every use site names the new crate.

Use sites: a script (`rewrite.py`, scratchpad, not kept) rewrote `use` statements and qualified paths in 181 Rust files in `🧰️framework` and `✏️s` (84 files name `NativeRetirementDecodeControl`, 86 `NativeDecodeWithRetirement`, 25 `NativeDecodeCloseControl`), plus the trait imports that glob imports used to supply (3 test files). A file with a NUL byte hid one use from `rg` (`rg -a` needed). The owning crates got their `Cargo.toml` line: 107 from the file-to-crate closure (`#[path]` mounts followed, from `cargo metadata`), then 6 more from compile errors in four `cargo check --workspace --keep-going` rounds (one round per dependency layer). 125 manifests now name one of the new crates.

Locks: path-only `Cargo.lock` entries in the root and `🧰️framework` locks (`cargo update --workspace --offline`, no registry or git entry changed), then `refresh-split-locks.py` (now with the new parents in `splits`) refreshed 172 per-artifact locks and the second run (UI and spawn parents) 84; every refreshed lock keeps its `source` and `checksum` entries.

### ui-contract-values

Cut direction: up again. Not movable: `🛬️receive` (30 KB, `impl NativeReceive<I> for UiValue` is a foreign trait for the crate's own type once outside) and the arena, list, map, retirement and fixed-collection modules (inherent impls, the core). Movable: modules that define their own traits or types over the public API: `⚖️compare` (`TypedCompare`, `ValueComparison`, the macros `ui_compare_scalar!` and `ui_compare_fields!`), `📋️copy` (the same for `TypedCopy`) and `🌱️original` with `🔀️merge` and `📥️arguments` (`OriginalUiValueConversion`, `OriginalUiArgumentsMerge`, `OriginalUiArguments`). In the macros `$crate::compare_protocol::` became `$crate::`; `copy` explicitly re-exports `PagedListError` and `PagedListAllocationError` because its trait signatures name them (the macro expansions say `$crate::PagedListError`).

`#[doc(hidden)] pub`: `UiList::len`, `UiMap::len`, `UiFixedMap::entries`, `UiFixedBytes::{bytes, len}`, `UiPageSlot::epoch`, `UiCollectionSlot::items`, `UiList::try_clone_in`, `UiMap::try_clone_in`, `UiArena::try_clone_value`; `UiPageSlot` joined the explicit `pub use` list of the root. Use sites: 10 crates of `🖱️ui/🧬️contract` (`⚙️operations`, `🎬️action`, `🖼️presentation`, `🧩️component`, the umbrella and `⚖️compare/📃️document`) and `intent.rs` of the plugin reactor now import `semio_ui_contract_values_{compare,copy,original}`; the umbrella `semio_ui_contract` re-exports the values crate by glob, so it no longer carries the moved names. The companion `semio-ui-contract-values-laws` already fails to compile before and after (`UiArenaOpening::pages` is private in the arena tests), so its `compare` laws could not run.

### repo-tool-spawn-policy

The limit that mattered was the 32 files (30 used) and, once looked at, the lines (3571 of 4000). `🚷️raw-process-spawn` (`🦀️.rs`, `ecma`, `go`, `python`, `rust`, `scan`; 940 lines) is the self-contained raw spawn scanner and allowlist law that the policy crate mounted as `command::raw_law` with `#[path]`; it became the crate `…-raw` and the policy depends on it. Its two JSON documents (22 KB allowlist, 5 KB schema) were `include_str!` from the policy as well, so the raw crate exports them as `SCHEMA` and `AUTHORED`, which also drops two files from the policy closure. The `pub(super)` items of its root became `pub` (the parent module used them). The shared spawn-source helper files (`spawn_text`, `spawn_utf16`, `*_spawn_source`, `registry_glob`) are mounted by both crates, as they always were by two module trees. The crate belongs to the root workspace (its `workspace` key is nine levels up), so the member line is in the root `Cargo.toml` (and in `🧰️framework/Cargo.toml`, like the parent).

### replica-engine

Split afterwards: see `replica-engine-refresh-cut.md` (engine 126922 bytes, 48.4 percent, new crate `semio-framework-replica-engine-refresh`). The analysis below is the state before that cut. Not split at the time. It is not a hand-set limit; the cut that the earlier round used (state types over plain parts) is exhausted: what is left are `impl Replica` blocks of a struct with about 100 fields, all in the crate that defines it (root 109 KB `impl Replica`, `🧾️proof` 35 KB, `🌿️stage` 23 KB, `🛬️follow`, `🩹️rejudge`, `🔭️drift`, …). A name-based call graph of the engine (`callgraph.py` in the scratchpad) finds a cut line that is closed under callers: the steps only reachable from the refresh loop (`publish_pass` 28 KB, `follow_within`, `proof_step`, `explain_difference`, `drift_step`, `rejudge_step`, `reassert_authority`, `absorb_queued_loose`, `compare_step`, `watch_unpublished`, …) add up to about 126 KB (about 53 percent of the closure) and could move to an upper crate as extension traits or free functions. That needs the 5000-line engine test module to move with them (it calls those steps through private fields; a dev-dependency cycle on the engine would link two copies of `Replica`), the daemon call sites to change and about 40 `pub(crate)` fields to widen, on a file that other agents edit continuously. That is a ticket of its own; nothing is changed here. The crate stays at 238303 of 262144 bytes (90.9 percent); the next agent that adds to it needs that cut first.

### Verification

Env `RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check`, `--offline`, `timeout -s KILL 2400`.

| Check | Result |
| --- | --- |
| `semio-framework-value-native-decoding`, `cargo test` | lib 3 passed (before: the lib test target did not compile, `invalid.rs` of the continuation tests lacked the trait import; now fixed in the continuation crate); `native-backing` 5 passed, 2 failed (`refused_construction_post_retains_exact_vector_and_submitted_progress`, `actual_native_backing_births_keep_null_denied_outputs_and_exact_cumulative_allocation`: heap-count assertions (291, 81) against (0, 0), they do not touch the moved modules; before the change the run stopped at the lib compile error, so there is no baseline); `original-work-view` 1 passed |
| `…-loan` | `cargo check --tests` ok, 0 tests (its tests are in the companion) |
| `…-continuation` | `cargo check --tests` ok, 2 passed (`invalid.rs`) |
| `…-handoff` (`NativeDecodeFrame` user) | `terminal_handoff` 0 passed, 3 failed with `native decode continuation has unresolved Work outside its resident receiving frame and Source` (logic of the unchanged `validate_continuation_work`; no baseline) |
| `semio-framework-value-native-decoding-tests` (companion) | does not compile before and after (62 errors: stale trait signatures `close_into`, missing `NativeDecodeWorkIssuer`, duplicate import) |
| `cargo check --workspace --keep-going` of `🧰️framework` (libraries) and `--tests` | no error from this change; remaining errors are the known ones (`semio-framework-io-control-testing` `to_value_error`, `semio-ui-wgpu-engine-surface` `publication_ready`, `semio-framework-replication-retained-selection-index`, stale test targets of `pack`, `mesh`, `layout-run`, …) |
| root `cargo check --workspace --keep-going` | no error |
| `semio-ui-contract-values`, `-compare`, `-copy`, `-original` | `cargo check` ok, 0 tests; `…-laws` fails to compile before and after (`UiArenaOpening::pages` private) |
| `semio-framework-repo-tool-spawn-policy` | `cargo test` 4 passed; `-raw` 0 tests; `semio-framework-repo-cli` (dependent) `cargo check --tests` ok |
| locks | `cargo metadata --locked --offline` ok for the root and `🧰️framework` locks after `cargo update --workspace --offline` |

## Dec 20 round 2: semio-framework-repo-cli

Blocker: `repo run repo-mcp:install` refused with `source.active-lines-exceeded`: Rust crate `semio-framework-repo-cli` had 18694 active source lines before compilation, limit 18500.

### Source of the limit

Not the crate manifest (it has no `rust-source-boundary`) and not the policy default (4000). It is a hand-set per-unit row of the caching policy, `storage.sourceBoundary.unitLimits` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json` (schema `…/⚡️caching/🧬️schema/🔣️.json`, resolved by `effectiveCargoSourceBoundaryV1` in `📥️source/🎟️admission/🟦️.ts`): manifest `…/⌨️cli/📦️packages/🦀️rust/Cargo.toml`, package `semio-framework-repo-cli`, target `semio_framework_repo_cli`, kind `library`: 3145728 bytes, 212 files, `maxActiveLines` 18500 (the `test` kind of the same crate has 20000). That row already is a 4.6 times raise over the default; moving it to the common tier (4000) is impossible for a 18694-line crate and raising it again would only hide the problem, so the crate was split. The row was not touched.

### Measure

`measure-boundary.ts` of this ticket cannot measure this crate: its library closure includes the generated `build-verbs.rs` (`include!(concat!(env!("OUT_DIR"), ...))` in `🧭️repo-cli/🚪️entrypoint`), which the reader refuses without a generator (`process.source.generated-needs-compiler`), and `measure.sh` then silently measures the 291-line `repo` binary. `measure-lib-debug.ts` (new, same folder) reads the closure of one entry with `compilerGenerated` ignored: `bun measure-lib-debug.ts <Cargo.toml> ../../🦀️.rs`, `LIST=1` prints every file. `crate-closure-tree.py` prints the `#[path]`/`mod` tree with subtree line sums, `crate-closure-deps.py` the `crate::` references each mount makes outside itself. The static closure was 16678 lines before and the install said 18694: the 2016 lines difference is the generated verbs source. The static number above ignored `cfg(unix)` code; with the host cfg (`CFG=$(rustc --print cfg | tr '\n' ,)`) the library closure is now 11615 lines in 72 files (63 percent of 18500, 80 percent would be 14800); the earlier 18694 was measured with host cfg by the install, and the same round another hand moved `fresh_direct` and `native_graph_output` into the graph crate and `help` data into a crate, which is part of the difference. `repo-mcp:install` passed the source admission with the new tree (no `source.active-lines-exceeded`).

### Cut

The library of the crate is the verb tree `repo_cli`, which mounts about 30 handler modules from `📚️library/🏗️build/*` with `#[path]`. Everything that depends only on already extracted crates (`version` = `semio-framework-repo-cli-launcher-context`, `session_store` = `semio-framework-agent-sessions`, `owned_child`, `run_record`, `lease_status`, `capacity_observation`, `scheduler`, ...) can go below; what reaches `script_runtime`, `tools`, `help` or `entrypoint` of `repo_cli` cannot (they dispatch to the handlers; `script_runtime` and `tools` call each other). Left in the crate for that reason: `script_runtime` (1726), `tools` (1040), `doctor` (1224, uses `tools::doctor_tools`), `cargo` (2128, uses `tools::try_light_exec`), `units/plan` (1164, uses `tools::prepare_*`), `queries` (1151, uses `script_runtime::run` and `native_graph`), `bench` (uses `queries`), `help`, `run-and-projection`, `entrypoint`. The three that the working tree already prepares as crates by another hand (`land-stage-command`, `land-status-command`, `rust-change-command`, in the manifest but not yet switched) were left alone.

Three pure argument helpers of `entrypoint` that handlers need (`legacy_cache_lease_v1`, `command_words` with `port_prefix_option`, `native_build_operation_index`) moved to the launcher-context crate next to `build_operation_index`; `entrypoint`, `repo_cli`, the bin entrypoint and the moved handlers name `version::...` directly (the old `entrypoint::` items are gone). `script_runtime::observe_cancellation` is a re-export of `version::observe_cancellation`, the moved handlers call the latter.

| Crate (`semio-framework-repo-cli-…`) | Folder (under `🧰️framework/🛍️products/🦑️repo/🔨️modules`) | Lines |
| --- | --- | --- |
| `tool-declarations` | `📚️library/⚖️laws/🧰️direct-tool-declarations` | 1131, 5 files |
| `build-request` | `📚️library/🏗️build/⌨️command/🛂️admission` | 973, 4 files |
| `serve-command` | `📚️library/🏗️build/🛰️serve/⌨️command` | 858, 4 files |
| `fleet-command` | `📚️library/🏗️build/🚢️fleet-status/⌨️command` | 507, 2 files |
| `resident-client` | `📚️library/🏗️build/🏡️resident/🚪️client` | 395, 4 files |
| `session-command` | `⌨️cli/🧭️repo-cli/🪪️session` | 303, 1 file |
| `mesh-ensure` | `🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure` | 268, 2 files (mounts the shared `atomic-write` file like `twin-projection` does) |
| `test-rust-command` | `📚️library/🏗️build/🦀️test-rust/⌨️command` | 237 |
| `leases-command` | `📚️library/🏗️build/🔒️leases/⌨️command` | 171 |
| `cache-status-command` | `📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command` | 130 |
| `graph-reset` | `📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command` | 111 |

Each crate is `📦️packages/🦀️rust/Cargo.toml` next to its root `🦀️.rs` (lib path `../../🦀️.rs`, so every `#[path]`, `include_str!` and test mount keeps its relative path), `workspace` key the root workspace like `repo-cli`, member of the root and the `🧰️framework` `Cargo.toml`, entry in `📋️build-owners.json`, dependency line in repo-cli. `split-repo-cli-crate.py` of this folder does all of that from the dependency keys of the repo-cli manifest (re-basing the paths). No re-exports: the `mod`/`#[path]` lines left `repo_cli`, the use sites name the crates (`build_request` is a `use semio_framework_repo_cli_build_request as build_request;` alias in the four sibling handlers that call it, `script_runtime`, `tools::exec`, `repo_cli` root and `native_graph` name the crate path, the bin entrypoint calls `semio_framework_repo_cli_{serve_command,fleet_command,mesh_ensure}`, `doctor::probes::replica` takes `semio_framework_repo_fleet_status_readers` directly). `pub(super)` items at the crate root became `pub`; `pub(crate)` items used from `repo_cli` too. The generated dispatch table (`build-verbs.rs`, `native_handlers`) names every handler as `super::<module>::<fn>` of `repo_cli`, so the eight handler crates (`cache_status`, `fleet`, `graph_reset`, `leases`, `resident`, `serve_status`, `session`, `test_rust`) are bound by private `use <crate> as <module>;` lines in `repo_cli` (same pattern as `scheduler`, `claim`, `typecheck`; not `pub`, not re-exports). `repo_cli::green_contract_observation` was missing for the bin entrypoint of another hand; its `pub use` alias was added.

Moved as found, not as a behaviour change: the serve command was mid-edit by another hand and did not compile (`root` borrowed from a closure parameter, `Phase` without `Debug` for its tests); `paired_root(..).map(Path::to_path_buf)`, `machine_state::path(&root, ..)` and `derive(Debug)` fixed it. The capacity decision crate had `cancelled()` left over in `🤲️lend/🦀️.rs` after the `EvaluationContext` refactor of another hand; `(context.cancelled)()` completes it.

Locks: `cargo update --workspace --offline` path-only for the root `Cargo.lock` (no registry or git entry changed, 11 packages added). The `🧰️framework` workspace cannot be locked through `--manifest-path 🧰️framework/Cargo.toml`: every repo crate (repo-cli, limits-command, ...) states the root workspace but is also listed as a member there, so cargo says `member of the wrong workspace` for the whole group at HEAD already, and `🧰️framework/Cargo.lock` holds no repo crate (the new crates follow the same pattern). `refresh-split-locks.py list` (now with the repo-cli children) finds no per-artifact `Cargo.lock` that holds `semio-framework-repo-cli`.

### Verification and install (Dec 20)

`cargo check --lib --tests --bins` of repo-cli ok. `cargo test` (env as above, `-j3`; with default jobs cargo was killed by SIGTERM during the repo-cli test build, memory pressure): lib 191 passed 2 ignored, `installed-startup-observations` 1, `raw-verb-help` 6, `test-file-verdict` 1, bins 0; no failure. No baseline could be taken first (the tree did not compile before: `capacity-decision`, `capacity-run-admission`, `script-runtime` mounts were in mid-edit by other hands). New crates `cargo test`: build-request 52 passed, resident-client 5, session-command 1, cache-status-command 1, serve-command 20 passed and 1 failed (`private_root_creation_and_retirement_preserve_unverified_generations`, `WouldBlock` on a lock, also with one test thread; unchanged code, serve was being edited by another hand), mesh-ensure 7 passed and 1 failed (`the_ensure_rules_give_the_verdicts_of_the_fixture`: fixture `installedVersion` 31 against policy `gateVersion` 36, stale at HEAD), tool-declarations, graph-reset, test-rust-command 0 tests.

Install: `repo run repo-mcp:install` through MCP deadlocked once on a nested self-reinstall (killed by the coordinator). Rerun with `SEMIO_REPO_SELF_REINSTALL=off repo run repo-mcp:install --language=en`: it passed the source admission and compiled; it failed in `semio-build-scheduler` with `cannot find delivery in owned_growth` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs`, `mod owned_growth`, another hand's work in progress, not part of this change). No new native record yet (newest under `/Users/Shared/semio-store/v1/native/darwin-aarch64/` is still `001797734383456-3dc6bda380629019`). Run log `.cache/f/runs/20261220T092927635Z-71204-3tid1e`.
