# Editor failures B: frozen-press shell, mixed-capability boolean, window-kits arena (2026-11-28)

Runner: `editor-failures-b-run.sh TAG WORKSPACE cargo-args` (admitted via `repo capacity run`, shared `CARGO_TARGET_DIR=$T/generated/native-tests/target`, `-j 2`, retries on SIGTERM, exit code in `generated/fb-TAG.done`). Process3d editor links peak near 7 GB, so those runs were admitted with `--memory=7000` (4096 was killed by the memory guard).

## Root causes and fixes

| # | Test | Root cause | Fix (file) |
|---|---|---|---|
| 1 | `a_frozen_scrub_tagged_host_configuration_press_retires_its_dispatch_shell` | A refused (`timeTravel.frozen`) host-configuration press left its original emission source admitted (`host` set, verb source pinned). The next action (history-edit exit) re-entered `drive_original_host_configuration` because `host_active()` was still true, and failed with `UnsupportedOwner: host action has no original producer declaration` (`actions/rs:45`). | `dispatch_action_received` now retires an unfinished emission source that was admitted for a different verb source before serving the next action: new `OriginalEmissionSource::abandoned_by(verb)` (input none, pending, pinned verb source differs) and a `with_original_retirement(close_step)` turn in `command-routes/staging/actions` (same close the existing `drive_original_emission` performs when `input.is_none() && pending()`). |
| 2 | `shipped_extensions_replay_mixed_capabilities_on_one_workpiece` | Kernel bug, fixture is right. Prefix 1 is the diamond saw: a 0.35 m / 4 mm disc cut into the 0.2 x 0.18 x 0.05 stock. `face_aabb` bounded a planar face with 4 chord samples per edge, so the disc cap (full circle) got x range [-0.0875, 0.175]. `intcurve_finite_bracket` windows each box-side/cap intersection line by the AABB intersection, which clipped the cap rectangle to x >= -0.0878 and dropped its left edge. The resulting piece had a doubled zero-area loop, so `interior_point_of_face` found no sample (`ambiguous classification ... face-31-0`). | `curve_segment_bound_points` in `brep/queries/bounding-volume`: circles and ellipses add their exact world-axis extremes inside the edge range, splines use 16 chord samples. Used by `face_aabb` and `edge_aabb`. The doc claim "a plane can't bulge past its boundary samples" was only true for line edges. |
| 3 | `semio-plugin-window-kits` lib, 6 failures (`command_json_bridge_tests` x2, `merge_ui_values_tests` x4) | The tests build `UiList`/`UiMap` values without the registered UI value arena (`collection-arena/rs:138` `UI value arena requires its actual registered Source`). The kit never held `UiArenaFixture`. | Each of the 7 tests now holds `semio_ui_contract_values::testkit::UiArenaFixture::new()` (the convention of every other UI-value test); `semio-ui-contract-values` (feature `testkit`) added as dev-dependency of `semio-plugin-window-kits`. No law loosened. |

## Verification (exit status from the `.done` files)

- Editor targeted: `-p semio-s-artifact-process-process3d-editor --lib --test process3d_panels_workshop -- a_frozen_scrub_tagged the_real_contributions_push contributions::` exit 0: lib 2 passed (frozen press, contributions output gate), panels_workshop 2 passed (`shipped_extensions_replay_mixed_capabilities_on_one_workpiece`, `shipped_extension_descriptors_deliver_installable_machines`). Two consecutive green runs (fb-b attempts).
- Window kits: `-p semio-plugin-window-kits --lib` (workspace root) exit 0, 15 passed.
- New kernel regression law `wide_thin_disc_cuts_a_flat_recess_off_the_box_top` (`boolean/tests/unit/rs`, stock 0.2 x 0.18 x 0.05, r 0.175 / 4 mm disc at z 0.023): failed before the AABB fix with the same `ambiguous classification`, passes after; `semio-framework-3d-brep-queries` 48 passed.
- The workshop test's `assert_volume` now names the failing prefix and the step list in its panic message (diagnostic only; assertions unchanged).

## Not mine / observed

- `semio-framework-3d-brep-boolean-unit-tests`: 20 passed, 2 failed (`coincident_*`, `fixture_path!` file not found; independent of the change, same without the AABB fix).
- `semio-framework-3d-brep-boolean` lib `boolean_differential_matrix_matches_manifold_oracle` fails (120 of 258 cases, many 120 s timeouts), already documented at 157 failures in `DEMONSTRATOR-END-TO-END-ALL-APPS/1107-result-port-h2.md`.
- A full editor run at 11:0x (lib + panels_workshop + workpiece_window + panels_inspection, `fb-e`) showed 19 tests failing with `sealed source requires original granted handback` (`value/retirement/arc-custody/sealed/rs:175`, drop-time), plus the other worker's `production_envelope` and `bearbeiten` tests. The same targeted tests passed in the next run, so this was framework churn from concurrent retirement edits, not these changes. Earlier (10:xx) all editor tests, including a plain add-step test, stalled in teardown on `OwnedStores document` until concurrent store-lifecycle edits landed; unrelated to these changes.
- Stale cargo mtime: after another worker's split of `job-context`, `plugin-testing-laws` failed with `succeed_event_stock` not found until I `touch`ed `job/context/testkit/rs` (content unchanged) to force the rebuild.

## Changed source files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🎟️capture/🦀️.rs` (new `abandoned_by`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` (retire abandoned emission)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` (`close_diagnostic` OwnedStores line now shows the document store phase witness)
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🌳bounding-volume/🦀️.rs` (curve segment bounds)
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧪️tests/🔬️unit/🦀️.rs` (new law)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📦️packages/🦀️rust/Cargo.toml` (dev-dependency)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧪️tests/📤️json-bridge/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-merge-ui-values/🦀️.rs`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs` (panic message only)
- ticket: `editor-failures-b-run.sh`, this file.

The brep boolean `[DEBUG]` instrumentation was removed again; no debug code remains. Rebuild of the hub wasm should pick up the framework edits above (emission source, bounding-volume).
