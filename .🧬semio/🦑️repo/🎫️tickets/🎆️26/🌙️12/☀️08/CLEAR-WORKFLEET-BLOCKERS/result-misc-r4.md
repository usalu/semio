# misc-r4 result (wave 1208a)

Status: PARTIAL. No crate re-checked green; every re-check failed on infrastructure, not on code.

## Verification blockers
- Four `repo cargo ... check --tests --keep-going` runs (combined 29 crates, then 4 crates) ended with
  "The pinned partition of this command holds no kernel for ...cargo/🟦️.ts ... Start the command again" (twice)
  or "The graph service could not answer (timeout ... no confirmed process)". `mcp__repo__cargo` idled 1800 s without progress.
- Consequence: all edits below are static, unverified by compiler.

## Edits (crate: root cause -> fix), all unverified
- semio-os-inference: `Arc<Vec<i64>>` has no RetireOwned -> test wraps it in `ArcLease` (`chain()`, `addr()`).
- semio-os-mcp-shell-channel: async `exchange` -> `exchange_blocking(&mut channel, ..)`.
- semio-framework-process-machine-state: `Choice` has `&'static str` fields -> test compares a tuple.
- semio-os-run: production `parsed.snapshot` is now `Arc` -> `into_snapshot()`.
- semio-os-command-tests: dev-dep `semio-os-spr` gets feature `protocol-laws`.
- semio-os-infinite-board-engine: test macro path and `PortModel` import fixed.
- semio-os-infinite-directed-presentation: dev-dep `semio-framework-value` feature `testkit`.
- semio-os-infinite: admit_root `.result`, close_step via `OriginalJobFixtureCaller::with_effect`.
- semio-os-pack: `funded()` helper; advance/close wrapped in effects (bridge + diagnostics tests).
- semio-renderer-wgpu-shell-dock / shell-session: `ViewModel::new(Locale::En, Terminology::Native)`, `insert`.
- shell-tests-chrome-3, media-presenter: missing imports added.
- program-bridge: TurnGrant `loan` + ShardFrame::Grant fields.
- scene-render: `VfsSchema::descriptor_column_ids()` added (production accessor).
- kernel-runtime: `open_create_app_source` owners, `settle_shutdown` helper, expectations updated.
- semio-os-channel-tests / os-channel: `original_close` helper module path added; ownership `step` via effect; payload `to_vec_owner()`.
- semio-framework-artifact-infinite-dag: stale imports removed, `close_step` via `funded`/`settled`.
- semio-framework-artifact-playbook-playbook: RetainedCloneGrant/Step import added only; `close_step(grant)` calls remain.
- semio-framework-kernel-json (store codec operation test): `close_with` bounds Send+Sync+'static.

## Not done
- semio-os-history-record-decode-tests: 8 tests (identity-records, metadata, edit, conflict, origin/json, records/paged, transition, transition/payload) still use removed `NativeDecodeAllocationPort`/closure `new_forwarded`, and production `step`/`close_step` now take `&mut RetainedAllocationEffect`. Model for migration: `decode/🗂️file/🧪️tests/🦀️.rs` (`source_turn` helper with `native_turn`/`NativeWorkWallet`) plus `original_close::with_port` for the allocation loan.
- semio-framework-kernel-json and semio-os-mcp-schema borrowed-wire `write()` helpers (`close_step(g)` needs an effect, drop `.result` on polls; copy `close()` from the json sink tests).
- semio-os-mcp-plugin-runtime extension-router `serde_json` unresolved (maybe stale).
- semio-os-spr-laws-tests, semio-os-kernel, playbook residuals unseen.

