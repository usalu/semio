# 🏟️ Editor test arena audit, 2026-12-23

Nothing here is compiled or run. All changed files pass a rustfmt parse.

## What decides it

- The UI arena registry is process-wide. A test that builds UI nodes without its own admission passes only while another test thread happens to hold the arena, and fails otherwise. A pass in a parallel log (EN 1995 inspection) therefore proves nothing.
- The harness admits on its own: `render_registered_fixture_app*`, `observe_registered_fixture_app` (so `context::render`, `context::render_settled`, `render_in`), `assert_viewport_surface`, and the `render_text` helpers of the signature windows.
- A test needs its own admission when it calls a view function itself (and usually projects the node).
- Fix, as in EN 1995: `let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();` first in the test.
- Helpers reading "action" without "args": none found. The text hits are the `viewportAct` argument definition (EN 1992, EN 1998) and a list of offered action names (ISO 16757 geometry downloads).
- DIN V 18599 `*-draft.rs` test modules render nothing.
- Catalogue panel tests were left out: they already admit where they render.

## Editor test files

| Norm | File (under ✏️editor) | Needs own arena | Changed |
|---|---|---|---|
| ⚖️en1990 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: inspection_renders_with_locale |
| ⚖️en1990 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚖️en1990 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚖️en1990 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| ⚖️en1990 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚖️en1990 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚖️en1990 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| ⚡️din18599 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🧪️tests/📜️manifest | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🧪️tests/🖐️handcrafted | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🧪️tests/🛰️live | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🧪️tests/🧰️context | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| ⚡️din18599 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🌍️en1997 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🧪️tests/🖐️handcrafted | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌍️en1997 | 🧪️tests/🧰️context | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🌬️din16798 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 🧪️tests/🖐️handcrafted | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🌬️din16798 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏋️en1991 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🏋️en1991 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏋️en1991 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏋️en1991 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| 🏋️en1991 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | yes | no, already admits |
| 🏋️en1991 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏋️en1991 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/〰️crack/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/🎯️interaction/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/📐️section/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/🖐️signature/🧪️tests/🔬️unit | yes | no, already admits |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/🧮️strain/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_unknown_selected_check_id_renders_the_unavailable_row_not_the_first_check |
| 🏛️en1992 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏛️en1992 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏭️vdi3805 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🏭️vdi3805 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏭️vdi3805 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏭️vdi3805 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| 🏭️vdi3805 | 🧪️tests/🧩️nested | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏭️vdi3805 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🏭️vdi3805 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 📇️iso16757 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 📤️catalogue-download/🧪️tests | yes | yes: the_classes_window_offers_the_catalogue_download |
| 📇️iso16757 | 📤️geometry-downloads/🧪️tests | yes | yes: the_window_offers_each_supported_download_and_explains_the_others |
| 📇️iso16757 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 🧪️tests/🖐️handcrafted | yes | yes: the_read_only_surface_raises_no_document_command_and_keeps_every_window, the_symbolic_preview_is_a_second_diagram_of_the_same_object |
| 📇️iso16757 | 🧪️tests/🧩️nested | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 📇️iso16757 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/📉️buckling/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/🔩️connection/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/🖐️signature/🧪️tests/🔬️unit | yes | no, already admits |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🎭️modes/✏️edit/🪟️windows/🪪️profile/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🔩️en1993 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🔩️en1993 | 🧪️tests/🧰️context | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🔩️studs/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🖐️signature/🧪️tests/🔬️unit | yes | no, already admits |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🧩️composite/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🎭️modes/✏️edit/🪟️windows/🧱️slab/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🧩️en1994 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧩️en1994 | 🧪️tests/🧰️context | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🎯️evaluation-work/🧪️tests | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🧱️din4108 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🧪️tests/🖐️handcrafted | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🧱️din4108 | 🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | NO, pending: an_absent_selected_check_id_reports_the_unavailable_selection (EN 1996 run) |
| 🪨️en1996 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪨️en1996 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| 🪵️en1995 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | yes | no, already admits |
| 🪵️en1995 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪵️en1995 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪵️en1995 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🪵️en1995 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪵️en1995 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪵️en1995 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| 🪶️en1999 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪶️en1999 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪶️en1999 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪶️en1999 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | no, already admits |
| 🪶️en1999 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪶️en1999 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🪶️en1999 | 🧪️tests/🖐️handcrafted | yes | no, already admits |
| 🫨️en1998 | 🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 📌️panels/🔍️inspection/🧪️tests/🔬️unit | yes | yes: an_absent_selected_check_id_reports_the_unavailable_selection |
| 🫨️en1998 | 📌️panels/🗿️artifact/🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 🧪️tests/🔬️unit | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 🧪️tests/🖐️handcrafted | no, renders through the harness (context::render / render_in) or builds no UI node | no |
| 🫨️en1998 | 🧪️tests/🧰️context | no, renders through the harness (context::render / render_in) or builds no UI node | no |

## Shared norm app surface

| Where | File | Needs own arena | Changed |
|---|---|---|---|
| app-surface | 👁️viewer-surface/🧪️tests | yes | yes: shortcut_help_pages_the_complete_neutral_table_without_exceeding_fixed_lists |
| app-surface | 🖐️handcrafted-panels/🧪️tests | yes | yes: a_pick_row_carries_the_address_the_outliner_uses |
| app-surface | 🧪️tests/🔬️inspection | yes | yes: inspection_shares_the_detail_rows_of_the_window |
| app-surface | 🧪️tests/🔬️viewport-panels | yes | yes: the_keyboard_help_lists_every_shortcut_in_english_and_german |
| app-surface | 🧪️tests/🔬️unit | yes | yes: long_unicode_document_text_is_admitted_in_exact_utf8_chunks, render_inspection_reports_an_unavailable_selection_instead_of_the_first_check, catalogue_empty_tables_list_renders_examples_only, without_a_controller_every_marker_row_is_read_only |

