# Viewer fixes: row selection and Copy to Paste (2026-11-28)

Scope: the two viewer product bugs listed under "Open" in `coverage-history-2026-11-28.md`.

## Findings
1. Row click logs `dropped action "selectRow" ... framework.window.table`.
   - Cause: the pool is a plain `TableWindowKit` table with no interaction domain. The renderer table dispatches `interactionSelect` when the table scene carries a `domainId` and the plugin-private `selectRow` otherwise. The viewer app declared no interaction, so no window kind declared `selectRow`.
   - Decision: no `selectRow` action was declared. A declared `selectRow` has no handler in a viewer (`command_from_action` refuses it with `app.command.unsupported`), so it would only trade one logged fault for another. It also contradicts the existing kit law "read-only kit declares no actions" (`kind_ids_..._match_definition` in `🔬️app-window-kits`). The framework verb `interactionSelect` is the one real selection path; the app manifest injects it for every window kind scoped to a declared interaction domain.
2. Viewer to editor switch fails with `UnsupportedOwner: registered reserved viewer route lacks its original producer`.
   - The route is the framework `ViewerApp<V>::build_reserved_tool_job`; only `copy` was routed (by `ViewerClipboardWork`, added by the surfaces owner) and it completed with the empty emission. Every other reserved route of a viewer is refused by design (a viewer never imports).
   - The role switch itself does not call a reserved viewer route. With the current build, switching viewer, editor, viewer, editor with no copy raises no fault (`probe-viewer-switch.ts`: windows flip each time, `FAULTS []`). The fault was the viewer `copy` of an unrouted build surfacing around the switch, not a switch defect.
   - The real remaining gap was that viewer Copy had nothing to copy, so it could not be pasted in the editor. That is fixed below.

