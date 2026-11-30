# Brep kernel crates green

All four failing groups from `kernel-suites.sh` now pass (rerun through `kernel-suites-fix.sh` and, for iteration, `kernel-fix-daemon.sh`, one capacity grant; logs `🗑️generated/ksf-*.txt`, `kf-*-out.txt`). The boolean matrix was rerun with the identical cargo command and target dir as `kernel2-run.sh` (`-p semio-framework-3d-brep-boolean --lib`): 8 of 8, `boolean_differential_matrix_matches_manifold_oracle` included, 32 s. No boolean product code was touched.

## Per failure

1. `construction-unit-tests` (compile errors): stale test call sites. `ControlledRetirement::step` and `BodyCompactionJob::step` now take an original allocation effect and return `OriginalRetirementPoll`. Added `observe_original_turn` and `settled_result` to `semio-framework-3d-testing-support`, driving each turn under a real original Work action through `semio-framework-value-clone-source-testing::drive` and weighing only retirement allocations. The reachability law now follows the new contract: a copy grant narrower than the quoted demand makes no progress and costs nothing, then the turn is re-granted at the quoted demand. The failure kind is read through `into_value_error().kind`. Result: 27 passed.
2. `solid-topology` `certifies_imported_blind_stock_with_either_open_end`: product (certifier) too strict, not a boolean defect. The top-open bore's floor lies on a mirrored plane (frame z = -1), so its exact circle p-curve runs against the edge, `prange = (0, -2pi)`. `trim_matches` required `u1 > u0`. It now requires `u1 != u0` and `|u1-u0| = 2pi` for full turns, still verified by five-point sampling against the 3D curve. 3 passed.
3. `engine-tests` (5 failures):
   - `shape_value_tessellation_equals_session_tessellation...`: product regression. The session tessellates Edge, Curve and plane Surface; the value did not (`cannot tessellate Edge`). `ShapeValue::tessellate_job` and `ShapeTessellationJob::step` now accept those roots.
   - `shape_value_fixture_tessellations...`: stale fixture. `fuse-offset-cubes` and `cut-through-hole` now come out of the improved boolean with a different face and vertex order and new entity ids; triangle counts, volume and area are unchanged and the test's own oracle assertions pass. Regenerated those two entries in `fixtures/shape-values`.
   - `oneshot_facade_matches_fixture`: `circular-pattern-box-four` now yields 24 faces (was 32), exact volume 30 and area 78 unchanged. Fixture faces updated.
   - `refusals_and_failures_precede_any_mutation`: the "overlapping grid pattern fails in the boolean" refusal is fixed by today's work. It now yields volume 24.5 and area 52.5, exactly the analytic 3.5 x 3.5 x 2 block. Moved from `refusals` to a case (`grid-pattern-box-two-by-two-overlapping`, parry cuboid oracle).
   - `job_driven_one_unit_at_a_time...`: unit brackets of the four tessellation- and validation-driven cases were stale since the retained-work refactors (fixture dated 14 Oct). Split 80, compound cut 50239, circular 123206, grid 44820 units; brackets set to the original 0.75x to 1.25x rule around the measured totals. Note: boolean-based unit totals are now dominated by validation granularity; that is a design decision to revisit, not a correctness issue.
   Result: 54 passed, 1 ignored.
4. `tessellation` lib tests: stale import; now `semio_framework_3d_testing_support`. Dropped the dead `semio-os-store-test-support` dev-dependency from this crate and from `construction-unit-tests`. 35 + 5 passed.

## Changed files

- `🧰️framework/🔨️modules/🧊️3d/🧪️tests/🧰️support/🦀️.rs` and its `Cargo.toml`
- `…/📐️brep/🛠️operations/🧱️primitives/🧪️tests/🔬️topology-compaction/🦀️.rs`, `🔬️topology-reachability/🦀️.rs`
- `…/📐️brep/🛠️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml`
- `…/📐️brep/💡️queries/🧩tessellation/🧪️tests/🔒️internal/🦀️.rs` and its `Cargo.toml`
- `…/📐️brep/⚙️engine/🏗️solid-topology/🕳️bore-stock-proof/🦀️.rs`
- `…/📐️brep/⚙️engine/🪅️shape-value/🦀️.rs`
- `…/📐️brep/⚙️engine/🧪️tests/🧫️fixtures/🪬️shape-values/🔣️.json`, `🧫️fixtures/⏱️operation-jobs/🔣️.json`
- ticket scripts `kernel-suites-fix.sh`, `kernel-fix-daemon.sh`

Temporary debug and regeneration tests were removed again.