## Proposal for the build pause: one shared place

The tree-taking helpers accept a tree that was already built, so they come too late to admit. Take the builder instead, in `🧪️artifact-app-instance-laws/🌳️fixture-tree-projection-and-scenes/🦀️.rs`:

```rust
/// 🏟️ Builds, observes and retires one fixture tree under its own arena admission.
pub fn observe_fixture_render<R>(build: impl FnOnce() -> semio_ui_runtime::ComponentTree, observe: impl FnOnce(&semio_ui_contract::BuiltNode) -> R) -> R {
    let _arena = super::FixtureUiArena::admit();
    observe_and_retire_fixture_tree(build(), observe)
}

/// 🌳️ The JSON projection of one fixture render, under its own arena admission.
pub fn project_fixture_render(build: impl FnOnce() -> semio_ui_runtime::ComponentTree) -> Result<String, &'static str> {
    let _arena = super::FixtureUiArena::admit();
    project_and_retire_fixture_tree(build())
}
```

Then make `project_and_retire_fixture_tree` and `observe_and_retire_fixture_tree` private and move every caller, all in one change. After that no test can get a projection without an arena. A test that only builds a node and drops it can still forget; each should project through these helpers. Not written as a diff and not applied: it changes framework API and every caller.

## Proposal for the build pause: stop editor tests waiting on each other (not applied)

Observed by the coordinator on EN 1996: the editor integration tests ran about 8 minutes one after another (7 threads waiting on the mutex, 1 working). Cause, from the source: `testkit::UiArenaFixture` takes a process-wide mutex (`SERIAL`) because there is one `UI_ARENA_REGISTRY` and one `UI_VALUE_HANDBACKS` per process.

| Way | Change | Check | Effect |
|---|---|---|---|
| A. Several processes | none in the framework: the test runner runs one test binary as N processes with disjoint test filters | unchanged; every process has its own arena | parallel up to N, costs memory per process |
| B. Shorter holds | the helpers above admit around build and projection only, not around document setup and evaluation | unchanged | gain unknown, the renders themselves stay serial; unmeasured |
| C. One arena per test thread (`testkit` only) | registry and handbacks become one owned pair chosen per thread; epochs come from one process-wide counter; a handle also names its arena | unadmitted tests fail every time instead of passing by luck, but only if a release or borrow from a foreign thread is refused loudly; norm tests no longer exercise the one shared arena that production has | full parallelism |

Why C is not a small change: `UiCollectionHandle` carries slot, epoch and kind, and a dropped value records its release in the static handbacks (`♻️retirement/🦀️.rs`). With several arenas and no arena identity, a value dropped on another thread would release a slot of the wrong arena. The framework's own arena laws have to keep running against the single shared registry.

**Recommendation:** A now (no weakening, no framework change), measured on EN 1996; C only if A is not enough, and then as its own framework change with a law that a foreign-thread release is refused. B comes free with the helpers. Saving per norm is bounded by the 8 minutes seen for EN 1996; nothing was measured for the other 14.

## Smaller change for the same goal, written as a patch: `ui-arena-owner-check.patch` (not applied, not compiled)

The helpers proposed above need 620 call sites in 373 files rewritten by hand (141 pass a variable, 388 another expression), with no build to check them. The patch reaches the goal "no test passes by luck" without touching a call site: in `testkit` builds the registry refuses a borrow from a thread that does not own the running `UiArenaFixture`, with the same error as no registration. A test without admission then fails every time.

- 4 files: fixture, registration, testkit export, and the two retirement laws that start a holder thread (they call `join_ui_arena()`). Production builds are unchanged.
- It does not admit for anyone: a test still has to admit, and it does not remove the waiting described below.
- Risk, not verifiable without a build: a test anywhere whose own helper threads borrow the value arena is refused now and needs `join_ui_arena()`; tests that pass only by luck today turn red.
- Like the helper proposal it changes a crate under all norms, so it belongs in group B.

## Owner check: the coordinator's conditions (23 December)

Accepted for group B; the helper change is dropped.

1. **Message and helper threads.** In `testkit` builds the refusal names `FixtureUiArena::admit()`, `UiArenaFixture::new()` and `join_ui_arena()`. Two tests in the fixture module: a thread without a scope is refused with those three names while another holds the arena; a helper thread that joins borrows it. Not compiled.
2. **Testkit only.** Every added line sits in the `test_arena` module or behind `#[cfg(any(test,feature="testkit"))]`; other builds keep the old message and code path. Proof over 5,520 manifests (`ui-arena-testkit-gate.ts`, run with bun from the repo root): of 185 packages that build a binary or component, none reaches `semio-ui-contract-values[testkit]` without dev-dependencies. Controls: `semio-plugin[artifact-app-testing]` and the norm app surface's `compliance-testing` do reach it, so the trace can find it. Not covered: a build that switches such a testing feature on by hand.
3. **Other plugins.** `editor-arena-other-plugins-2026-12-23.md`; the plain one-line cases are `ui-arena-tests.patch`, the same step.
