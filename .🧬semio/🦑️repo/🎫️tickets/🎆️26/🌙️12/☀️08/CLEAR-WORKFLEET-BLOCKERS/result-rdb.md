# Lane RDB result

Base paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/`.

## 1. semio-os-store-durable-group-tests

### Done
- E0432 fixed: the companion `Cargo.toml` (`🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/`) gained the `semio-os-store-canonical-json` path dependency, and the semio-os-vcs dependency enables `identity-testing`. The test target compiles.
- Test fixes: fixture paths moved to `🧪️tests/🧫️fixtures`, the `assemblyDiagnosticTransfer` key added to `🧪️tests/🧫️fixtures/🔣️.json`, `NativeEncodeControl::new` replaced by `new_retained` (fixtures and `advance_binding!`), `bound_three` uses the identity authority with the fixture work lender, and the journal-record test is async and verifies the typed decision.
- Product fix: `📜️wire/📤️source/🦀️.rs` planner emitted a number array for `recoveryPack` where `canonical_json()` emits base64; it now emits base64 for `NativeOctets`.
- Shared test fixture: `🏪️store/🧪️testing/🧭️prelude/🦀️.rs` `receive_with_work` now admits the turn capacity of its grant before the operation (the retained control otherwise has a zero ceiling and every capacity allocation is refused).
- `observe_close_journal` uses `receive_with_work`.

### Verified by
`repo cargo -- test -p semio-os-store-durable-group-tests --no-run` compiles. Last full run (all edits): 25 passed, 21 failed.

### Not done
21 tests still fail. They are behind the in-flux original-receiving / caller-loan redesign of `semio-framework-value` (files under `🌱️value/🛬️decode` are modified by other lanes right now), not behind a stale test path:
- 10 binding-ladder tests: `bound_three` makes 4096 `advance_binding` turns and stays at step 0 with progress (1 item, 2 bytes).
- 4 assembly tests: "binding authority / assembly Store admission retains its original receiving refusal".
- `durable_pack_planning_borrows_original…`: "original work requires its original caller loan" (line 327, `NativeEncodeControl` without a work recipient).
- `durable_journal_close_preserves…`: "terminal ticket has no explicit native header lifecycle".
- `durable_canonical_planning_pays_a_mebibyte…`: 2001 turns in the measure phase (bound 2000), the planner is one turn per 512 bytes at depth 3, not the chunked law the test names.
- `durable_binding_plans_before_consumption…`: `(32,32)` vs `(0,0)` at line 474.
- `outbound_announcement` and `deferred_reprojection` (`receipt.fits(grant)` at line 375).
A real fix needs the framework owner of the retained-receiving contract.

## 2. semio-os-store-sync-tests-1

### Done
E0277 fixed: `DemoMutation` derives `DslReceiving` and `NativeReceive` and uses `original_ordinal_operation_receiving!`. Masked compile errors fixed (history-edit envelopes through `actor_identity_turn`, `*parsed.snapshot`, `ExternalChanged` arm). Ten `EntityIdentityAuthority` constructions now `.with_work_lender(FixtureIdentityWork)` (vcs feature `identity-testing` in `🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/Cargo.toml`). Two `fixture_path!` roots corrected (`🧫️fixtures`, `⚖️parity/🧪️tests`).
Product fixes: `🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs` `read_archive` no longer decodes (so a corrupt archive reaches the actor, which reports `folderArchiveCorrupt` instead of `folderReadFailed`); `🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs` counts `folder_writes` under `cfg(any(test, feature="testing"))` like its field and accessor, so companion crates see the count.

### Verified by
`repo cargo -- test -p semio-os-store-sync-tests-1`: 52 passed, 0 failed, rc=0.

## 3. semio-renderer-wgpu-engine-attach

### Done
`[dev-dependencies]` gained `semio-renderer-wgpu-engine-registry` with `features = ["testkit"]` (`📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/Cargo.toml`). The testkit stays public API behind its feature.
### Verified by
`--no-run` compiles; `test -p` rc=0 (0 tests).

## 4. semio-renderer-wgpu-engine-attach-tests-2

### Done
Handcrafted the missing fixture `…/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🧲️marquee-and-navigator-laws/navigator-overlay.json` (rect `[0,25,200,150]`, derived from the camera math). Three source-scan tests pointed at moved code (`📦️prepared-engine-canvas`, `🗂️engine-surface-registry/🧯️surface-retirement-ladder`, `pub fn` markers) and were updated.
### Verified by
81 passed / 4 failed.
### Not done
4 tests fail on the flow host (`node_graph_attach_tests::*` x3, `populated_flow_surface_closes_history_and_cache_before_slot_reuse`): product behaviour in `🌊️flow/🖥️host` that other lanes are modifying; not a fixture or path problem.

## 5. semio-renderer-wgpu-shell-windows

### Done
`[dev-dependencies]` gained `replication` (renamed `semio-framework-replication`) and `semio-plugin`.
### Verified by
`test -p` rc=0 (0 tests).
