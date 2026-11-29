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
