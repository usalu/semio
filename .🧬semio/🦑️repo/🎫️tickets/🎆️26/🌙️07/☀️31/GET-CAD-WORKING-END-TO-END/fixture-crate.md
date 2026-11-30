# Cad editor fixture crates (source done; compile in progress)

## Cause (read, not measured)
- `🧪️tests/🧰️support/🦀️.rs` (the old `mod context`) was `#[path]`-mounted into ALL FIVE editor test crates (commands, import, history, view, panes). Each mount instantiated, per crate: `VcsArtifactApp<EditorApp<CadPlayApp>, SemioMembers>`, every `artifact_app_laws` driver called on it, and the three framework law macros `history_edit_acceptance_law!`, `composed_reload_law!`, `composed_child_history_law!` (6 `#[test]`s, whose bodies are the biggest generics: `assert_history_edits_end_to_end`, `assert_history_conflicts_resolve`, `assert_documents_reload_identically`, `assert_child_history_edits_end_to_end`, `assert_closes_mid_reserved_commit`, `assert_input_schemas_resolve` over the whole app). So the heaviest sweep code was compiled five times; the former lib test binary had it once. The carve counted 118 tests by attribute and did not count these 6 (macro-generated), so five crates also ran the 6 sweeps five times.
- Every test body is also an `async fn` state machine over the concrete app futures (`dispatch_original_fixture_command`, `settle_history_verb`, ...), laid out in the test crate.
- Siblings (read only): fem 2d/3d use `new_app_with_registry_boxed` (boxed app) and four `[[test]]` targets, but still mount the history law macro in two of them; sourcing editor tests are a separate package with 9 small `[[test]]` targets. None erases the generic. bim/curation not studied further.

## Design
Four library crates (workspace members, `🧪️tests/🧰️fixture/*/📦️packages/🦀️rust`), dev-dependencies of `semio-s-artifact-cad-cad-editor`:

| Crate | Holds (each `#[inline(never)]`, futures boxed as `Pin<Box<dyn Future>>`) |
|---|---|
| `...-editor-fixture-dispatch` | the old support harness (`CadFixtureApp`, `new_app`, `settle`, `close`, `drive_*`, `every_command`, views, `pane_model`...) plus `dispatch_original_fixture_command`, `dispatch_fixture_action`, `dispatch_fixture_command`, `settle_framework_reserved_admission`, `new_registered_app`, `settle_store_constructor`, `close_registered_fixture_app`, `assert_declared_actions_bridge_to_commands`, `CadFixtureApp::snapshot` |
| `...-fixture-history` | the 6 law sweeps as plain fns, `settle_history_verb`, `assert_undo_redo_round_trip` (usize probe, `&dyn Fn`) |
| `...-fixture-media` | `load_document`, `load_document_measured`, `import_media`, `admit/settle_document_archive_load` |
| `...-fixture-view` | `render_registered_fixture_app`, `assert_pane_smoke_by_example` (snapshot probe) |

history, media, view depend on dispatch (shared `CadApp`/`Erased`). Test roots now mount a small `mod context { pub use ...fixture...::*; }` listing only the fixtures the suite needs; test call sites only lost the `semio_plugin::artifact_app_laws::` prefix (and `&` before two probe closures, `new_registered_app` once). The 6 law tests exist once, in the history suite, under the same names (`context::closes_mid_reserved_commit`, `context::quick::history_edits_end_to_end`, ...). The 118 counted tests keep names and bodies. Total is 124 with the 6 law tests; before the change they ran 5 times.

## Files
Created: `✏️editor/🧪️tests/🧰️fixture/{🎮️dispatch,⏪️history,📥️media,👁️view}/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`. Removed: `✏️editor/🧪️tests/🧰️support`. Edited: cad `Cargo.toml` (members, workspace dependencies), editor `Cargo.toml` (dev-dependencies), the five suite roots, the nine `🔬️unit` files and the transform tool test (prefix only). Cargo.lock is not hand-edited (cargo adds the four packages). Script: `fixture-chain.sh` (check, build, commands).

## Measured vs unmeasured
See the table below (filled by the runs).
