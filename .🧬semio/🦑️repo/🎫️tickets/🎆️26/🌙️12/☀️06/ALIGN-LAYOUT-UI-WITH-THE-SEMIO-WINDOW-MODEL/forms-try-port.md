# Forms Try Window Port (Unrelated Fundamental Breakage)

The layout editor's dev-dependency on the forms test crates no longer compiled against the current framework.

## Ported
- `▶️try/🎚️config`: `original_pack_value_operation_receiving!` for the mutation (`OpBinaryReceiving`) and `store_disposer_birth`, as the Flow main window config does.
- `▶️try/🫧️transient`: `RetireOwned` via `type RetirementCursor` + `retirement_seed` with `ArcLease`; the answer root is a key-sorted `Arc<Vec<(String, TryValueContent)>>` (binary search) because the framework retires no std `BTreeMap`.
- Stale tests moved to current APIs: diff unit test (`ColdMutationDiff`, `ColdDiffAlgebra::inverse`), mutations unit test (`ColdMutation`), xlsx and csv/zip export tests (`IoRunControl`).

## Result
- `cargo check --tests` passes for `semio-s-artifact-forms-forms-tests-2` and `-tests-3`.
- tests-2: 16 passed, 4 failed (UI arena "no accepting lifetime registration", ordered-map root retired before drop) — response browser / submission tests, not the Try window.
- tests-3: 110 passed, 17 failed: the bundled Forms template text fails to parse (`expected RBrace, found Ident 'fixture-slug'`) and `inverse_*` tests refuse with `mutation.target-missing` on `step-outro`.

## Open
These forms runtime failures need their own work (template text fixture, UI arena lifetime registration); they do not block layout.

## Forms editor lib tests (`semio-s-artifact-forms-forms-forms`)

`cargo test -p semio-s-artifact-forms-forms-forms --lib`: 84 passed, 4 failed (of 88). It started at 19 compile errors. `submitted_long_answer_retains_a_read_only_paged_view` lives in `-tests-2` and passes there (1 passed).

### Compile fixes (tests adapted to the current APIs)
- `ActionMeta.view_state` is `Arc<ViewModel>`. Wrapped with `Arc::new` in the unit, builder and submit tests.
- `FormsPlayApp::command_from_action` takes `&mut Option<DslValue>` and `&mut Option<Fault>`. Updated every call in the unit, builder and inspection tests.
- `OwnedFormsApp` replaces the bare `FormsApp` in the `patch-vector-field` and `add-question-option` tests. `context::config` returns `Arc<FormsConfig>`.
- `OriginalTurnFailure` has no `code`. The frozen-press test reads `primary_fault().code`.
- `ChunkAddressableJson` serde oracle impls: the `cfg(test)` gate never applied to the downstream test crate. Gated on `cfg(any(test, feature = "serde-oracle"))`. The feature lives on `forms-forms-commands-try` (optional `serde`) and is enabled by the editor crate's dev-dependency.

### Runtime fixes
- `initial_try_values`, `submit::handle_window` and `try_wizard::render` dropped `OrderedMap<DslValue>` roots without retiring them. They now call `retire_cold`.
- The demo template and the three grammar files (`.grammar.semio`, `.g4`, `.ebnf`) used `fixture-slug`. The question field is `example_id`, so they now use `example-id`. The Python mutate fixture was updated too.
- `PatchQuestions::value_json` rejected an empty `param_key`. The handler and the visibility inspector use `""` for the root condition path, so the validator now only rejects keys longer than 128 bytes.
- `FormsPlayApp` installs `ColdMutationApplyFactory` as the shared semantic (one-item and replay) preparation through `build_document_store_owners`, as Jack does. The deleted `FormsStorePreparationFactory` had supplied this. Without it, archive load and derived operations failed with "initialization requires its original installed native semantic producer".

### Test harness fixes
- `OwnedFormsApp` also owns a `FixtureUiArena`. The 8 sync UI tests (extension question, paged factory, document panel and inspection) join `FixtureUiArena::admit()`.
- Command verbs (`addBlock`, `patchQuestions`) are manifest commands, not window actions. The framework refuses them by action key (`unknown action key`, `window kind ... does not own action`). The builder gesture and field-transaction tests now dispatch them through `context::dispatch_command_verb`, which wraps `dispatch_fixture_command` with an App-owner `CommandAddress`.
- `long_text_answers_render_paged_scenes_for_exact_fill_windows` decodes the `TextEditorScene` pack and checks `settings_json`. The edit action is inside the scene bytes now, so it is no longer visible as plain JSON text.
- The history-edit acceptance fixture root is `../../..`. The mutation fixtures live under the subset root, not the editor directory.

### Remaining failures (4): framework history replay never settles
- `quick::history_edits_end_to_end`
- `quick::conflict_history_edits_end_to_end`
- `field_transaction_tests::a_history_edit_contradicting_a_downstream_field_reports_it_fatal_and_blocks`
- `field_transaction_tests::a_history_edit_of_a_scrubbed_value_replays_downstream_and_overwrites`

All four stall in `Replaying`. The field tests report "the history edit never settled: Some(Replaying)". The acceptance driver reports "advancing typed operation publication with history Some(Replaying)". Document load, apply and undo pass, so this is not forms wiring. It is likely the framework time-travel replay or the recovery-loan fault already recorded for layout (see `layout-test-status.md`, group 1). Not hacked around in the tests.

## Forms history edits: replay stall fixed (`semio-s-artifact-forms-forms-forms`)

`cargo test -p semio-s-artifact-forms-forms-forms --lib`: 88 passed, 0 failed (was 84 passed, 4 failed). The four former failures, `history_edits_end_to_end`, `conflict_history_edits_end_to_end` and the two `field-transactions` history tests, now pass (6 of 6 under the `history_edit` filter).

Two independent causes, both in forms. The framework replay driver was not at fault.

1. **Test pump never took the history receipt** (`field-transactions` tests). One driver turn left a `command_receipt`, and `advance_typed_operation_publication` returns early while a receipt is held. `pump_time_travel` never took it, so the driver was never invoked again and the stage stayed `Replaying`. A temporary trace showed the extension hook running once and then not at all, and `step_replay` never being reached. The pump now takes `take_history_command_receipt`, renews the fixture turn and retains the original ownership receipts, as the raster fill-tool pump does.
2. **Wrong persisted operation wire** (all four). Replay refused with `operation output payload extent exhausted`. Forms declared `artifact_persisted_binary_operation!(FormMutation)`, whose original encoding source is the canonical tree, but its persisted operations are exactly `OpBinary::encode_op` bytes. Replacement comparison re-encoded more bytes than the persisted wire held (82 against 70). Any `operation_wire` set in `FormsPlayApp::build_document_store_owners` is overwritten by `persisted_document_store_owners` from the vocabulary's `ArtifactPersistedOperation`, so the override had no effect. The declaration is now `artifact_persisted_encoded_binary_operation!(FormMutation)`, and the `operation_wire` override is removed. `FormsPlayApp` installs `ColdMutationApplyFactory` as the shared semantic producer, as layout does.

Other: `FRAMEWORK_FAULT_NOTICE_LABELS` length 112 to 113 (another agent's added row had broken the kernel-history build). No framework replay code changed, so the layout history tests were not rerun. My temporary trace prints were removed.

Files: `✏️editor/🧪️tests/🧪️field-transactions/🦀️.rs`, `🚪️io/💾️binary/🧬️mutations/🦀️.rs`, `✏️editor/🕹️play-app/🦀️.rs` (all under the forms subset), `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs`.