## Update 5 - final verification (after column)
Command: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests --keep-going <27 crates> --jobs 2 --message-format short` (current repo generation, no --lang).

| step | result |
|---|---|
| batch9 (all 27 crates) | 26 crates green; only `semio-os-kernel` red: targets `artifact_command_retirement` (1 syntax error: stray `}` in the actor-identity / group-digest test `use` lines) and `sqlite_snapshot_native_admission` (5 errors) |
| batch11 (`-p semio-os-kernel`, after fixes) | exit 0, `Finished dev profile`, 0 errors |

Per crate: all 27 crates compile their tests (26 in batch9, `semio-os-kernel` in batch11). Warnings only.

### semio-os-kernel (before -> root cause -> fix -> after)
- Before: 157 errors in `sqlite_snapshot_native_admission` plus 1 each in the lib test and `artifact_command_retirement`.
- Root cause: tests were written against removed APIs: the SQLite snapshot hosts now use the receiving protocol (`output` slot, `RetainedWorkOutcome` return, `SqliteStageFailure`), record encode/decode take `&mut` constructors without a body wallet and an `output` slot, `PagedBytes` replaces `Vec<u8>` in `FieldValue::Bytes64`, `NativeSnapshotFailure` exposes `kind()/message()/cause()`, `NativeDecodeControl` keeps its closure borrowed until dropped, `StageAllocation::decode(..)` replaces the forwarded-control constructor, and `artifact_codec` requires `OpBinaryReceiving`.
- Fix: new shared test adapter `snapshot-capability/🧪️tests/🫴️receiving/🦀️.rs` (`adapt`, `staged_turn`, `receive_via`, `validate_via`, `exported`, `imported`, `record_encoded`, `record_decoded`); native-encoding, native-decoding, native-retirement, allocation, io transfer (host decode/encode through `owner.receive` + `copy_text_receiving`/`copy_encode_text_into`, `original_pack_value_operation_receiving!` for `TransferMutation`, `close_original` via funded closes), value-decode binding and dsl decoding tests adapted (explicit `drop(control)` to end closure borrows, `PagedBytes::try_from_slice`, recipients declared before controls). Body-wallet binder kept as `bind_with_body` for the structural-receipt test. History-record-decode, dag, codec-operation, playbook, inference etc. were ported earlier (see Updates 1-4) using the new `funded` / `close_original_bounded` helpers.
- After: green (batch11).

## Not done (supersedes the list above)
- Nothing open for the 27 crates in this lane. Tests were only type-checked (`check --tests`), not executed.

## Update 6 - `cargo test --no-fail-fast` over the 27 crates (BLOCKED, 0 of 27 executed)
Per-crate pass/fail counts: none yet. No test binary of the 27 crates has run; every attempt died before reaching them, on host/tooling causes:
1. test run 1/4: refused, host volume below 8 GiB free (transient; volume later 45 GiB).
2. test run 2: generator `schema-entity-catalog` could not load `@semio-tech/process/routing` (dependency image `.cache/b/d/m` had not attached; coordinator fixed it).
3. test run 3 (all 27): built for ~3.5 h, then a production lib of a peer failed: `semio-ui-wgpu-engine-surface` `resource/🦀️.rs:130` compared `ComponentScene.component_kind` (type `semio_ui_declaration::ui::SurfaceKind`) with `ui_contract::SurfaceKind::{World3d,Canvas2d}`. Unclaimed (`repo claim who`: nobody) and unchanged since 00:39, so per the coordinator rule I fixed it minimally: both comparisons now use `semio_ui_declaration::ui::SurfaceKind::{World3d,Canvas2d}` (the type the node actually carries). Not re-verified by a build yet.
4. test runs 5/6/7: `repo cargo` waited 1-3 h for "the repo install", then was cancelled / `Refusing to wait ... artifact ... release (exclusive) held by process`; the self-reinstall then failed with `signal: 9 (SIGKILL)` and `The overlay volume is unavailable (refused process.nativeBuild.storagekit-wedged ... remedy: sudo killall storagekitd)`.
5. test run 8 (`SEMIO_REPO_SELF_REINSTALL=off`): `Repository Cargo cannot start natively ... capacity policy of the checkout ... no longer fits this repo binary (x-contract); reinstall repo (repo run repo-mcp:install)`.

Blocker for the coordinator: the installed `repo` is older than the checkout's capacity-policy contract and the reinstall is killed by the wedged `storagekitd` (needs `sudo killall storagekitd` on the host, which I must not run). After a successful reinstall, re-run:
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast $(cat pkgs.args)` (pkgs.args is the `-p` list in `🗑️generated/misc-r4/`, kept for that reason; delete it afterwards). Expect a long cold build (~3.5 h seen); batch non-wgpu (19) and wgpu (8) crates if load requires.

