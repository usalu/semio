# Targeted BIM Lifecycle Test Plan

The four last reported failures belong to two Cargo library test binaries: `semio-s-artifact-bim-model-v1` owns the two history tests and the two-plan-window test; `semio-s-artifact-bim-model-gestures-tests` owns the engagement-input test. Both declare `[lib]`, and the corresponding test modules are mounted under `#[cfg(test)]`. The last full model run recorded the full names below. The installed nightly Rust libtest documentation explicitly supports multiple positional filters after Cargo’s `--`, and `--exact` matches each complete path. One supported invocation selects all four while using one top-level heavy process:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test \
  --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml \
  -p semio-s-artifact-bim-model-v1 \
  -p semio-s-artifact-bim-model-gestures-tests \
  --lib --no-fail-fast -- \
  --exact --test-threads=1 --nocapture \
  mirror::editor::bim::unit_tests::quick::history_edits_end_to_end \
  mirror::editor::bim::unit_tests::quick::conflict_history_edits_end_to_end \
  mirror::editor::bim::unit_tests::two_plan_windows_keep_their_own_storey_and_camera_and_the_document_stays_untouched \
  mirror::editor::bim::gestures::app_tests::a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field
```

Expect three selected tests from the v1 binary and one from the gestures binary; zero selected tests is not a pass. `--no-fail-fast` lets Cargo continue to the other binary after a failing binary, and `--test-threads=1` serializes each harness. `--parallelism=1` is the documented repository ingress option, unlike Cargo `-j 1`: the previous targeted run reported that an inherited external jobserver ignored `-j`. The capacity broker remains responsible for memory grants; one top-level command and a single requested compiler core do not assert that every helper or remote process is absent.

Use the shared prototype store and omit `--fresh-lane` and a custom `CARGO_TARGET_DIR`: `repo cargo --help` describes the shared ingress, while a fresh lane is deliberately cold. A previous cancelled gestures run reported 455 compiled local units, 95 local cache hits, 9 fleet fetches and 92 offloaded units. The cache and lane select valid results by inputs; retention, changed files, target triples, features, and test versus normal-library profiles mean reuse is possible, not guaranteed. The current component is wasm32-wasip2, whereas these are host test binaries, so do not expect wholesale wasm-to-host reuse. No explicit `testkit` feature is needed to reproduce the prior reported command; `--lib` and test filters narrow selected binaries and executions, but do not eliminate their declared dev-dependency closure or compile individual test functions separately.

Default unit offload can relieve this host if an eligible fleet worker exists; the test harness itself runs as the local Cargo test. If the requirement is to forbid remote compilation as well, the repository’s supported `--offload=never` can be placed before `--`, at the cost of foregoing remote execution; it is not required merely to run the test harness here. The documented `--fresh-lane` is diagnostic for cold-lane cache behavior, not the reuse-maximizing choice. As a diagnostic only, append `--list` among libtest arguments instead of running tests to inspect the selected names; this still builds the binaries and costs a snapshot, so it is not a separate prerequisite. Do not execute a discovered cached binary as proof for the live tree: the prior snapshot reported 112 changed inputs, and a cached path does not independently establish current source provenance.

This is a plan based on manifests, the prior report, local tool documentation, and repository source; no new build or test was started during this inspection. The work ceiling and stage probes in `lifecycle-edit-static-analysis.md` are still needed to diagnose an actual recurring stall, but are not required merely to verify whether it persists.
