# Perf of the `semio-s-artifact-bim-model-v1` test binary

## Evidence
- `model-test52.log`: the binary (140 tests) finished in 4641.66 s (`:252473`). `model-test54-partial.log` (from line 391154): 11 of 140 tests still running after about 90 min. Every test that runs a whole inference of an example is on the `has been running for over 60 seconds` list: 15 house tests, 12 office tests (cycle 52 list), the incremental-vs-fresh test, sqlite, delete_selection.
- The same log shows other slow binaries, not in this task's scope: `families-tests` 753 s and 713 s, `incremental-tests` 315 s and 284 s, `utilities-tests` 105 s, `viewer` 89 s, `model` 77 s.
- No per-test timing exists in the logs (libtest prints it only for the 60 s mark). The estimate of one inference is therefore indirect: `debug_stages` (nine staged inferences) finished within about 2 min of its 60 s mark in cycle 54.

## Findings
1. Every example test ran the full inference again. `checks::infer` (`📚️examples/🧰️checks/🦀️.rs:335`) infers twice (determinism check) and asserts the whole model. House had 12 tests, office 12 tests calling it, plus `ModelInference::infer` directly: about 24 inferences per example, one of them four inferences in one expression (`house/🧪️tests/🧩️example/🦀️.rs:141`, mirrored walls). All tests decode the same committed snapshot and read the same result.
2. `an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back` (`🧬️schema/💡️inferences/🕸️model-graph/🎯️dirty/🧪️tests/🔬️unit/🦀️.rs`, was line 147) does, for every row of 3 fixtures, three variants x (one fresh inference + two session updates), all on one thread, after building every variant snapshot up front. The fresh inferences are independent of the session.
3. The model crates build at `prototype-native` `opt-level 0` with debug assertions and overflow checks (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json:465`). The authored per-package constraint list (`📋️constraints/🔣️.json`, schema-first, group `runtime` owns the bim model workspace) had 51 rows, all wasmtime/cranelift/framework crates and none of the bim inference crates, so the geometry, layout and quantity code ran unoptimised. This is the largest factor for CPU-bound inference, and also for `delete_selection` (70 000 columns, one whole-snapshot clone per mutation) which is in crate `mut-any-190`.
4. Checked and found fine: hidden-line dedup (`🖼️view-linework/👁️hidden-lines/🦀️.rs:364` uses an ordered interval map, the occluder search uses a uniform grid), the engine driver (`💡️inference/🏁️driver/🦀️.rs:211`, parent values are `Arc` clones, `Index::of` is linear in the parents of one node). No quadratic algorithm was found by reading. Clash sets, space boundaries and schedule joins were not measured: reading cannot rank them, a profile can.

## Fixes
- Updated `📚️examples/🧰️checks/🦀️.rs`: new `Example { model, inferred }` with `Example::of(&Asset)`, decoding and running the checked `infer` once.
- Updated `📚️examples/🏡️house/🧪️tests/🧩️example/🦀️.rs` and `📚️examples/🏢️office/🧪️tests/🧩️example/🦀️.rs`: a `static EXAMPLE: LazyLock<Example>`; the 12 + 12 tests that only read the model and its inference use `&EXAMPLE.model` and `&EXAMPLE.inferred`. Tests that edit the model (`a_storey_height_edit...`, `raising_the_ground_floor_height...`, the office column-row test) keep their own copy and own inference. No assertion changed.
- Updated `🧬️schema/💡️inferences/🕸️model-graph/🎯️dirty/🧪️tests/🔬️unit/🦀️.rs`: the equality test builds its fresh references in windows of 64 variants on all cores (`std::thread::scope`, `fresh_of`), then replays the session sequentially, so memory stays bounded and the assertions are the same.
- Updated `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json`: group `runtime`, `native` got 20 rows at `optLevel "1"`: `semio-s-artifact-bim-model-` + `authored, components, costs, curtain-walls, diff, formula, geometry-values, inferences, modify, mut-any-190, plan-linework, quantities, ramp-runs, schema, snapshot, spaces, storey-levels, values, wall-geometry, wall-layout`. Sorted, 80 inserted lines, nothing else touched. Rows of packages absent from a workspace are already tolerated (wasmtime rows in workspaces without wasmtime). `optLevel` can be raised to `"2"` in this one file if "1" is not enough.
- Nothing created or removed.

## Expected effect
- Shared fixture: inferences of the house and office tests drop from about 25 each to 2 each (one pass, one determinism pass) plus 2 to 3 edited-model inferences: a factor of about 10 on the example tests. The tests still run in parallel; the `LazyLock` makes the others wait for the first one.
- Windowed parallel references: the incremental test falls by up to the core count of the machine.
- `opt-level 1` on the listed crates: typically 5 to 10 times on unoptimised iterator/collection-heavy Rust; the rebuild of those 20 crates is slower once.

## Unverified (no Rust build allowed)
- Compilation of the three Rust edits. Assumptions: `ModelInference` is `Send + Sync` (no `Rc`/`RefCell`/`dyn` found in the value types; the only cells are `thread_local!` counters in `🧮️compute/🦀️.rs:52`), `&ModelSnapshot` and `&&ModelSnapshot` coerce at the former `&model` call sites, `model.clone()` on `&ModelSnapshot` still yields a `ModelSnapshot`.
- The profile owners' own tests (`🎚️mode/🦀️profile/🧪️tests`) and the row digest were not run; they should only see 20 more rows.
- No timing was measured before or after.

## Not done, next candidates (need a profile, not reading)
- `checks::replay_derived` (`🧰️checks/🦀️.rs:~493`) calls `apply_model_mutation(&state, ..)` per record, which takes the whole snapshot and returns a new one: quadratic in records. Used by `the_house_is_reachable_through_the_mutation_api` and the office twin.
- `debug_stages` (house) runs nine staged inferences and asserts nothing; kept because tests must not be removed. It could reuse `EXAMPLE` if it is turned into an assertion of the staged result against the full one.
- The `variants()` helper of the dirty tests still builds every variant snapshot eagerly (memory), and the soundness test of that file (9 fixtures, `plan::build` + `dependency` per variant and step) is single-threaded.
- `sqlite_snapshot_bim_complete_public_exact_words` (`🚪️io/🧪️tests/🪶️sqlite/🦀️.rs:137`) does 11 words x 2 encodings, each a round trip plus a Python oracle process (about 75 s): could run the words in parallel.
- `families-tests` (753 s) and `incremental-tests` (315 s) deserve the same shared-inference treatment; they are separate binaries.