## Update 7 - lane R4b (tests of 27 crates): PAUSED by coordinator, 0 of 27 executed
- Repo generation d32a3d233e47 accepted `repo cargo ... test --no-fail-fast <27 -p>` (log `🗑️generated/misc-r4b/run1.log`); cold build ran ~2 h under fleet load (capacity waits of 5+ min).
- One transient `No space left on device` (rustc LLVM error in semio-os-history-schema) auto-retried in a fresh lane.
- Coordinator asked to stop at 1 GiB free on the rust cache image: killed the run (repo pid 92189, cargo 89410 and children). No test binary executed, so no per-crate pass/fail counts and no code fixes in this lane.
- Resume: when coordination.md shows "RUST IMAGE OK", run `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast $(cat 🗑️generated/misc-r4b/pkgs.args)` (batch non-wgpu vs wgpu if memory admission waits).

## Update 8 - lane R4b: first real test run of the 27 crates (non-wgpu 19 executed; wgpu 8 not yet executed)
Logs: `🗑️generated/misc-r4b/run-nw.log` (19 non-wgpu crates, `test --no-fail-fast`), `run-fix1.log` (history-decode+kernel re-run), `run-w.log` (8 wgpu crates), `retry.sh` (auto-retry loop, writes `run-w2.log`).

### Per crate (non-wgpu, first run, passed/failed of the unit+integration binaries)
| crate | result |
|---|---|
| semio-framework-kernel-json | ok 3/0 |
| semio-framework-process-machine-state | ok 4/0 |
| semio-os-channel | ok (5 binaries, 7/0) |
| semio-os-command-tests | ok 70/0 |
| semio-os-infinite-directed-presentation | ok 4/0 |
| semio-os-infinite-board-engine | ok 0/0 (no tests) |
| semio-os-mcp-schema | ok 1/0 |
| semio-os-mcp-shell-channel | ok 22/0 |
| semio-os-run | ok 39/0 |
| semio-os-spr-laws-tests | ok 73/0 |
| semio-framework-artifact-infinite-dag | FAIL: SIGABRT (sqlite snapshot test: "snapshot retirement exceeds original physical grant", then destructor panic), 5+ failures before abort |
| semio-framework-artifact-playbook-playbook | FAIL 12/4 (generation tests `generation.rs:19/30` left!=right, ordered-map root not retired before drop) |
| semio-os-channel-tests | FAIL 96/2 (`archive_decoding`: `born > 0`, `calls > 14`) |
| semio-os-history-record-decode-tests | FAIL 0/15 first run, 1/14 after fixes (see below) |
| semio-os-inference | FAIL 29/9 |
| semio-os-infinite | FAIL: `original_world_resources` 1 ok, 3 FAILED, 1 hung (killed by me after 4 min CPU spin: `actual_native_world_gpu_residency_uses_same_loan_and_exact_cache_handback`) |
| semio-os-kernel | FAIL: lib 5/1, `artifact_command_retirement` 0/3 -> 0/2, `sqlite_snapshot_native_admission` fails (see below) |
| semio-os-mcp-plugin-runtime | FAIL 18/1 (`extension_router::laws::a_cancel_stops_the_batch_before_the_extension_is_asked`, Option unwrap None at extension-router `229`) |
| semio-os-pack | FAIL 21/2 (`original_wire_value_orders_unique_headers...` and diagnostics projection: heap observation (0,0) vs reported progress (392,0)) |

### Fixes made (root cause)
1. history decode tests: `turn()` quotes 4096 work, the original effect widens it by `ORIGINAL_INVOCATION_WORK` (1) -> 4097 > wallet quantum (4096, and 1 in `native-work.json`), so every quote was refused ("History test work quote was not admitted"). Quantum is now 4097 in `native-work.json`, `native-work.schema.json` (no TS twin exists) and every `NativeWorkWallet::new(1_000_000,4096)` under `history/decode/*/🧪️tests` plus `testing/♻️retirement` helper.
2. `testing/♻️retirement/🦀️.rs close_original_bounded`: production `admit_owned_retirement` now charges copy bytes (`controlled_retirement_birth_demand`: size_of Option<T> + ControlledRetirement<T>); the birth grant is lifted to cover it (`funded_birth`), all other assertions kept. Not yet re-verified by a run.
3. kernel `actor-identity` test: `SharedUtf8::lease_demand().copy_bytes` is 0, so `copy_bytes-1` overflowed; the denied-grant list now skips the impossible copy denial via `checked_sub` (verified: that test no longer fails in run-fix1).
4. kernel `store/command/retirement` test: the exact-constructor grant lacked the copy-byte demand (`size_of::<Option<ArtifactCommand<String>>>() + size_of::<ControlledRetirement<..>>()`); added. After it the test fails later with "command admitted an unfunded original constructor" (one denied grant is still admitted; needs the real demand per axis, not `frame-1`).

