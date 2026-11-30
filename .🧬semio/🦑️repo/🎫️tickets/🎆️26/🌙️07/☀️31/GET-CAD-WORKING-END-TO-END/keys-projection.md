# Interaction key collisions and projection labels

## 1. Key collisions (Haiku audit verified: both real)
- Scope: keys resolve per model definition (`resolveSpatialInteractionKeyForModelDefinition` over `listSpatialInteractionsForModelDefinition` = owned + typology-listed; first id in sort order wins). Both collisions sit inside one definition, so they were genuinely ambiguous.
  - `aec.building.structure.classic`: column, internal wall, external wall all `r`.
  - `spatial.shape`: `curve.circle` and `curve.construct` both `c`.
- Fix (JSON `key`): column `rc`, internal wall `ri`, external wall `re`; `curve.construct` `cc` (circle keeps `c`). `curve.arc` `r` is a different definition scope and unaffected.
- Law test (language-agnostic, stdlib-only): `.../✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/🔑️unique-keys/🐍️.py` checks all 60 interaction JSONs: per model definition (owned + typology-listed) no two share a key (case-insensitive), every key non-blank. Run: `python3 -I` -> 60 interactions, 9 definitions, 0 defects. Negative check on a scratch copy with the old keys reports the `c` collision (run: yes).
- Not done: a Rust/TS twin of the law; the Python oracle is the only runner.

## 2. Projection labels (all, en/de)
- Mechanism: `world3d_projection_measures(prefix, config, locale: semio_framework::Locale, action)` (not a bool; the match on `Locale` is exhaustive, so a third language fails to compile until its cells are added). All labels now localized: group labels (Projektion, Parallel, Orthografisch, Axonometrie, Schrägprojektion, Perspektive), orthographic views (Grundriss, Draufsicht, Untersicht, Vorderansicht, Rückansicht, Ansicht links/rechts), Isometrie/Dimetrie/Trimetrie, quadrants NO/NW/SO/SW, oblique Kabinett/Kavalier/Militär, 1-/2-/3-Punkt, Kurvilinear, axis (Vorne (Y), Seite (X), Unten (Z)), Fischauge/Panini, sliders Winkel, Winkel B, Tiefenmaßstab, Sichtfeld, Vertikale Verschiebung, Stärke.
- Callers (grep over the whole repo: only these): cad (4 windows; `window_measures(runtime, locale)` now receives `view_state.locale`, `is_de` derived for sun/dislocate; unused `cad_is_de_locale` import removed from the editor root), puzzle3d, puzzle5d, bim viewer world window (`labels.locale()`). No fem/other callers exist.
- Tests: `world3d-host-unit` gains `projection_labels_are_localised_in_english_and_german` and `every_projection_option_and_slider_label_is_localised_for_each_kind` (all seven kinds, every label differs en/de except Parallel, Panini, NW, SW, plus German spot checks); bim `the_chrome_is_localised` asserts `Projektion`. No fixtures contained English projection labels.
- Open: the separate TS r3f gizmo/template labels (`r3f/📐️projection/🏷️projection-templates`) are English too and not touched.

## Cargo checks
Env: `CARGO_BUILD_RUSTC` set to the nightly rustc (the repo `.cargo/config.toml` rustc shim `script.ts` is not executable here), target dir `/Users/ueli/t/cad-test-int`, `-j 2`, script `keys-projection-check.sh`, log `🗑️generated/keys-projection-check.log`. See result list below.

### Cargo results
- RUN, pass: `cargo check -p semio-plugin-window-kits` (framework world3d crate, lib) and `cargo check -p semio-plugin`; warnings only, none in the touched file.
- RUN, inconclusive: `cargo check -p semio-plugin-window-kits --tests` (compiles the included host-unit tests). The script ended but the log tail holds only warnings, no `Finished` and no `error`; treat as unverified. Tests were not executed.
- NOT RUN: cad-modes, cad-editor, puzzle-3d-editor-modes, puzzle-5d-puzzle5d, bim-model-viewer. The repo-root cargo reports these package ids as not in its workspace; their workspace root is not located yet. Caller edits are uncompiled.
- Next: find that workspace root, `cargo check -p` those five, then run the host-unit tests and the bim unit test.
- Env: `.cargo/config.toml` points `build.rustc` at a non-executable `script.ts`; overridden with `CARGO_BUILD_RUSTC=<nightly rustc>`.

