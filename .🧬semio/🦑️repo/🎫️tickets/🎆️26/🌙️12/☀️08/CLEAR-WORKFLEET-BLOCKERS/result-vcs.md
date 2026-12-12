# Result VCS: store-tests-02 compile + clamp, flow-vcs-laws failures (2026-12-12)

## Done
### semio-os-store-tests-02 (compiles, clamp test 4/4 green)
- Compile error was NOT a stale-copy revert: `Cargo.toml` of `semio-os-store-tests-02` never declared `semio-framework-value-testing-admission`, while the included `🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs` imports it. Added the path dependency (same line as the sibling store crates).
- Real stale-copy revert found and restored: `🧾️document/📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs` had the HEAD hunk `turn_quote_verdict(cx, need, envelope_copy as u64 + 1, 1, 1)` dropped (5-arg signature), which broke the whole store document crate.
- Clamp test `edit_message_clamp_cursor_matches_neutral_rows_and_cancels_bounded` livelocked in three places, all stale grants against the exact quotes:
  1. test `paged_rows` granted copy 0 / depth 1 while `ReplayMessageAccumulator::append_demands()` quotes reserve copy bytes and depth. Now grants exactly `append_demands()`.
  2. runtime bug: `FinalMessageSelection` had no depth quote for its `Pages` phase (source page release needs depth 3, publication hard-coded `depth: 2`, so production would stall the same way). Added `FinalMessageSource::release_depth_demand` (accumulator: `next_release_depth_demand().max(1)`; `Vec`: 1) and `FinalMessageSelection::next_step_depth_demand(source)`; `📤️publication` `selection_demands` now quotes `cursor.next_step_depth_demand(source)?`; the test uses the same quote.
  3. test `close_pages` granted depth 1; now `owner.next_close_depth_demand()`.
- Files: store `🧪️tests/🌆️bin-02/📦️packages/🦀️rust/Cargo.toml`, `📨️messages/✂️clamp/🧪️tests/🦀️.rs`, `🧾️document/.../pack-scan-and-fold/🦀️.rs`, and in `📡️replication/🎮️mutation/📨️messages`: `✂️clamp/🦀️.rs`, `📤️publication/🦀️.rs`.

### semio-os-flow-vcs-laws (6 failures; 1 fixed in tree, 5 diagnosed)
- `default_flow_example_dsl_round_trips`: two stale facts. (a) path `../📚️examples/🗣️.dsl.semio` no longer exists (examples live at `🗿️artifacts/🌊️flow/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio` since commit 770); test path fixed. (b) once found, the example used a `synapses [id:TEXT link:WIRE]` table, but `SynapseSpec` has five text fields (`id from to from_port to_port`); example rewritten to `[id:TEXT from:TEXT to:TEXT from-port:TEXT to-port:TEXT]` with `s1 slider add number a`, `s2 add preview sum ""`. NOT yet re-run (see below).
- The other five (`a_streamed_layout_drag_produces_one_edit`, `command_envelope_round_trip_holds_for_an_applied_operation`, `retained_vcs_complete_route_rejects_hidden_scans_...`, `retained_vcs_shared_snapshot_readers_retire_...`, `retained_vcs_language_neutral_vector_signatures_...`): first two panic with `NativeEncoding(UnsupportedOwner "original work requires its original caller loan")`. Root cause is a stale test harness, not a runtime regression: the `history_identity!` macro (`🌿️vcs/🦀️.rs`) builds `EntityIdentityAuthority::new(..)` with no `with_work_lender(..)`, but native encoding now requires the live caller's Work loan (`ControlledOperation::prepare`). The supported pattern is `CallerIdentityWork(&mut cx.native_encoder_work)` from `semio_plugin_testing_laws::artifact_app_laws` under an `OriginalFixtureCaller`/`OriginalJobFixtureCaller` step context. Migrating the async dispatch tests to run inside such a caller turn is a harness rewrite (about 8 call sites of `history_identity!`), not a local fix; not done. The remaining three (route start, shared reader close step, vector signature "this law's own definition") were not diagnosed individually; they likely share the same loan cause (route start and reader close go through encoding) but unverified.

## Verified-by
- `repo cargo test -p semio-os-store-tests-02 --lib clamp`: 4 passed, 0 failed (includes the RET `next_demand(body)` edit and the three fixes above).
- flow-vcs-laws after the path fix: 29 passed, 6 failed (before the example rewrite); the final run after the example rewrite could not complete because a peer's in-flight untracked crate `store/🎮️one-item/📬️publication/📥️lifted` (`unresolved import protocol`) breaks the build graph of that crate. DSL example rewrite is written, not run.

## Not done
- Harness migration of flow-vcs-laws to a caller loan (5 failures); the DSL test result after the example rewrite.
- INSTALL REQUEST filed: runtime changed (`FinalMessageSource::release_depth_demand`, `FinalMessageSelection::next_step_depth_demand`, publication quote).
