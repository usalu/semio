# Focused mounted Graph and Checks tests

After the release has freed capacity, the normal managed selector is:

```sh
repo test-rust -- semio_s_artifact_architect_program_architect::editor::architect::component::unit_tests::graph_selection_does_not_cross_a_same_instance_archive_replacement semio_s_artifact_architect_program_panels::mirror::editor::architect::panels::checks::tests::entry_navigation_respects_the_saved_register
```

These full names are derived from the authored mounts, not confirmed by an executed test list. `repo test-rust --help` says it selects the smallest package/library and exact filter, groups requests in the same workspace and target, and reruns an undecided selection rather than reporting a missing test as success. The two selectors may be submitted in one command, but represent two independently compiled library test harnesses.

Graph belongs to package `semio-s-artifact-architect-program-architect`, whose package root mounts the editor as `editor::architect::component` and editor `🦀️.rs:1112–1114` mounts `unit_tests` under `cfg(test)`. Checks belongs to `semio-s-artifact-architect-program-panels`: its root mounts `mirror`, the mirror mounts `editor::architect::panels::checks`, and that source mounts its `tests` under `cfg(test)`. Compiling panels as the editor's dependency does not compile or execute panels' own test module. Both manifests point to the shared workspace `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.toml`. There is no single selected existing package harness that executes both tests.

The equivalent lower-level two managed ingress commands, useful for inspecting Cargo output but without the selector's requested-test verification, are:

```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.toml' -p semio-s-artifact-architect-program-architect --lib graph_selection_does_not_cross_a_same_instance_archive_replacement
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.toml' -p semio-s-artifact-architect-program-panels --lib entry_navigation_respects_the_saved_register
```

The exact test filter limits execution, not compilation: Cargo still builds and links each selected package's full test harness and its native host dependency/dev-dependency closure, including the fixture support features declared in the manifests. A cold run requires the managed Rust toolchain, locked dependency resolution and available native build store, plus scheduler memory and storage admission. A compatible warm cache can reuse valid units; it is not guaranteed that the active Wasm release's target/profile artifacts supply native test units. Selection by package avoids intentionally building every workspace test package, but neither help nor this read-only audit proves that managed discovery avoids repo graph service or that all needed units are cached. No test build, Cargo planning or test-list run was started.
