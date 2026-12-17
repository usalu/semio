# I18n Raw Label Fix (2026-12-15)

Fixes the 11 findings of `i18n-raw-label-audit-2026-12-15.md`. Findings 8 and 10 were caller-checked and deliberately left unchanged (not user-visible). No cargo, `repo cargo`, `repo run` or `repo test-target` was run, per the resource constraint. Rust tests are written but pending. The TS tests were run.

## Shared mechanism (findings 1 to 4 and raster)

- `UiPanelLabels { artifact }` (en "Artifact", de "Dokument", both terminologies) plus `UiPanelLabels::artifact_section(locale) -> &'static str`, added to the framework locale crate next to `UiCommonLabels`: `🧰️framework/🔨️modules/🖱️ui/🌐️locale/🔠️common-labels/🦀️.rs`, exported from the crate root and re-exported as `semio_plugin::UiPanelLabels`.
- It is the Rust twin of the shell's `ui.panel.artifact` key (same two literals; both sides assert them).
- Every plugin tree root now stamps `semio_plugin::UiPanelLabels::artifact_section(labels.locale())`. The raster plugin's own `artifact` field was removed from `RasterPlayLabels`, so there is no duplicate.
- Test (pending cargo): `artifact_section_header_resolves_in_every_locale_and_terminology` in `🧰️framework/🔨️modules/🖱️ui/🌐️locale/🧪️tests/🦀️.rs`.
- Older per-plugin `artifact` label fields (writer, vcs, note, layout) are already localized and out of the audit. They were not touched and can migrate to the shared label later.

## Findings

All paths below are relative to `✏️s/🔌️plugins/<plugin>/🗿️artifacts/<artifact>/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

### 1. generation2d tree root (`🌀️procedural/.../🌀️generation2d`)

- Fix: `✏️editor/📌️panels/🗿️artifact/🦀️.rs` uses the shared label via `labels.locale()`.
- Test (pending cargo): `tree_root_header_is_localized_like_the_panel_button` in `✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`.
- Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-procedural-2d-editor-panels tree_root_header`. Confirm the crate name from the crate's manifest.

### 2. gismap tree root (`🌍️gis/.../🗺️gismap`)

- Fix: `✏️editor/📌️panels/🗿️artifact/🦀️.rs`.
- Test (pending cargo): `tree_root_header_is_localized_like_the_panel_button` in `✏️editor/📌️panels/🧪️tests/🔬️unit/🦀️.rs`, inside the `artifact` module.
- Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p <gis panels test crate> tree_root_header`.

### 3. forms tree root (`📋️forms/.../📋️forms`)

- Fix: `✏️editor/📌️panels/🗿️artifact/🦀️.rs`.
- Test (pending cargo): `tree_root_header_is_localized_like_the_panel_button` in `✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`.

### 4. drawing layer tree root (`🖍️draw/.../🖍️drawing`)

- Fix: `✏️editor/📌️panels/🗂️layers/🦀️.rs`.
- Test (pending cargo): `tree_root_header_is_localized_like_the_panel_button` in `✏️editor/📌️panels/🗂️layers/🧪️tests/🔬️unit/🦀️.rs`.

Command shape for 1 to 4: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p <panels crate of the plugin> tree_root_header`. Crate names follow the existing `semio-s-artifact-<plugin>-<artifact>-editor-panels` pattern (raster: `semio-s-artifact-raster-raster-editor-panels`). The coordinator should read the exact name from the manifest.

### Raster (reference, de-duplicated)

- `✏️editor/📌️panels/🗿️artifact/🦀️.rs` now uses the shared label, and `✏️editor/🗣️terminology/🦀️.rs` lost its `artifact` pair.
- The existing test `tree_root_header_is_localized_like_the_panel_button` is unchanged and still valid (pending cargo): `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-raster-raster-editor-panels tree_root_header`.

### 5. remodeling imported PNG stream name (`📸️remodel/.../📸️remodeling`)

- Cause: `scene_from_png_bytes` is called from the PNG `Deserializer`, which has no UI locale. The name cannot be resolved at creation.
- Fix:
  - `🚪️io/🦀️.rs` now leaves the stream unnamed (`name: String::new()`).
  - `RemodelingLabels` gains `unnamed_stream` (en "Unnamed stream", de "Unbenannter Stream") and `RemodelingLabels::stream_name(name)`, which falls back to it for an empty name.
  - Both stream-name display sites use it: `✏️editor/📌️panels/🗿️artifact/🦀️.rs` and `✏️editor/📌️panels/🗂️media/🦀️.rs`.
- Tests (pending cargo):
  - `png_import_leaves_the_stream_unnamed_for_the_panels_to_localize` in `🚪️io/🧪️tests/📷️png-bridge/🦀️.rs`.
  - `an_unnamed_stream_is_named_in_the_viewers_language` in the artifact panel tests.
  - `an_unnamed_stream_is_listed_in_the_viewers_language` in the media panel tests.

### 6. process3d imported stock label (`🏭️process/.../🧊️process3d`)

- Fix:
  - `import_process3d_model(name, data_url, stock_label: impl FnOnce(&str) -> String)` receives the format ("STEP", "OBJ", "STL", "GLB"). The four raw literals are gone.
  - `Process3dLabels::stock_imported_model` (en "Imported {format}", de "Importiertes {format}") with `Process3dLabels::imported_stock_label(format)`.
  - `process3d_labels_or_first_declared(Option<&ViewModel>)` falls back to the first declared locale (en).
  - The `importModelFile` command resolves the label from `ctx.view_state`.
  - The `geometry:in` port import has no view state, so it uses the first declared locale. This is the one residual English path.
  - All 13 test call sites were updated to pass a closure.
