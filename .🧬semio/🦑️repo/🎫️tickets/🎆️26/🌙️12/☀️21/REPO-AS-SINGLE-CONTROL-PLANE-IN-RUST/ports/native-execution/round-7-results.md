# 🧾️ Results of the joint round, 23 Dec

Live state after turn 7, with 0c, 7-owners, 8 and P0-test-repairs. macOS only. All 18 crates compile with their tests.

## Green

`repo-graph-registry` 15, `repo-graph-generation-reader` 30, `repo-command-build` 6, `repo-mcp` 62, `repo-runtime-adoption` 11, `process-identity` 12, `repo-cache-gc-decision` 5, `repo-cache-status` 13, `repo-fleet-status-reader-workers` 2, `repo-cli-cache-status-command` 2.

## Red: 8 tests in 5 crates, none in the files of 0c, 7-owners or 8

| Crate, test | What it says | Cause |
| --- | --- | --- |
| `repo-cache-gc-reader`: `every_shared_plan_case_reads_the_same_from_disk` | the capture `000000000005` is not removed | **Old cases.** Capture ids have 7 characters since turn 14, the shared cases `⚖️cache-gc-decision/🧪️tests/🔣️.json` still have six ids of 12 |
| `semio-plugin-describe-emitter`: `recorded_paths_follow_snapshots_and_the_live_origin`, `stale_inputs_follow_the_hashed_receipt_of_the_compiler` | `/state/c/0123456789ab/a/b.rs` is not traced back to the checkout | **Old cases**, same reason: `🛠️emitter/🧪️tests/🧫️fixtures/🔣️.json` |
| `checkout-snapshot-lease`: `shared_snapshot_lease_excludes_retirement_until_drop` | the second process does not find the lease busy | **Old case**, same reason: `retained-ledger.json` names generation `9b85aa189357`, the code locks `9b85aa1` |
| `checkout-snapshot-lease`: `required_files_match_exact_retained_rows_and_keep_their_stamps` | `File exists` when creating its scratch folder | Probably two tests that start at the same clock value: the folder name is process id plus time only. Not repeated |
| `repo-cargo-generated-sources`: `every_crate_…_is_a_declared_consumer_of_its_contract` | `🧬️schema/📽️projection` reads the output of `framework-manifest` | **Real gap in the live tree:** its test includes `🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`, but the contract in `🔣️taxonomy.json` has no `nativeConsumers` |
| `repo-cargo-generated-sources`: `a_real_child_process_regenerates_a_source_…` | the kept log does not start with `first line` | Open. Everything before it in this test passes; the order of the two output streams is the first thing to look at |
| `repo-cargo-request`: `a_component_build_selects_the_component_profile_…` | no profile settings at all for `semio-hub-dag-component` | Open. `component_profile` gives the command back unchanged, so probably `package_manifest::workspace_owner` does not find the owner in the test's small workspace |

The tests of the two P0 crates did not compile before P0-test-repairs, so nobody has seen them red until now.

## Second run, with the repairs of ab80760a and of `outcome-packages/red-tests`

- Green now: `repo-cache-gc-decision`, `repo-cache-gc-reader`, `checkout-snapshot-lease` (folder name with a counter; the "File exists" was a fault of the test), `repo-cargo-generated-sources`.
- The gap in the generator contract is none: `framework-rs:generate` runs the projection test itself, so the test now reads the file when it runs.
- Still red: `repo-cargo-request`, `a_component_build_selects_the_component_profile_…`. The settings are found now; the program gives 257, the recorded case has 242. The cases are from 20 Dec, `🦀️profile/📋️constraints/🔣️.json` got 15 more crates on 22 Dec: the cases have to be recorded again from TypeScript.

## repo-cli, first run

Library 280 passed, 1 failed, 3 ignored; integration: `start-budget` 1 failed, all others pass; both tests of 0c pass.

- `declared_plans_equal_…` (7-owners): a fault of the test. Two shared cases use target names ending in `-release`, which are handed to TypeScript before planning on purpose. The cases now say `"admitted": false`; the program is unchanged.
- `every_command_class_starts_within_its_budget`, row `inputs-unsealed`: `repo inputs` went on to TypeScript when the graph cannot be read, and there wanted to fetch Bun (blocked, nothing was downloaded). Turn 7 made Rust the only reader of `inputs`, one condition was left over: `7a-inputs-refuse.patch`.
- `native_law_inside_suite_selects_cargo_package`: passes, without and with `1-say-why.patch`.

## Last run

- `repo-cli` library 281 of 281 (3 ignored), with 7a and `4-profile` in the build; `start-budget` 2 of 2 (1 ignored). The other integration tests passed in the run before, without 7a and `4-profile`.
- `repo-cargo-request` 16 of 16. `semio-repo-build-profile` 14 of 15: `the_selector_arguments_follow_the_typescript`. Cause by reading: the schema validator counts every pair of a `uniqueItems` list as a node, its limit is 65,536, so unique lists above about 362 items are refused. A prototype build uses 257 today.
- `exports_typescript_bindings` not run: `parry3d` is missing in the offline store of the `🧰️framework` workspace.

## Measurement: plan of `semio-framework-hash:test` from the live declarations

Debug build, three processes, two plans each, inside the test program: no start of `repo`, no TypeScript process. The registry file (2.6 MB) had been read just before, so this is warm; a cold disk was not measured.

| Process | First plan | Second plan | Largest memory (RSS) |
| --- | --- | --- | --- |
| 1 | 251 ms | 88 ms | 29 MiB |
| 2 | 106 ms | 137 ms | 29 MiB |
| 3 | 97 ms | 86 ms | 29 MiB |

Goals: below 300 ms warm, below 300 MB, no TypeScript process. Remembering the verdict of the registry saves 143 to 203 ms; most of the rest is parsing the registry (47 to 162 ms).
Still to measure after the install: the whole command with its start, cold, and the same target through TypeScript (`compare-routes.py --without-graph`).
