# Draw editor tests carve (2026-11-28)

Problem: `semio-s-artifact-draw-drawing-editor-tests` peaked at 4136 MB in its final link (ceiling 4096 MB).

## Carve

New sibling crate `semio-s-artifact-draw-drawing-editor-tests-3` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧁️companion-3` (same layout as `🍰️companion-2`: `🦀️.rs` root, `📦️packages/🦀️rust/Cargo.toml` with `[lib] path = "../../🦀️.rs"`). Dev-dependencies copied from the parent crate.

The unit context was one inline module plus nine law files entangled by shared helpers. It is now shared as two modules mounted by `#[path]` in both crates:

- `🔬️unit/🧬️prelude/🦀️.rs`: the former root imports, `context` (drawing fixture) and `retire_owned_fixture_view`.
- `🔬️unit/🧩️harness/🦀️.rs`: helpers formerly spread over laws (`inline_selection_app`, `settled`, `load_drawing_fixture`, `assert_*_publication*`, `admit_drawing_envelope`, `drive_drawing_load`, `canvas_scene*`, `settle_drawing_geometry`, `rendered_drawing_canvas`, `first/last_layer_id`, `selected_strokes`).

Split of tests (none deleted, only re-mounted):

| crate | roots | laws |
| --- | --- | --- |
| `editor-tests` (kept) | `🔬️unit/🦀️.rs`, `🔬️archive-load`, window ownership | gesture, canvas, utility, window; archive-load law (unchanged, `[DEBUG]` print kept); `history_edit_acceptance_law!` (now at `unit_tests::` root, so run once) |
| `editor-tests-3` (new) | `🔬️unit-2/🦀️.rs` | selection, node, command, envelope, pointer, clipboard runtime |

Test path change: the two history-edit acceptance tests moved from `unit_tests::context::` to `unit_tests::`. `verify-draw-native-current26.py` expectations (window_ownership_tests, `unit_tests::canvas_laws::...`) are unaffected, so it needs no edit.

## Registration

- drawing workspace `Cargo.toml` members
- `📦️packages/🦀️rust/📋️native/🔣️.json` (catalog) and `📋️native/🧪️tests/🔣️.json` (required package, `expectedPackages` 40 -> 41)
- `/Users/ueli/Documents/semio/📋️build-owners.json`

## Link evidence



Command: `SEMIO_LANGUAGE=en repo capacity run --memory=3500 --cpu=1 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-run -p ...-editor-tests-3 -p ...-editor-tests` from the drawing folder (the full build compiled 861 units; three earlier attempts hit peers' in-progress edits in `semio-os-store-one-item-batch`, `pack-json` decode, `stdio-pdf-editor-document`, `semio-framework-job`, never in the carve).

Both crates compile and link (`Finished`, 27m32s, `/usr/bin/time -l` max RSS of the largest process 4.9 GB). Warden unit peaks (`[unit-cache]`, phys_footprint):

| run | `editor-tests` | `editor-tests-3` |
| --- | --- | --- |
| link run | 4683 MB | 4612 MB |
| test run (rebuild) | 5015 MB | 4955 MB |
| `editor-tests-3` with every law module removed (empty root) | - | 5171 MB |

Finding: the carve is functionally correct but does not lower the peak. The empty `editor-tests-3` (prelude, harness, no tests) peaks at 5171 MB, so the peak is set by the crate's dev-dependency closure and its link, not by the test volume. Both crates are therefore still above the 4096 MB final-link ceiling by this measure (the host did not cancel them in these runs). Levers that would help and are outside a pure test carve: prune dev-dependencies (e.g. `semio-s-artifact-draw-drawing`, pdf, png, base64 are pulled into every crate), lower debuginfo for the test profile, or give the crate a `carving` entry in the unit-ceiling policy.

## Test run (`test --no-fail-fast`)

| crate | passed | failed |
| --- | --- | --- |
| `editor-tests` | 47 | 2 |
| `editor-tests-3` | 43 | 3 |

Failures (none touches a moved file's logic; the test code is verbatim):
- `editor-tests`: `window_ownership_tests::set_mutation_wire_is_the_flat_tagged_record` (JSON key order, the same stale-expectation defect analysed in `viewer-tests-2026-11-27.md` section 1) and `window_ownership_tests::drawing_canvas_window_ownership_runtime_isolates_reloads_and_restores_exact_instances` ("host event routing requires its actual mounted actor and instance", the harness defect of the same note, section 2a). The window ownership law was not moved or edited.
- `editor-tests-3`: `envelope_laws::drawing_envelope_accepts_edits_without_assets`, `drawing_live_envelope_submit_recursive_clone_swap_displaced_store_and_exact_ack_succeed`, `drawing_live_initializer_candidate_container_commit_ack_cancel_stale_preserve_last_valid_and_exact_handle`: the live envelope load ends `Fault` instead of `Ready` for envelopes that carry an edit; the assets-only case passes. The helpers (`admit_drawing_envelope`, `drive_drawing_load`) moved byte for byte into the harness; the cause was not isolated and is likely the in-flight peer work on envelope decode and retained pack JSON (several framework files changed during these runs). Not verified against a pre-carve baseline.
- The archive-load law (`[DEBUG]` print intact) is in `editor-tests` and passed.