## Changes
Framework (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`):
- `🪟️window-kits/📊️table/🦀️.rs`: `TableWindowKit::selectable_window_kind(interaction_id)` (window kind scoped to the app's interaction domain, no window-private actions) and `TableWindowKit::render_selectable(view, row_ids, selected_ids, domain_id, granularity_id, locale)` (caller-chosen stable row ids, selected rows painted, picks bound to the domain).
- `📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs`: `ArtifactViewer::clipboard_media_type()` and `ArtifactViewer::copy_fragment(doc, cfg, interaction)` (read-only; defaults: none / empty selection).
- `📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs`: `ViewerApp<V>` forwards both hooks to the `ArtifactApp` clipboard methods.
- `📜️declaration/📋️clipboard/🦀️.rs`: `ViewerClipboardWork` now authors `Effect::ClipboardWrite` from the viewer's `copy_fragment` (a viewer without a media type still completes with the empty emission). It never emits a document mutation.
- Unit test: `selectable_table_kit_scopes_its_window_kind_to_the_domain_and_binds_picks_to_it` in `🧪️tests/🔬️app-window-kits/🦀️.rs`.

Sourcing (`✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/`):
- `🧬️schema/🧾️domain/📋️clipboard/🦀️.rs` (new): the clipboard packet (`SourcingClipboard`, `media_type`, `copy_fragment`) moved out of the editor so both surfaces share it.
- `🧬️schema/🧾️domain/🕹️selection/🦀️.rs` (new): `rows_topology`, shared likewise.
- `🧬️schema/🧾️domain/🦀️.rs`: `SOURCING_ROWS_DOMAIN`, `SOURCING_OBJECT_GRANULARITY` live here now; `✏️editor/🧱️editor-vocabulary/🦀️.rs`, `✏️editor/📋️clipboard/🦀️.rs` and `✏️editor/🕹️selection/🦀️.rs` re-export them (the editor keeps its paths).
- `👁️viewer/🦀️.rs`: declares the `rows` interaction, answers `interaction_topology`, paints the selection (`render_with_request_context`), copies the editor's packet (`clipboard_media_type`, `copy_fragment`, `source_app` `sourcing-curation-viewer`).
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🏊️pool/🦀️.rs`: the pool uses `selectable_window_kind` and `render_selectable` with the stock kind ids as row ids.
- Unit tests: pool `definition_scopes_the_table_to_the_rows_interaction_domain`, `render_binds_row_picks_to_the_rows_domain_and_paints_the_selected_kinds`; viewer `viewer_declares_the_rows_interaction_the_pool_selects_in_and_copies_the_editor_packet`; editor `a_viewer_copy_pastes_into_the_editor`.

Committed descriptor refreshed: `🌎️hub/🧩️compositions/🪵️sourcing/🧩️component/🛂️.descriptor.semio` and `🔣️.json` (the viewer now declares the `rows` interaction and the framework interaction verbs).

## Verification
Browser probe `probe-viewer-fixes.ts` (own server `serve-viewer-fixes.ts` on port 6091 with its own data and vite cache directories, 6081 untouched; it was stopped afterwards). Baseline on the old 6081 build in English: `dropped action "selectRow"` logged, editor count 0 to 0.

After the rebuild, English and German: viewer pool row picked (row painted selected), mod+c raises no fault, switch to the editor raises no fault, mod+v pastes, the curated count of "Steel IPE 200" / "Stahl IPE 200" goes 0 to 1. `probe-viewer-switch.ts` (viewer, editor, viewer, editor): no fault.

## Unit tests (native cargo, `viewer-fixes-cargo.sh`, `--test-threads=1`)
- `semio-s-artifact-sourcing-curation-operations --lib` (filters viewer, pool, clipboard, definition, render_): 7 passed, 0 failed (pool tests including both new ones).
- `semio-s-artifact-sourcing-curation-editor-tests --test editor_actions` (filters viewer, copy, paste, cut): 5 passed, 0 failed, including `a_viewer_copy_pastes_into_the_editor`.
- `semio-s-artifact-sourcing-curation-tests --lib` (filter viewer): 5 passed, 0 failed, including `viewer_declares_the_rows_interaction_...` and the surfaces owner's `viewer_copy_writes_the_selection_refuses_an_empty_one_and_never_mutates` (see below).
- Framework `selectable_table_kit_scopes_its_window_kind_to_the_domain_and_binds_picks_to_it` (`🧪️tests/🔬️app-window-kits/🦀️.rs`, mounted by `semio-plugin-tests-14`): written but not run. The suite did not compile before this ticket either: `Component` is not imported and `artifact_app_laws::built_carrier_text` does not exist at the existing table tests (lines 132 to 216 of that file), and mine copies their pattern. The same two kit functions are exercised and passing through the sourcing pool tests above (`selectable_window_kind` interactions, `render_selectable` scene `domainId`, granularity and selection). Fixing that suite belongs to whoever owns `tests-14`.

## Overlap with the surfaces owner
- The surfaces owner refactored `ViewerClipboardWork::emit` into the public `viewer_copy_emit` (re-exported as `semio_plugin::app::viewer_copy_emit`) and added `viewer_copy_writes_...` to `👁️viewer/🧪️tests/🔬️unit/🦀️.rs` while this ticket ran. That test did not compile (`semio_plugin::protocol` is a private crate; `Fault` has no `Display`), which blocked every run of the viewer test crate. I made the two minimal fixes in their test (`semio_os_kernel::InteractionState`/`DomainSelection`, `refused.message`); the assertions are theirs and unchanged.

## Process notes
- `rebuild-sourcing-retry.sh` ends by killing and restarting 6081 and running every journey. That conflicts with "never restart 6081 yourself", so `viewer-fixes-wasm.sh` runs only its build-and-stage half (`viewer-fixes-wasm-build.sh` is a `-j 2` copy of `native-wasm-build.sh`; `-j 4` made the host warden terminate the viewer-app and editor-app rustc units with SIGTERM, three times, while swap was at 3 of 4 GB). The staged module lives in the shared modules root, so a running 6081 serves the new wasm on its next module load; it was not restarted.
- The shared warm target dir `/Users/ueli/t/src-curation-b` was emptied by someone mid-run, so the native unit runs rebuilt it cold.
- The native logs of this ticket (`🗑️generated/vf-*.txt`) and the private target dirs and data dirs it created were deleted at the end.
- `repo cargo` check of `semio-plugin-decl-surface` did not finish (about 40 minutes queued, then terminated by the host warden for memory).