## 3. Projection template labels in the React and wgpu shells (en/de)
- Cause: the Projection panel (React `WorldProjectionKindSwitch`, Display "Windows" tree, window titles) is built by TS `createWorldProjectionTemplates` and `worldProjectionModeLabel`/`OrientationLabel`/`SpecLabel` with English literals; the wgpu twin (`WORLD_PROJECTION_TEMPLATES`, `Label::data(template.label)`) froze the same English.
- TS: 23 keys `ui.projection.<id>` (parallel, orthographic, axonometric(+Isometric/Dimetric/Trimetric), oblique(+Cabinet/Cavalier/Military), perspective, onePoint/twoPoint/threePoint, curvilinear, viewPlan..viewRight, free) in the shell chrome en and de bundles plus the `UiTranslationSchema` type. `worldProjectionLabel(id)` (exported) reads the shell's own i18n port (`uiI18n`, the port `shellLabel` reads); no language is assumed, a port without one yields the key. `WorldProjectionKindSwitch` re-derives its tree when the language changes. Callers resolved at call time and thus covered: Display panel tree, template-drop window titles, World3dHost title.
- wgpu: template `label` became `label_key` (`projection.<id>`) with `label(is_de)` through `shell_chrome_string`; 15 en/de rows added to the shell vocab. `is_de` threaded through `world_projection_template_rows`, `world_projection_pane_rows`, `build_window_projection_ui`, `refresh_window_projection_document`, `toggle_window_pane_chip`, `select_world_projection_template`, `open_display_window`, `seed_new_window_projection` and their five call sites and three tests (callers pass `self.prefs.locale_id == "de"`).
- Shared oracle: `Shell/🧪️tests/🧫️fixtures/🎥️projection-labels/🔣️.json` (templates + orientations, en/de); read by the TS test and by the new Rust test `projection_template_labels_match_the_shared_fixture_in_both_languages` (`wgpu-window-pane-chrome`).
- Orbit-camera-view templates (`createOrbitCameraViewTemplates`) already take `language` and translate; content-hosts bundle is a English-locale bundle: no change needed. No other caller of the projection templates exists (grep).

### Verification
- RUN, pass: `repo test-file .../🛠️ShellHelpers/🧪️tests/🌐️projection-labels/🟦️.tsx` (3 pass, 73 expects): every template and orientation label en and de against the fixture, plus the `WorldProjectionKindSwitch` rendered to markup in de (no English label) and then en. DOM environment is not available to `repo test-file` in this area (plain bun), so the component test renders with `renderToStaticMarkup` instead of jsdom.
- Updated existing English-asserting tests to set `uiI18n.changeLanguage("en")`: template-labels-and-lod, gizmo-specs-and-view-templates (r3f), instance-title (ShellHelpers). NOT RUN: those three (the r3f ones run in the vitest registry, instance-title needs jsdom; `repo test-file` fails that file before and after on `document`).
- Browser (6020, TS live via vite, `browser-turn.sh` + `cad-journey-panels.ts de en`): in German the Projection pane showed every label in German (the journey's label check, which comes before its click, passed; verdict file `🗑️generated/journey/cad-journey-panels.json`); the step as a whole still FAILED on its later click because the Window Options overlay intercepts the pointer on "Isometrie" (overlap, not a label problem), and other steps of that journey fail on Catalogue/Inspection for reasons outside this task. The English run's verdicts are not in the json. Screenshot not viewed (tool hook timeout).
- NOT RUN: any cargo (hub rebuild needed for the wgpu changes; no narrow framework check done): the wgpu edits (docs, dock, windows, view-chrome, pointer, dispatch crates, tests, vocab) are uncompiled; type-check of the TS changes also not run.

### State at HOLD (memory)
- Typecheck RUN, pass: `repo typecheck` of the r3f module (29 files, 0 errors) and of `🖱️ui/🌐️i18n` (9 files, 0 errors). Earlier `cargo check` of `semio-plugin-window-kits` and `semio-plugin` passed (before the wgpu edits).
- No process of mine is running; nothing further started. Open: wgpu Rust edits uncompiled; r3f vitest registry tests and instance-title (jsdom) not run; browser check only the German label part.
