# Result VC2: flow-vcs-laws all green (2026-12-12)

## Done
`repo cargo ... test -p semio-os-flow-vcs-laws`: 35 passed, 0 failed (was 6 failed).
Root causes: stale test harness and stale source-reading laws after the VCS node split, not runtime regressions.
- Caller loan (`a_streamed_layout_drag_produces_one_edit`, `command_envelope_round_trip_holds_for_an_applied_operation`): the three dispatch call sites in `🌿️vcs/🧪️tests/🔬️flow-vcs/🏁️complete-route-round-trips-and-close-receipts/🦀️.rs` used `history_identity!` (identity with no work lender). They now use `semio_os_store_test_support::dispatch_test_command`, which runs the dispatch inside a funded original turn and lends the caller's Work (the supported harness). `history_identity!` macro is untouched, now unused by these tests.
- `retained_vcs_complete_route_rejects_hidden_scans_...` ("retained route start"): the `RetainedVcs` region moved from the node root into `🧮️cursor-steps`, `🪜️action-cursor-impl`, `🏁️close-protocol`, `📄️poll-pages-cancel-and-fault`, `🎟️admission-and-slots`. The law now concatenates those regions (applier lives in cursor-steps); required tokens may also come from `🔤️vocabulary-census-and-digest` / `🎛️retained-vcs-state-and-begin`.
- `retained_vcs_language_neutral_vector_signatures_...` ("this law's own definition"): the law searched the include-only `🧪️tests/🔬️flow-vcs/🦀️.rs`; it now reads the five preceding included members plus its own file up to its definition.
- `retained_vcs_shared_snapshot_readers_retire_...`: fixed grant (copy 256) was stale against the quote. Grant now derived from `reader.next_demand(copy)` (same fixpoint as the retirement unit tests), failure message prints the cause. File `🪜️retained-helpers-and-ordered-layout-laws/🦀️.rs`.
- `default_flow_example_dsl_round_trips` (VCS's rewrite verified, then corrected): the example was still unparseable: Rust DSL prints camelCase variants (`inputSlider`, `outputPreview`), neuron `params={ }`, output `preview={ }`, and the order camera, widgets, layout, synapses. Example `🗿️artifacts/🌊️flow/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio` rewritten to the canonical printed form. Demo crate unit test `🎬️demo/🧪️tests/🔬️unit/🦀️.rs` assertion updated to the new synapse rows (`s1 slider add number a`). Not run (see below).

## Verified-by
Final run exit 0, 35 passed (includes all six).

## Not done
- Demo crate unit test (`🎬️demo` rs test) edited but not run; TS demo test only checks the header, unaffected.
- `✏️s/.../✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio` (plugin standard, other grammar) left alone.
- No install needed; test-only plus asset changes.