### Still failing, diagnosed but not fixed (each needs a design call, not a mechanical edit)
- inference: `fuel_used <= items` (3 tests, `unit/🦀️.rs:381`): paged-list reservation/release steps charge `work` fuel per item, so the old "one fuel per item" bound no longer holds; `turns < 1024/10000` (2) loops; source test "native receiving ran the registry step"; 3 tests rejected by `testing/admission/effect:58` ("fixture grant ... exceeds its finite Source stock"; derive via `Wallet::within`).
- history decode: `RetainedHistoryIdDecode::close_step` returns `Progress` where the test expects `Blocked` for an items=0 grant (`covers` does not check items); others pending a re-run with fixes 1-2.
- kernel: `retained_codec_catalog` test left!=right; `group_digest` `turns < maximum_turns`; snapshot relocation "retained snapshot requires its declared owner retirement".
- infinite-dag / playbook / channel-tests / pack / plugin-runtime / infinite world resources: as in the table; unfixed.
- wgpu 8 crates: first attempt hit a mid-edit state of a peer production lib (`semio-plugin-tool-machine/follow` vs `NativeSeedTemplate::fields`, both rewritten 18:56; consistent now). Re-run is blocked: the installed repo keeps being invalidated by peers' repo-source edits ("installed repo does not match ... reinstall already running"). `🗑️generated/misc-r4b/retry.sh` re-runs `w.args + history-decode + kernel` every minute until repo accepts the call; results will be in `run-w2.log`.
- Earlier unverified fix from lane misc-r4 (`semio-ui-wgpu-engine-surface` SurfaceKind comparison) is still unverified.

## Update 9 - lane R4b: spec decisions (cargo blocked again by repo-install churn; edits below are static, unverified until `seq.sh` runs)
Authority: docstrings of `semio_framework_value_control_contract` authoring (`🎟️authoring/🦀️.rs`: `invocation_extent`, `invoke_original`, `AuthoringWallet::run`/`run_invoked`), `StepContext::consume_fuel` docs (job `⏱️context/README.md:124`), `observe_backing` doc (history testing retirement).
1. **Denied-grant tests (history identity/id/message/operation/origin/records, kernel command retirement, kernel actor-identity): the TEST violated the spec.** `invoke_original` docstring: "With `narrow` the operation sees exactly that grant and work; without it the whole widened extent". `run_invoked` calls `invoke_original(effect,None,..)`, and `invocation_extent` widens `maximum_items` to `.max(1)`, depth to the handoff depth and copy by the handoff. So a denied grant with `maximum_items:0` / `maximum_depth:0` is silently re-funded and the step correctly returns `Progress`/admits. A denial must be run on an exact effect: added `funded_exact` (history testing) and `exact` (kernel tests) using `AuthoringWallet::run` (exact grant, no widening) and switched every denial call to it. Production `covers(..)` (items>0, every axis) is correct and unchanged. Answers the history identity `close_step` `Blocked` vs `Progress` and the kernel "unfunded original constructor" questions.
2. **Kernel command retirement exact grant: test violated the spec** (birth demand = `controlled_retirement_birth_demand`: copy = size_of Option<T> + size_of ControlledRetirement<T>); grant now carries the copy bytes (Update 8).
3. **Unbounded loops, semio-os-infinite `original_world_resources`:** `while !caller.terminal_is_empty(){caller.retire_step(..)}` (4 sites) and `while !native_paid(.. mesh3d_allocate_step ..){}` had no deadline; replaced by bounded `retire_all` / 4096-turn loops that assert instead of spinning. Root cause of the non-progress still to be found by running (`seq.sh` -> `inf1.log`); 3 more `while` loops in that file are unbounded (`root.terminal_is_empty`, `row.is_some`, `loans.capture_complete`) and will be bounded next if they are the spinners.
4. **SIGABRT in infinite-dag:** the abort is a secondary effect: the first panic (`snapshot retirement exceeds original physical grant`, `io/control/snapshot` `retire_inputs`) unwinds into `Owned::drop` (`dag/io/sqlite/snapshot/tests:107`), whose `assert!(turn<999_999,"cleanup stalled")` panics during unwinding -> abort. Backtrace run is queued (`dag1.log`); the drop will be made unwind-safe (skip assert when `std::thread::panicking()`), the real error is the grant accounting in `retire_inputs`.
5. **`fuel_used <= items` (inference, 3 tests), pack heap vs progress:** decisions pending measurements; so far: fuel is Work (`consume_fuel(units)` "decrements remaining fuel by units ... after doing work"), items bound retained-item progress only, so "fuel_used <= items" has no basis in the protocol docs unless every event costs exactly one unit; the paged-list reservation/release steps charge `work` (quote) per item. Canonical measure for pack: `observe_backing` doc says the physical allocator observation is the measure, and the test asserts progress == observed heap; production reporting 392 retained bytes with zero observed bytes over-reports.

