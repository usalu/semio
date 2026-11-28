# FEM example naming: one declaration for the combobox and the palette

## Defect
The same bundled examples had two names and two option sets.
- Artifact panel combobox (3D): `No example, Demo, Concrete Forest, House`. The rows are the host's own `No example` row plus the plugin's registered `ExampleSource`s (`root 🦀️.rs examples()`).
- Palette action `setActiveExample` (3D): `Concrete Forest, Default, House`, with `demo` hand-labelled `Default` / `Standard`, hand-ordered, no empty option. In 2D: only `Demo`, no empty option.

## Single source of identity and labels
`examples::sources()` in each artifact's io crate (`🚪️io/📦️packages/🦀️rust/🦀️.rs`, `pub mod examples`) is the one ordered declaration: `demo, concrete-forest, house` in 3D, `demo` in 2D. Ids and the localized (EN first, DE second, no default language) labels live in each example leaf (`📚️examples/*/🦀️.rs`): `Demo/Demo`, `Concrete Forest/Betonwald`, `House/Haus`. The canonical name of `demo` is `Demo` everywhere.

| Surface | Before | After |
|---|---|---|
| Host registry / combobox rows | root `examples()` listed the leaves by hand | `examples::sources()` |
| Palette `setActiveExample.exampleId` options | hand-written options per manifest | `semio_s_fem_app_surface::set_active_example_arg(&examples::sources(), default_id)` |
| Empty option | combobox only (host i18n `ui.common.noExample`) | `semio_s_fem_app_surface::EMPTY_EXAMPLE_ID` + `no_example_label()` ("No example" / "Kein Beispiel") as first palette option in 2D and 3D |

The command handlers already treat any unknown id, including `""`, as the empty document, so the new empty option works without a handler change.

Defaults are unchanged: 3D `concrete-forest` (the boot example), 2D `demo`.

## Files
- `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🦀️.rs`: `EMPTY_EXAMPLE_ID`, `no_example_label`, `example_options`, `set_active_example_arg`.
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{🧊️3d,◻️2d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/📦️packages/🦀️rust/🦀️.rs`: `examples::sources()`.
- `.../🌐️any/🦀️.rs` (both): `examples()` uses `sources()`.
- 3D `✏️editor/📋️manifest/🦀️.rs`, 2D `✏️editor/🚀️ui-helpers-and-app-assembly/🦀️.rs`: the hand-written select replaced by `set_active_example_arg`.
- Law (both apps) `✏️editor/🧪️tests/🔬️unit/🦀️.rs`: `set_active_example_options_equal_the_combobox_options`. It asserts the declared options (id, EN, DE, order, default) equal the language-agnostic vector `✏️editor/🧪️tests/🧫️fixtures/📚️example-options/🔣️.json` and equal `[empty] + examples::sources()` (the combobox source).
- Harness: `matrix-v3/checks-model.mjs` `act.setActiveExample` now restores `Demo` (was `Default`) in 3D and lists the rows `No example, Demo, Concrete Forest, House` (2D `No example, Demo`).

## Notes
- The host combobox's `No example` label is the UI i18n key `ui.common.noExample` (EN "No example", DE "Kein Beispiel"); the plugin's `no_example_label()` carries the same two strings. They are two declarations of one label across languages; unifying them needs a host change and was left out.
- Rust changes ship with the coordinator's next wasm publish; until then the browser still shows `Default` in the palette.

## Verification
Native, `-j 3`, `cargo test -p <editor crate> --test editor_app -- set_active_example_options_equal`: 3D passes (1 passed, 111 filtered), 2D passes (1 passed, 126 filtered). Scripts: `fem-example-naming-run.sh`, `fem-example-naming-loop.sh` (retry loop for peers' in-flight breakage), `fem-example-naming-as-run.sh`.
- The extra unit law in `semio-s-fem-app-surface` (`example_options_offer_the_empty_example_then_every_registered_example`) was added but not run: that workspace's fresh build overflows the Windows command line (`os error 206`). It runs on any build where that crate is already warm.
- Fresh editor builds overflow the 32 K command line (`-L dependency=` once per crate) with `C:\t\ex2`; the shorter `C:\x` (target and build dir the same) avoided it.
- One drive-by fix that blocked the build: 3D `🧵️session/💼️mounted-state/🦀️.rs` `terminal_placeholder` lacked the new `supersede_epoch` field (a peer's half-finished twin of the 2D change, broken for over an hour). Now `supersede_epoch: self.supersede_epoch`.

## Not done
- Deleting `C:\x`, `C:\xtmp`, `C:\t\ex`, `C:\t\ex2`, `C:\t\exb`, `C:\t\extmp`: the harness safety check refused every `rm -rf` on them. Remove them by hand.
- The harness check `act.setActiveExample` was edited but not re-run, since it needs the rebuilt wasm.
