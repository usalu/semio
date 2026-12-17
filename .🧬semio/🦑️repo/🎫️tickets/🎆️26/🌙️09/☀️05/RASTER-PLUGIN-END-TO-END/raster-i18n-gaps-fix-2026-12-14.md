# Raster i18n Gaps Fix (2026-12-14)

## Cause

1. Tree root header "ARTIFACT": the raster layer tree (`✏️editor/📌️panels/🗿️artifact/🦀️.rs`, `render`) stamped the section label from the raw English constant `FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL`. The panel button is a `LocalizedLabel::native(.., "Dokument")` resolved by the shell, so only the button translated.
2. Command-group tab "Artifact": the os built-in commands `open-artifact-with-viewer/editor` use category `artifact`. `commandCategoryLabel` (`💻️os/.../🎛️command-registry/🟦️.tsx`) only mapped the ids that have a `ui.settings.tab.*` key (general, app, layout, ...). Every other id fell through to the title-case fallback, which yields the raw English "Artifact" in every locale.
3. "Imported Image": hardcoded in `RasterCandidateBuilder::step` (import-ingress crate) for the chooser and `image:in` routes; "Pasted Image" is hardcoded in the paste job. The retained work had no locale.
4. APNG refusal: already accessible and localized (no change needed).
   - Fault `raster.import.animated-png` has en and de notices in `raster_fault_notices` (tested by `animated.json`).
   - `Fault::new` severity is Error, and `TransientNotice` renders errors and warnings as `role="alert"` with `aria-live="assertive"` (info as `role="status"`, polite), and `data-notice-code`.

## Fix

- Raster `RasterPlayLabels` gains `artifact` (en "Artifact", de "Dokument", also for reuse terminology); the tree section uses it.
- `commandCategoryLabel` gains `CHROME_PANEL_COMMAND_CATEGORIES = {"artifact"}` resolving through `ui.panel.artifact`, the same key as the panel button.
- New `RasterImportLabels` (`imported_image` "Importiertes Bild", `pasted_image` "Eingefügtes Bild") plus `import_labels(axes)` in `✏️editor/🎞️reserved-import/🦀️.rs`. Same mechanism as flatten-layers:
  - chooser path (`importPngFile`): `input.context.view_state` resolved with `resolve_labels`;
  - `image:in` and paste routes: `request.ui_axes`; absent axes fall back to the first declared locale (en).
- `decode_step`/`advance_candidate` now take the layer name; `RasterCandidateBuilder::step` (hardcoded English) removed, the ingress test uses `step_layer`.
- Demo layers "Backdrop" and "Brighten" untouched (document data).

## Tests

- TS (passed): `🧪️tests/🏭️registry-utilities/🟦️.ts` new `commandCategoryLabel` test (en "Artifact", de "Dokument", equals panel key; open-set title case) passes; the file's other 52 tests pass except the pre-existing unrelated `worldGumballStep ... live protocol` failure.
- TS (passed, 3 tests): new `🏛️ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx`: APNG refusal text en/de is `role=alert`, assertive, carries the code, close button named with the text; info stays `status`/polite.
- Rust (added, NOT run): `tree_root_header_is_localized_like_the_panel_button` (panels unit tests) and `created_layer_names_are_localized_when_the_layer_is_created` (reserved-import `layer_name_laws`).
  - Could not compile: `repo cargo` refused to start, host volume has 2.8 GiB free, gate is 8.0 GiB. I did not run `repo cache gc` because it reclaims shared caches other agents use.
  - Rerun once space is free: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-raster-raster-editor-panels tree_root_header` and `-p semio-s-artifact-raster-raster-editor created_layer_names`.
- Runner note: `repo test-file` currently fails on an unloadable cad Vitest config (`@semio-tech/s-spatial-kernel-semio-session`), and plain `bun test` lacks a DOM. I ran with `repo tools exec bun -- test --preload <jsdom preload> <file>`; the preload is `🗑️generated/jsdom-preload.ts`.

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏭️registry-utilities/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx` (new)
- Raster editor (`✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`): `🗣️terminology/🦀️.rs`, `📌️panels/🗿️artifact/🦀️.rs`, `📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`, `🎞️reserved-import/🦀️.rs`, `🎞️reserved-import/📂️file/🦀️.rs`, `🎞️reserved-import/🪜️base64/🦀️.rs`, `📋️clipboard/📌️paste/🦀️.rs`

## Not done

- Other plugins (wfc, trinity, remodel, stdio) have the same raw `FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL`/"Artifact" tree-section pattern; not touched.
- Browser re-check on the hot-reloaded dev server was not done; Rust changes need a rebuild by the owner of the dev server.
