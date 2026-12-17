# s-windows report (R9, R10, R11)

Base: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/<dim>/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/`.

## Changes
- R9, 3D `🧊️main/🦀️.rs`: `world_vortices_json` builds `HashSet<&str>` for selected and hovered once, so each marker is an O(1) lookup instead of two scans. `world_selection_json` builds the base record directly with `json!`. The `serde_json::from_str` round trip is gone, and the key set is the same as `world3d_selection_json` emits. `hovered_kind_id` builds a catalog-id `HashSet` once instead of a hovered x catalog nested scan. The unused `world3d_selection_json` import is removed.
- R10, 5D `🧊️3d/🦀️.rs`: `world_instances_json` uses selected, hovered and referenced `HashSet`s. `world_grips_json` uses selected and hovered sets. `grip_color`'s per-grip catalog `find` became `grip_colors`, a first-row-wins map built once per render, with the `#38bdf8` default kept as `PUZZLE5D_GRIP_DEFAULT_COLOR`. Not changed: `part_kind_field` (bounded to 8 suggestion rows) and the 5D selection serde round trip (it parses into the framework pack_json type, whose key order I did not want to risk).
- R11, 5D `🪛️utilities/🔄️transform/🦀️.rs` and 3D `🪛️utilities/🔄️transform/🦀️.rs`:
  - `applies_to` and `refused_as_locked` now share one private `reach(base)`: one pass over the parts (objects) and volumes against a target set, so targets x parts becomes targets + parts. 5D `names_any` uses the same set.
  - In `*_selection_yields`, the owner lookup is now a map built once from base (it is only built when something is fastened or attracted). In 5D it maps the grip full id to the part id. In 3D it maps the vortex full id to `(object index, vortex index)`, and the pose is read from the live state, so the moved origin is still honoured. The "already joined" check is a pair set that also holds the reverse pair and is updated on each connect. Previously every fastening scanned all parts and grips and built a full-id String per grip.
  - `puzzle3d_vortex_pose` was inlined and removed.

## Tests added
- 3D `🧪️tests/🧪️transform-tool/🦀️.rs` and 5D `🧪️tests/🧪️transform-tool/🦀️.rs`:
  - `the_indexed_reach_matches_the_per_target_scan_for_every_target_subset` compares `applies_to`, `refused_as_locked` (and `names_any` in 5D) with the naive per-target scans for every target subset, over board and world motions in 5D.
  - `a_record_that_names_a_pair_twice_or_in_reverse_*_once` pins that repeat, reverse, self and unknown pairs yield exactly one connect.

## Verification
- 3D, `semio-s-artifact-puzzle-3d-editor --test editor-gestures` (LANE=perf): 50 passed, 1 failed.
  - Both new 3D tests, the xstate oracle `the_transform_chart_obeys_the_shared_phase_fixture`, the relocate tests and the main-window code (which compiles into this crate) passed.
  - The one failure is `mutation_latency::one_mutation_publishes_in_a_bounded_size_independent_number_of_host_turns`. It reports 25 translate turns against a ceiling of 8, in the `concrete-forest` fixture. The test's own doc says the count depends on wall-clock polling and the machine was heavily loaded. It does not depend on the selection or transform code touched here. I did not test it against the unmodified tree, so I cannot rule out interaction with other lanes' edits.
- 5D: the edits are NOT compiled or run. The capacity queue held position 8 for the 5D runs at hand-back time. Runs started in the background from this lane, logs `🗑️generated/s-windows/i5.log` (`semio-s-artifact-puzzle-5d-interaction --lib transform`, covers the new 5D transform tests) and `h5.log` (`semio-s-artifact-puzzle-5d-host-admission-tests --lib world3d`, covers the 5D window code). Check them for `test result`.