- Test (pending cargo): `imported_stock_label_is_named_in_the_callers_language` in `✏️editor/🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs`. It covers an OBJ import in en and de, all four formats, and the `None` fallback.

### 7. presentation imported drawing tile name (`🎞️animate/.../🎬️presentation`)

- Fix:
  - `animate_presentation_document_json_from_dwg(drawing, tile_name)` takes the tile name from its caller.
  - `AnimatePresentationLabels::imported_drawing` (en "Imported Drawing", de "Importierte Zeichnung").
  - The function has no non-test caller in the repo, so the label is ready for the first real caller.
- Tests (pending cargo):
  - The two existing `from_dwg_*` tests were updated (the name is asserted against the passed value).
  - `imported_drawing_tile_name_is_localized` in `✏️editor/🗣️terminology/🧪️tests/🔬️unit/🦀️.rs`.

### 8. raster `create_pixel_layer("Imported Image", ...)` in `raster_image_layer_and_asset`: left unchanged

- Caller check: whole-repo search finds the definition, its unit tests (`🚪️io/🧪️tests/🔬️unit/🦀️.rs`) and one oracle use inside a test (`✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs` line 137).
- No production caller exists. The live `image:in`, chooser and paste paths use `RasterImportLabels` (fixed 2026-12-14). The string is not user-visible.
- It is a stale duplicate and a candidate for deletion once its tests are retired. I did not delete it, per instruction.

### 9. space home default studio name (`🪐️space/.../🏠️home`)

- Cause: `command_from_action` has no view context.
- Fix:
  - `createStudio` without a name now parses to an empty name.
  - `create_studio::named_in(payload, view_state)` resolves it at the retained work step to `SHomeLabels::untitled_studio` (en "Untitled", de "Ohne Titel"). Without a host view it falls back to the first declared locale (en).
  - A given name is kept, and `mod+n` is covered.
- Test (pending cargo): `an_unnamed_studio_is_named_in_the_viewers_language` in `✏️editor/🎮️commands/🧪️tests/🔬️unit/🦀️.rs`, inside `mod create_studio`.

### 10. norm iso16757 `names("New Prop")` and others: left unchanged

- Caller check: all five `names(...)` uses are in `demo_mutation_cases()`, which is `#[cfg(test)]` (`🚪️io/📝️text/🧬️mutations/🦀️.rs`, line 267 marks it test-only). The helper is a local closure. The strings never reach a user.

### 11. OS command category title-case fallback (`🧰️framework/🛍️products/💻️os/.../🧑‍🎨engine`)

Revised after the coordinator's correction: an unlocalized category must not throw while rendering.

- Fix in `🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`:
  - `titleizeCommandCategory` is removed.
  - `localizedCommandCategoryLabel(category)` resolves in this order: `ui.panel.artifact`, the `ui.settings.tab.*` ids, the shared `ui.ribbon.parent.*` taxonomy (utilities, selection, history, actions, transform, transfer, sync, create), then the new `ui.commandCategory.*` keys. It returns `undefined` outside this vocabulary.
  - The new keys (en and de) cover document, host, runtime, users, play, generation, inference. They live in `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧭️shell-chrome/🟦️.ts`. The group is `commandCategory`, not `command`, because the configuration bundle owns a top-level `command` that would shadow it.
  - Render time: `commandCategoryLabel` never throws and never title-cases. An unlocalized category shows its raw key marked untranslated: "custom-group (untranslated)" in en, "custom-group (nicht übersetzt)" in de.
  - Registration time: `resolveCommands` calls `commandCategoryDiagnostics` for the plugin, app and active-mode commands. Each command with an unlocalized category yields one bilingual diagnostic. en: "Command X declares category "Y", which has no English or German label; it shows untranslated until the category is added to the shell vocabulary." de: the same sentence in German. The diagnostics go to a new last parameter `reportCategoryDiagnostic`, which defaults to `console.error`. The command stays registered.
- Tests (run, `registry-utilities` file):
  - the artifact group equals the panel button in en and de;
  - ribbon-taxonomy and plugin-declared categories resolve in German;
  - every declared category and every `buildOsCommands` category resolves in both locales;
  - an unlocalized category neither throws nor title-cases, and shows the marked raw key in each locale;
  - registration reports an unlocalized third-party category bilingually, and the command still resolves;
  - repo-wide: the test scans the non-test Rust sources under `✏️s` and `🧰️framework` for every `app_command`, `mutation_command`, `view_command`, `shell_command` and `bounded_catalog` declaration. It asserts that each literal category resolves to a localized label. A newly declared category without a key fails this test.
- Result: 57 pass, 1 fail. The one failure is the existing unrelated `worldGumballStep ... live protocol` test. Log: `🗑️generated/i18n-fix-ts-registry-utilities.log`. The scan takes about 12 s, so that test has a 120 s timeout.
- Limitation: a category passed as a non-literal expression cannot be scanned. Those show the marked raw key at render and are reported at registration.

## Pending Rust commands for the coordinator

All with `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p <crate> <filter>`:

- `semio-ui-locale` (confirm the crate name of `🧰️framework/🔨️modules/🖱️ui/🌐️locale`), filter `artifact_section_header`.
- The panels crates of generation2d, gismap, forms, drawing and raster, filter `tree_root_header`.
- The remodeling io crate, filter `png_import_leaves_the_stream_unnamed`. The remodeling panels test crate, filter `an_unnamed_stream`.
- The process3d editor test crate, filter `imported_stock_label_is_named`. It also needs a compile check of the 13 updated `import_process3d_model` call sites.
- The presentation io crate, filter `from_dwg`. The presentation editor test crate, filter `imported_drawing_tile_name`.
- The home commands test crate, filter `an_unnamed_studio`.
