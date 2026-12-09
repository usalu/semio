# Composition laws tests (semio-s-composition-laws)

## Files changed (all under `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`)
- `📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs`: five `render(...)` callers moved to the current 11-argument signature (`&|_| None` export_meshes, `source_revision: None`, `&|_| true` is_hovered).
- `🎭️modes/🧬️generate/🪟️windows/📝️form/🧪️tests/🔬️unit/🦀️.rs`: `field_index` initializer and `definition` ambiguity were already fixed by another lane.
- `🧪️tests/🔬️unit/🚪️archive-and-brep-laws/🦀️.rs`: fixed by the earlier Rust lane (5-arg `begin_document_archive_load`, `SharedUtf8` compare, `WidgetInputValue::of_neural_value`).

## Results
- `repo cargo ... test -p semio-s-composition-laws --no-run` (log `🗑️generated/comp-test9.log`): exit 0, no errors; it joined an identical running build.
- Full test run (`🗑️generated/comp-run1.log`, exit marker `comp-run1.exit`): queued behind other compiles, then the `repo` tool itself broke from a concurrent edit by another lane: `SyntaxError: Export named 'memorySafetyActiveV1' not found in module .../🏃️process/🏗️build/...`. Test results are not yet known.
- Stopped the coordinator's `🐚️run-comp-test.sh` wrapper (it was only waiting) to avoid two compiles.

## 2026-12-08 Test-side drift fixes for `semio-s-composition-laws`

Files changed (all under `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/`):
- `🖼️generation2d-example-export/🦀️.rs` (`infos.get().get(kind)` / `.get().contains_key`)
- `🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️fold-contract/🦀️.rs` (same, plus `SetSnapshot` now from `semio_s_artifact_procedural_3d_editor_commands`)
- `.../🧪️tests/🎚️slider-values/🦀️.rs` (`preview_payload_bounds` replaced by `payload.bounds` / new `fit_bounds` reading the scene fit lane)
- `.../🧪️tests/🔬️tick-addressing/🦀️.rs` (`context::pending_effects`)
- `.../🧪️tests/🔬️unit/🚪️archive-and-brep-laws/🦀️.rs` (E0716 `trimesh` binding)
- `.../🧪️tests/🔬️unit/🕹️command-surface/🦀️.rs` (`field_index: None`)
- `.../🧪️tests/🔬️unit/🪟️window-and-menu-laws/🦀️.rs` (`graph_selection_domains()` takes no args; ids use `n:`/`e:` prefixes)
- `.../🎮️commands/↔️translate-selection/🧪️tests/🔬️unit/🦀️.rs` (`&mut app.0`, `committed(&app)`)
- `.../🎮️commands/🔪️knife-mesh-selection/🧪️tests/🔬️unit/🦀️.rs` (probe takes `&Generation3dApp`, double unwrap of `evaluate`)
- `.../🎯️selection/🧪️tests/🔬️unit/🦀️.rs` (grant arg, `cold_effect` baseline capture, `GraphEditor::new`, `channel()`, `edits_components` path)
- `🎬️sequence-runtime/🦀️.rs`, `🎬️sequence-runtime/🪟️windows/🦀️.rs` (`meta` path, `Arc` view state, `restore_fixture_window_config`, 3-arg `addressed`)

Verification: NOT completed. Runs comp-run5..15 all ended exit 2 before compiling anything (repo graph service killed/timeouts, repo builtin-import coverage internal error, and peer-removed Cargo manifests such as `✏️s/🔌️plugins/🗄️stdio/.../🦀️rust/Cargo.toml`). Pass/fail counts: unavailable. Every error in comp-run4.1 was addressed by reading current production APIs, but the edits are uncompiled; rerun when the repo tooling is stable.
