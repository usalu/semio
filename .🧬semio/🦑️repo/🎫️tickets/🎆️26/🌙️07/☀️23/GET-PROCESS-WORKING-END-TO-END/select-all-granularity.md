# Select All on a flat domain, Set Granularity refusal

## Root cause (Select All)
Domain `geometry` is `hierarchy: flat`. `resolve_domain_topology` returns an empty topology for Flat, and the `SelectAll` arm (render/interaction `🦀️.rs`) selects nodes of that topology, so it selected nothing. Additionally the domain only declared mode `single`, which `validate_state` clamps to one id.

## Fix
- Framework (`🧰️framework/.../🖼️render/📥️staging/🧭️interaction/🦀️.rs`): new `resolve_domain_universe`; for a Flat domain it reads the app's own `interaction_topology` entry (parentless entities). `SelectAll` uses it; and uses `Multiple` mode whenever the domain offers it. `build_full_interaction_topology` still omits Flat domains, so enumerating entities never prunes picks (face ids stay).
- Process 3D editor: `interaction_topology` enumerates stock, steps, `machine:{id}` at granularity `object` (`✏️editor/🪟️editor-impl/🦀️.rs`); geometry domain modes are now `[single, multiple]` in `🧰️kit/🦀️.rs` and in `🌎️hub/.../🏭️process/🧩️component/🔣️.json`. Descriptors/hub wasm need regeneration by the coordinator.
- Build blocker: `semio-s-artifact-stdio-txt-tests` hit "queries overflow the depth limit" (async `handle_action` layout); added `#![recursion_limit = "256"]` to its crate root, as three sibling stdio crates already do.

## Task 2 (Set Granularity)
Already refused: `interaction.granularity-undeclared` with EN+DE notice (kernel notice labels + fixture). Existing laws: `an_undeclared_interaction_value_is_refused_with_a_localized_notice_naming_it`, `set_selection_mode_and_set_interaction_granularity_persist_immediately` (bogus granularity rejected). No change needed.

## Laws added
- `select_all_on_a_flat_domain_selects_every_enumerated_entity` (semio-plugin-tests-09-2, with `flat_interaction_app_under_test` fixture).
- `the_flat_geometry_domain_enumerates_the_stock_steps_and_machines_for_select_all` (process3d editor lib).

## Evidence (exit status)
- semio-plugin-tests-09-2 `select_all granularity`: exit 0, 4 passed (incl. new flat law).
- semio-framework-kernel-history `framework_notices` (own workspace): exit 0, 4 passed.
- process3d-editor `--lib flat_geometry`: exit 0, 1 passed.
- Browser scenario B1 (Select All) reported passing by the coordinator.

## Changed files
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs
- ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/{🧰️kit/🦀️.rs, 🪟️editor-impl/🦀️.rs, 🧪️tests/🔬️unit/📋️manifest-and-io/🦀️.rs}
- 🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json
- 🧰️framework/.../🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/👥️interaction-presence-and-child-fixtures/🦀️.rs
- 🧰️framework/.../🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/{🦀️.rs, 🎚️selection-modes-verbs-and-hover/🦀️.rs}
- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs
- Script: select-all-run.sh
