# PDF 1.7 command migration: test and acceptance follow-up

Rule (ticket 26/11/29/ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE): an action affects the current window, a command affects the whole artifact. The PDF 1.7 editor's document edit verbs (`edit_command_definitions`), the 3 PNG verbs and native-save export are commands with unchanged ids. Surfaces resolve those ids as commands; a UI-action dispatch is refused ("UI dispatch rejected unknown action key").

## Native tests

How a registered test dispatches a declared command: `semio_plugin::artifact_app_laws::dispatch_fixture_command(app, &CommandAddress { owner: CommandOwnerAddress::App { plugin_id, app_id }, command_id }, args, None, meta, identity, cx, close)`. `app_id` must equal the app's instance id (`s.stdio.pdf@1.7/*#editor`); the migrated sourcing, procedural and cad tests do the same.

Change in `✏️editor/🧪️tests/🔬️unit/` (shared by the `include!` of `🧰️harness.rs`):
- `🧰️harness.rs`: new helper `dispatch_pdf_command` (same signature as `dispatch_fixture_action` plus the fixed PDF 1.7 editor address). `edit_instance_pdf` (so `edit_open_pdf` and every real-world round trip) and `shell_action` (runtime-hosted `insert-image` and `insert-rectangle`) go through it.
- `📝️registered-edit/🦀️.rs`: the `set-page`, `insert-rectangle`, `set-font`, `set-font-size`, `insert-text` and macro-driven authoring steps, and the stale-page `insert-text` refusal test.
- `🔓️open-route/🦀️.rs`: the fixture-driven edit and the title/insert-text edit pair.

Left as actions on purpose: `undo`, `redo`, `noteShellCommand` (framework reserved, via `settle_history_verb`, `settle_reserved_action_as`).

Searched the other PDF test crates (page-editor-tests, page-editor-authoring-tests, native-save-original-tests, pdf14 tests, kits `🧰️kit/🧾️pdf17` and `🧾️pdf14`, viewer tests) for `dispatch_fixture_action`, `handle_action`, `settle_reserved_action_as` and `shell_action`: none dispatches a migrated verb as an action. The `store.dispatch(` hits are typed mutations, not UI actions.

## Acceptance harness (this folder)

- `acceptance-coverage.mjs`: new `verbRoster(app)` = actions, commands, window-kind actions and every mode's commands, deduplicated and sorted. `auditInventory(verbs, features)` audits it. `acceptance.ts` `inventoryAt` uses `verbRoster`.
- `acceptance-coverage.test.mjs`: new test where command-only verbs are neither missing nor stale. Run: 8 pass, 0 fail.
- `sweep-views-history.ts` `pdfHistorySelectionSchemas`: the schema roster now includes app commands and mode commands, and the object verbs (`set-text`, `move`, `delete`, `set-annotation`) are searched in actions and commands (they moved to commands, so the old check would have counted 0).
- `acceptance.ts` also lists `pdf17-open-route-tests`, `pdf17-registered-edit-tests` and `native-save-original-tests` in the Rust gates (already in the working tree).
## Browser sweeps (surface follows the declaration)

Commands render as rows `command.<owner key>.<verb>` in the footer Command panel's category tabs (`framework.category.command`, `command.category.<category>`); their argument form is `command.<key>.arg.<arg>` and the execute button `command-<key>-execute` (shell renderer `🎛️command-registry`). Actions stay at `[data-slot="window-action-pane"] [id="action.<id>"]` with `action.<camel>.arg.<key>.input` and `action.<camel>.execute`.

`journey-kit.ts` (every sweep goes through it; real clicks and keyboard only, no JS dispatch):
- `session().isCommand(id)` reads the descriptor the pane serves (`/🔌️plugin-modules/📘️stdio-pdf/🔣️.json`, app `s.stdio.pdf@1.7/*#editor`) once and answers whether `id` is an app or mode command.
- `press(id)` presses the footer command row (`clickCommandRow`, which opens the category tab) for a command, the window Actions pane row for an action.
- `field(id, key)`, `submit(id)`, `executeSelector(id)` resolve the argument input and execute button on the right surface. `act` and `insertText` are built on them; `open` presses `openArtifactFile` through `press` while waiting for the file chooser.
- `clickCommandRow` is re-exported.

Callers switched: `pdf-pane-journey.ts` (`setSnapshotValue` form), `sweep-views-history.ts` (`fillAndRun`, palette Insert Page form, the Save-unavailable hint now read from the command row's `aria-disabled` `aria-description`, the argument dump keeps `command.` ids), `sweep-annotations.ts` (refusal reason via `executeSelector`), `sweep-document.ts` (the hidden `exportMediaFile` check also rejects a command row). `sweep-content.ts` and `protected-open.ts` already call only `pane.press`/`pane.act`. `paste`, `copy`, `cut`, `undo`, `redo`, history verbs, view and selection verbs remain actions and keep the pane selectors.

Typecheck of `journey-kit.ts`, `pdf-pane-journey.ts`, `sweep-content.ts`, `sweep-document.ts`, `sweep-annotations.ts`, `sweep-views-history.ts`, `protected-open.ts`, `acceptance.ts`: passed. NOT run in a browser (the e2e acceptance run was in progress against the old selectors). Unverified guess: the footer command row key suffix equals the raw verb id (as `clickCommandRow` assumes) and `unavailable` rows carry `aria-description` on the inner span.

## Verification

Typecheck: `repo typecheck --no-importers acceptance.ts sweep-views-history.ts` passed. Cargo results below.

### Cargo (one `repo cargo` at a time)

- `pdf17-registered-edit-tests`: 31 passed, 1 failed. The three target tests (`registered_pdf_draft_publishes_once_refuses_stale_and_undoes_redoes`, `registered_pdf_png_picker_publishes_an_atomic_revision_guarded_image_edit`, `registered_pdf_page_edit_publishes_and_undoes_redoes`) pass. The failure is `registered_real_world_institution_diagram_opens_edits_saves_and_reopens_like_the_reference_readers`: the import did not settle within 1024 host turns after 185 intake turns (`🧰️harness.rs` real-world open, before any verb is dispatched); a turn-budget failure, not the dispatch. Not compared against a run without this change.
- The first compile failed with E0433 (`semio_framework` not a dependency of the test crates); `semio-framework` was added to the crates' Cargo.toml (by another agent) before the second run.
- `pdf17-open-route-tests` was split by another agent into `pdf17-media-in-tests`, `pdf17-save-route-tests` and `pdf17-natural-route-tests` mid-task. `save-route-tests`: 8 passed. `natural-route-tests`: 12 passed. `media-in-tests`: the shard edit tests that use `edit_instance_pdf` pass (`media_in_of_a_small_pdf_then_edit_and_save_appends_to_the_opened_file`, `media_in_then_archive_reload_then_edit_and_save_appends_to_the_opened_file`); `media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally` (6.3 MB) aborts the process ("cold pair ingress requires bounded terminal close before teardown", then a thread-local drop panic that hides the first failure). Two attempts to rerun it alone were cancelled by the memory warden (the `media-in` and old `open-route` test units peak at 4205 to 4245 MB over their 4096 MB link ceiling), so its first panic is unknown and its cause (dispatch vs size/turn budget) is unproven.
- NOT run: `page-editor-tests`, `page-editor-authoring-tests`, `native-save-original-tests`, pdf14 tests. They contain no action dispatch of a migrated verb (grep), so no change was made there.