## Update 10 - lane R4b: system-cargo fallback queued, starved by host
- Bare system cargo was SIGTERMed by the memory warden (exit 143); relaunched as `repo capacity run --memory=3072 -- <toolchain cargo> test --manifest-path <dag>/Cargo.toml ... --lib sqlite_snapshot_framework_dag_normal_owner_public_registration_words_and_edit` with private `CARGO_TARGET_DIR=🗑️generated/misc-r4b/tgt` (script `🗑️generated/misc-r4b/sys.sh <name> <crate-dir> <cargo-args>`, log `sys-dag.log`).
- After ~40 min it is still in the capacity queue ("not enough free memory", "memory warden holds subjects suspended", "waiting for host recovery"; spare memory was -9 GB). Nothing compiled, so the `retire_inputs` grant error, the infinite stall, `fuel_used` and the pack heap numbers are still unmeasured. seq.sh was killed (no second cargo).
- Next, once the job starts: `sys.sh sys-inf <os-infinite>/Cargo.toml --test original_world_resources -- --test-threads=1` (the `🗑️generated/misc-r4b/tgt` dir is reused), then inference and pack with printouts of `fuel_used`/heap vs progress.

## Update 11 - lane R4b: measured results through `repo cargo` (generation fc577cbda8c4)
Logs: `🗑️generated/misc-r4b/dag2.log` (backtrace run), `dag3.log` (whole dag lib after fixes).
- **SIGABRT (infinite-dag): FIXED.** Cause confirmed: panic-in-drop during unwinding in the fixture `Owned::drop`. After the `std::thread::panicking()` guard the lib runs to completion: 78 passed, 10 failed (was: process abort).
- **Primary `retire_inputs` grant error: DIAGNOSED, test sized wrongly.** Error value carried `progress{copied_items:155127, copied_bytes:1048548, retained_capacity_bytes:873200, released_bytes:331668}` against the test's `maximum_copy_bytes:1048576`. Spec: `NativeSnapshotEncodeOwner` docs ("keeps the original caller's grant immutable beside its cumulative native owner", `remaining_grant` = "unspent authority from the original caller's cumulative physical receipts") - the export grant is one cumulative stock for body plus retirement, and the export body alone copies 1048548 B, leaving 28 B. Production is right; the test grant (1 MiB copy) is below the measured need. Export/import grants in `dag/io/sqlite/snapshot/tests` raised to 16 MiB copy (items/capacity/release/depth unchanged). After it the export no longer fails.
- **Remaining dag failures (10), measured:** 7 sqlite snapshot tests fail only in `Owned::drop` ("original DAG fixture cleanup stalled": `ControlledRetirement::step` never reaches `terminal_is_empty` in 1,000,000 turns; likely the owner `requires_original_birth` and needs the original close loan the fixture never provides; DIAG eprintln added to the fixture to confirm, run `dag4` queued); `retained::...neutral_fixture_retires...` `ticket.is_none()` (retained tests `unit/🦀️.rs:139`); `dag_member_receives_every_node_kind_natively...` "original DAG step" (`:302`); `direct_leaf_roster_and_codec_contracts`: "native tree action exceeds its original work ceiling" (`vcs/tests/dag-direct:158`).
- **Not yet measured** (repo install churn blocked `repo cargo` again right after dag3): `semio-os-infinite` stall, inference `fuel_used`, pack heap-vs-progress, 8 wgpu crates, re-run of history-decode and kernel after the exact-grant (`funded_exact`/`exact`) edits. `🗑️generated/misc-r4b/retry1.sh dag4 ...` is retrying the DIAG run; remove the temporary `DIAG` eprintln in `dag/io/sqlite/snapshot/tests/🦀️.rs` after use.
