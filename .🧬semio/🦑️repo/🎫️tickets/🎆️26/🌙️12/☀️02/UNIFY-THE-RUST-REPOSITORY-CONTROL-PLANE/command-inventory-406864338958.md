# Command inventory for the frozen successor

Source digest `4068643389582872210ee4e422af8b334610df97fce2b80b10a754632772e2ae`. The workspace registry declares 25 commands across 19 distinct script modules. The build catalogue declares 35 top-level operations. These sets overlap. Each row below records the declared owner and can be checked against this frozen source. A handler may decline individual requests, so end-to-end native coverage requires an actual positive invocation.

## Build operations

| Operation | Registered Rust handlers |
|---|---|
| `run` | `run_many_request::try_run_single` |
| `run-many` | `run_many_request::try_run` |
| `affected` | `run_many_request::try_affected` |
| `test-file` | `test_file_plan::try_run` |
| `test-rust` | None registered in catalogue |
| `typecheck` | `typecheck::try_run` |
| `land` | `land_status::try_run` |
| `stage` | None registered in catalogue |
| `limits` | `limits::try_run` |
| `exec` | `run_many_request::try_exec` |
| `watch` | `watch_request::try_run` |
| `graph` | None registered in catalogue |
| `show` | None registered in catalogue |
| `inputs` | None registered in catalogue |
| `reset` | None registered in catalogue |
| `tools` | `tools::show_fast_tools_list`, `tools::try_light_exec` |
| `preflight` | `preflight::try_run` |
| `incremental` | `build_queries::show_fast_build_query` |
| `concurrency` | `build_queries::show_fast_build_query` |
| `conformance` | `build_queries::show_fast_build_query` |
| `units` | `unit_plan::try_public` |
| `bench` | `build_queries::show_fast_build_query`, `latency::try_run`, `bench_compare::try_run` |
| `dependencies` | `dependency_request::try_run` |
| `cargo` | `cargo_request::try_run` |
| `cache` | `cache_status::try_run` |
| `remote-cache` | `remote_cache_status::try_run` |
| `capacity` | `capacity_observation::try_run` |
| `leases` | `leases::try_run` |
| `fleet` | `rust_change::try_run`, `fleet::try_run` |
| `scheduler` | `scheduler::try_run` |
| `service` | `resident::run_status` |
| `remote-execution` | `remote_execution_status::try_run` |
| `doctor` | `build_queries::show_fast_build_query` |
| `session` | `session::try_run` |
| `claim` | `claim::try_run` |

## Workspace commands

| Command | Registered export | Dependency requirement |
|---|---|---|
| `repo` | `RepoScript` | none |
| `os` | `OsScript` | none |
| `components` | `ComponentsScript` | dependencies |
| `semio` | `SemioScript` | none |
| `examples` | `ExamplesScript` | none |
| `setup` | `SetupScript` | none |
| `agents` | `AgentsScript` | none |
| `dev` | `DevScript` | dependencies |
| `generate` | `GenerateScript` | none |
| `scale-fixture` | `ScaleFixtureScript` | none |
| `new` | `CleanMechanismNewScript` | none |
| `schema` | `SchemaScript` | dependencies |
| `lint` | `LintScript` | dependencies |
| `verify` | `RootVerifyScript` | dependencies |
| `format` | `FormatScript` | dependencies |
| `test` | `RootTestScript` | dependencies |
| `bench` | `BenchScript` | dependencies |
| `stdio` | `StdioScript` | none |
| `build` | `BuildScript` | none |
| `release` | `ReleaseScript` | dependencies |
| `cpp` | `CppScript` | none |
| `publish` | `PublishScript` | dependencies |
| `clean` | `CleanScript` | dependencies |
| `micro-commit` | `MicroCommitScript` | none |
| `commit` | `CommitScript` | none |

## Public verification

The focused macOS binary ran all 100 combinations of 25 workspace commands, two languages and two invocation spellings. With the language flag first, all 50 explicit script invocations failed command selection. All 50 short command invocations exited successfully, with 44 matching the workspace help renderer. The other six reached the overlapping test, bench and micro-commit commands. The working tree now recognizes a leading language selector on a script invocation and removes it from script arguments. The new neutral suite passes. Public verification of the rebuilt binary is pending. [Public reproduction](🗑️generated/routes/focused-workspace-help-both-spellings.json) · [Neutral suite](🗑️generated/routes/language-script-prefix-suite.log)

With the language flag last, six explicit invocations returned correct text through the script runtime. All six use names shared with native root commands. The generated help table excluded those names even for an explicit script path. The generator now includes the complete workspace help catalogue. Direct root command precedence still applies. Both flag positions will be checked against the rebuilt executable. [Language-last control](🗑️generated/routes/workspace-help-f46d1bcc5c78-language-last.json)

The rebuilt Rust generator produced 48 localized entries. All 48 matched the independent workspace renderer byte for byte, including test, bench and micro-commit. Nested build help has its own catalogue. Public process verification of the newly built dispatcher remains pending. [Generator receipt](🗑️generated/routes/explicit-workspace-generator.json)
