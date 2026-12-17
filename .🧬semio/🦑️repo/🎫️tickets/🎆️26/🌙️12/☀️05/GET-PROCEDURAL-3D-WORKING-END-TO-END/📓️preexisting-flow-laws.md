# Pre-existing flow host law failures: static diagnosis (nothing compiled or run)

Flow host = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host` (FH below).

## 3. `recorded-math-resume` -- law stale (FIXED)
- Test: `FH/📥️evaluation/🧪️tests/🔁️math-resume.rs:102` builds the expected resume request from the captured fixture plus `resume`, `inputJson`, `dependencyJson`.
- Code: `FH/📤️publication/📡️invocation/🦀️.rs:34` (`request_json_cold`) and `🧾️request-work/🦀️.rs:24` also emit `"roundUnits":4096`. Added by a3fa1c8d2c7 (2026-11-29, `git log -S roundUnits`). Fixture `🧫️fixtures/🔁️math.json` has no such key, so equality failed.
- Fix applied: `expected["roundUnits"] = 4096.into();` after the `dependencyJson` line. The wire is correct, the law lagged.
- Verify: `repo cargo --store=shared --configuration=prototype -- test -p <laws crate> --test recorded-math-resume` (target declared in `FH/⚖️laws/📦️packages/🦀️rust/Cargo.toml:66`).

## 1 and 2. evaluation_tests (`FH/📥️evaluation/🧪️tests/🦀️.rs:14,31`) -- not determinable statically, not edited
Both drive `FlowEvaluationReplyReceiver` (`FH/📥️evaluation/🦀️.rs`, phases 9 to 12, lines 67-69) into `HistoryFoldIndexInsert` (`🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🗂️index/🪴️insert/🦀️.rs`, `step` l.54, `commit_or_replace_with` l.81). Both are owned by the other agent (receiver, shared insert path), so no edits.
- Law 1 reading: receivers 0 and 1 both reach phase 11 on an empty index, receiver 0 commits (epoch bump), receiver 1's commit returns `(None,..)` on `epoch != mutation_epoch` and the receiver goes back to phase 10, where `step` resets the cursor on epoch change. That logic looks correct, so the failure is a quote/grant mismatch (test grants `maximum_items:1`, `64.max(d.copy_bytes)`, `maximum_depth:d.depth` with demands from `next_demands`; phase 11 quotes `insertion.next_demands`, epoch-stale quote is `depth:1` only, while commit needs `depth_demand`/`commit_copy_byte_demand`) or a stale test, not the revalidation itself.
- Law 2: the grant helper fixes `maximum_items:1` and checks per-step `p.fits(g)` and heap == receipt; any receiver change that spends more than one item per step (the uncommitted decoder change in resolve-units.md) or the per-entry insert/retire cost changes the receipt equality. Needs the actual assertion text.
- Required next step (one run, heavy slot): `repo cargo ... -- test -p <flow host crate> --lib evaluation_tests:: -- --nocapture` and read the first failing assert line; then compare to `git log -p c7d39e7de94 -- FH/📥️evaluation/🦀️.rs` (last receiver commit, 1-line change) and c2477fa4da5 (insert path, 2026-11-08).

## 4. Registry teardown in `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing` -- cause not found statically
Mechanics: `FixtureRegistryHost::close` (`FH/🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/🦀️.rs:152`) ignores the `Result` of `host.retire_cold()`, then loops `RegistryRetirement::close_step` (`🧠️neural/⚙️engine/📔️registry/🦀️.rs`), which makes no progress while `Arc::get_mut(final_root)` fails, i.e. while any `SharedRegistry` clone (each holds `final_root`) is alive or was never handed off via `RegistryLeaseRetirement`. Checked and clean: `PendingExtensionEval` (plain Strings), `evaluate_cold_step_with_seeds` (local `registry` dropped), `FlowHostPayload` retires `operator_registry` as a lease (`🧹️retirement/🦀️.rs:7`). Not clean: the `Err(err)` arm of that function does not retire `snapshot`/`channels`.
Recommended: make `close` assert `host.retire_cold()` is Ok (`.expect`) to separate a refused host close from a held registry, then bisect by `Arc::strong_count(&registry.final_root)` after `settle_baseline`.

## Flow host green pass (verified runs, 2026-12-13)

- `concurrent_evaluation_progress_revalidates_its_index_insertion`: pass (laws caller funded with `quote_ceiling()` fuel; close quote of 4 units never fit fuel 1).
- `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing`: pass (fixture host no longer aborts in Drop while panicking).
- `evaluation-reply-units` (3 tests) and `recorded-math-resume` (2 tests): pass.
- `original_completed_preview_evaluation_donates_dictionary_to_actual_original_paid_cache`: FAIL. Decoder copy demand is 26608 bytes (body now 65536). A denied step at phase 3 still advances the receiver to phase 4 (`assert_eq!(receiver.test_diagnostic(),before)`), a denied-grant purity question in `FlowEvaluationReplyReceiver::step`; unresolved.
- Host lib: 137 passed, 10 failed (was 84/63). Product fixes: cold history work lender in `history_identity!` (48 tests), `kind_infos` borrowed instead of cloned alias in clusters, cold baseline clears `baseline_geometry_pending` when no geometry port.
- Remaining host failures (not fixed): `link` WIRE column missing in synapse parser vs demo example (2), brep bridge edge ids (1), cyclic-edge leaf ops (1), gesture journal ops count (1), close-slot heap observation (1), inline continuation admission (1), registry generation stamp (1), invalidated-session terminal (1), registry-generation shared alias (1).
- Laws lib: 47 passed, 10 failed beyond the donates test (invocation ledger, origin-work, read tick store disposer, work/opportunity close budgets, json field, pipeline target); pre-existing, not triaged.

## Flow host laws, second pass (2026-12-13, paused before final verification)

Last verified host lib run (host4, before the final edits below): 143 passed, 4 failed. The final run was refused for disk (exit 75) and the coordinator paused all cargo jobs, so the edits marked UNVERIFIED have not been compiled.

### Product bugs fixed
- `raw_dag_snapshot` (`FH/🌳️host-evaluation-history/📝️dag-sync-widget-properties-and-canvas-settings/🦀️.rs`): the cycle test judged every edge against all other edges, so every edge on a cycle was dropped (3 `removeSynapse` leaves instead of 1). It now accepts edges in order against the edges accepted so far, so only the edge that closes the cycle is dropped. Verified (cyclic-edge leaf law passes).
- `invalidate_for_flow_extension_registry` (`FH/⏱️eval-session/🧩️extension-generation-and-preview-retention/🦀️.rs`): never swept the neural cache although the law and its docs say it must. It now does `begin_epoch()` then `sweep()` on success. Verified.

### Stale tests fixed (law unchanged, test lagged the code)
- brep bridge edges: test looked up engine edge ids 112/113; engine edge ids are allocated after the handles. It now resolves them through `edge_id_map` by synapse id. Verified.
- gesture journal ops count: a refused gesture empties the journal (`journal_moves` docs), so the refused case owes 0 operations, not `pending`. Verified.
- inline continuation admission: a prepared latch row is not a never-ticked window. The chain-ledger law needs a prepared window to be quiesced, so the "never ticked owes its first hop" assertion now runs before the latch is prepared. Verified.
- invalidated-session terminal state (2 tests): closing used a fixed 64-byte copy grant, too small for the invalidation sources. A quoted grant helper (`quoted_fixture_close_grant`) is now used. Verified.
- registry-generation stamp: a host dispatching through its own immutable registry (`operator_registry_generation()==0`) is never superseded by the process-wide registry. The law is now stated on the host stamp (0) and a superseded stamp (+1), without installing a global manifest. The shared-alias panic was the `map_err` dropping un-retired baseline aliases on an Err path; the test now retires them. UNVERIFIED: the underlying Err of the first `install_eval_baseline` is still unexplained.
- close-slot heap observation: the host test binary did not link the testing allocator (host `dev-dependencies` lacked `semio-framework-job` with `testkit`, which the laws crate has). Added it. UNVERIFIED.
- demo example `link:WIRE` (2 tests): the `FlowHostSnapshot` schema (`SynapseSpec`: id, from, to, fromPort, toPort) has no WIRE column, so the example was wrong, not the parser. Rewrote the synapse table, and also fixed widget keywords (`inputSlider`, `outputPreview`), required `params={ }` and `preview={ }`. The result equals `FlowHostSnapshot::default()`. Both copies changed (framework demo and the flow plugin demo). UNVERIFIED.
- donates test: the "denied" grant list always included `maximum_depth:0`, which is not a denial when the quoted depth is 0 (phase 3 with an already terminal decoder). The denial is now conditional on `d.depth>0`. The receiver itself is unchanged. UNVERIFIED (laws crate).
- debug prints: removed the `DBG_CLOSE` no-op statements in `FH/📥️evaluation-source/🧵️work/🧪️tests/⏱️opportunity/🦀️.rs` and the leftover no-op `turn<4||turn%50000==0{}` / `index<12||...{}` statements in the evaluation and receive law tests.

### Not yet triaged (needs a laws crate run)
Laws lib (47 passed, 10 failed before this pass): invocation ledger, origin-work, read tick store disposer, work and opportunity close budgets, JSON field, and the pipeline target test. `semio-framework-value-ordered` lib has never been run.

### Update (2026-12-13, run status at the second pause)
- host7 (verified): host lib 146 passed, 1 failed. The demo example, close-slot heap, brep, cyclic, gesture, inline-continuation, invalidation and registry-sweep fixes all passed. The only failure was `a_superseded_registry_generation_re_dispatches_an_unchanged_tree`, whose real error was `baseline publication must complete before installing another lease`: the fresh replay host still owed its baseline publication.
- Fix applied after host7 (UNVERIFIED): `settle_baseline(&mut host)` before each `install_eval_baseline` in that test.
- host8 and host9 produced no result: host8 was refused for memory, and host9's lane was collected mid-compile by the coordinator. I killed the remaining cargo chain so the component rebuild can use the disk.
- Still to run, once the coordinator resumes cargo: host lib (expected 147/0), laws lib, the `original-evaluation-pipeline` target test, and `semio-framework-value-ordered` lib. Laws lib failures are still untriaged. Final counts are not available yet.
