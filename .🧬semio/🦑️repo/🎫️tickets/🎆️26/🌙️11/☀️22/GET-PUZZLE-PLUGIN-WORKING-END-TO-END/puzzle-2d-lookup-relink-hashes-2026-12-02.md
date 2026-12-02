# Puzzle 2D Lookup Relink Hashes

The ticket runner resolves Cargo fingerprint signatures and selects existing artifact paths, but this does not prove that the current rustc crate hashes match the metadata of the dependent unit. The cached direct crates exist and the runner resolves 888 fingerprint units; both native linking and metadata-only checking fail with E0463. `rustc_metadata::creader` identifies the first missing transitive hashes:

| Crate variant | Required rustc hash | Current rmeta hash |
| --- | --- | --- |
| semio_os_kernel-0980ec7e1b39aa31 | eea3dbfd5c6a5a1c8bb4e86f6654b0c4 | a39530797615ce792fc66d056e3d5545 |
| semio_framework_dsl-f9af6f334f5cd195 | a010fec9ed6caa5c53ffc6ff77413fb9 | 1a82f0d9ddb18a42484912915ba1e20c |
| semio_framework_graph_manifest-79ebee04ae12f074 | 10365645a7491b4b4830a1c7f324b4cd | 810ae8442616b1548bc518dd0909c446 |

The records and window crates require the old kernel hash; other direct failures depend on the old DSL or graph manifest hash. The current kernel variant is the only matching filename found in the ticket generated tree or `.cache/b`. The rmeta and rlib for a unit must match the full dependency graph; host proc macros also resolve by their own hashes. A current filename, Cargo fingerprint, or paired rmeta/rlib alone is insufficient proof. Passing only rmeta did not fix the errors. Diagnostics were restored after the experiment; no runner fix can make the stale graph valid. Rebuild the affected dependent Cargo units or recover exact matching old artifacts before treating a native test as a result. No Rust tests ran in this investigation.


The narrow owner is `semio-s-artifact-puzzle-2d-snapshot`: its library test module contains the three `borrowed_` tests and its dev-dependencies enable the records testkit. Once capacity and inodes permit, run `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-puzzle-2d-snapshot --lib borrowed_ -- --test-threads=1`. This filters executed tests, but Cargo must still compile the package and its invalidated dependency closure; it is not guaranteed to be a small build.

`rustc -Zunpretty=normal` successfully parsed the borrowed module and its lookup test file. This only establishes syntax, not type correctness or test success. Static inspection confirmed `remaining_work_units` returns `u64`, matching the comparison quote Work ceiling.

## Current Native Fixture Result

The native Cargo snapshot test rebuilt 622 compilation units and finished successfully. Its filter selected zero tests because the borrowed fixture module is registered by the schema crate. Two focused schema Cargo runs received SIGTERM before compiler output. I used the newly completed snapshot Cargo fingerprint `12218450944cc590` to resolve 64 direct and 892 reachable library units. The [ticket runner](check-current-puzzle2d-lookup-native.py) compiled the actual current `semio-s-artifact-puzzle-2d-snapshot` library with the schema's authored `testkit` feature, then linked the unmodified original fixture module against that library and the same records, Value, trace and serde_json artifacts. It checks the source hashes before accepting the result and asserts the exact expected Rust test names.

All four native tests passed. They cover borrowed identity, comparison, node lookup and the complete first-match query with paid alias closure. The independent SQLite and Ajv lookup suite also passed. The manual fixture harness checks these actual source modules and leaves the broader schema Cargo test unverified. Receipt `codex-native-puzzle2d-lookup-current-rustc-testkit-dec02.log`.
