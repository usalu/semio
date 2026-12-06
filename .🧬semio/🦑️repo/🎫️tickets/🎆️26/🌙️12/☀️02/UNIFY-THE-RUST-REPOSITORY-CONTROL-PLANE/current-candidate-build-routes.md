# Build route ownership

Executable SHA-256 `80ed977a669f7f27ce6e4ea861521df05b8c37ffa27717de1de157f57c981e1c`.

The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.

| Operation | Early Rust handlers | Native graph requests | Observed command | Observed handler | Median ms |
|---|---|---|---|---|---:|
| run | run_many_request::try_run_single | pinned-task-plan |  |  |  |
| run-many | run_many_request::try_run | pinned-task-plan |  |  |  |
| affected | run_many_request::try_affected | pinned-task-plan |  |  |  |
| test-file | test_file_plan::try_run |  | test-file --dry-run 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/recipe_test.go --json --lang=en | test_file_plan::try_run | 40.56 |
| typecheck | typecheck::try_run |  |  |  |  |
| land | land_status::try_run |  |  |  |  |
| stage |  |  |  |  |  |
| limits | limits::try_run |  |  |  |  |
| exec | run_many_request::try_exec |  |  |  |  |
| watch | watch_request::try_run |  | watch --projects=example --lang=en | watch_request::try_run | 8.46 |
| graph |  | current-graph |  |  |  |
| show |  | current-graph, current-catalogue |  |  |  |
| inputs |  | pinned-inputs |  |  |  |
| reset |  |  |  |  |  |
| tools | tools::show_fast_tools_list, tools::try_light_exec |  | tools list --json --lang=en | tools::show_fast_tools_list | 17.28 |
| preflight | preflight::try_run |  |  |  |  |
| incremental | build_queries::show_fast_build_query |  | incremental list --json --lang=en | build_queries::show_fast_build_query | 7.48 |
| concurrency | build_queries::show_fast_build_query |  | concurrency list --json --lang=en | build_queries::show_fast_build_query | 7.68 |
| conformance | build_queries::show_fast_build_query |  | conformance list --json --lang=en | build_queries::show_fast_build_query | 8.53 |
| units | unit_plan::try_public |  |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run |  | bench list --json --lang=en | build_queries::show_fast_build_query | 9.68 |
| dependencies | dependency_request::try_run |  | dependencies sync --scope --lang=en | dependency_request::try_run | 9.36 |
| cargo | cargo_request::try_run |  | cargo --store=shared --configuration=prototype --lang=en | cargo_request::try_run | 9.47 |
| cache | cache_status::try_run |  |  |  |  |
| remote-cache | remote_cache_status::try_run |  |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |  |
| leases | leases::try_run |  |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |  |
| scheduler | scheduler::try_run |  |  |  |  |
| service | resident::run_status |  | service host status --json --lang=en | resident::run_status | 54.29 |
| remote-execution | remote_execution_status::try_run |  |  |  |  |
| doctor | build_queries::show_fast_build_query |  | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 7.65 |
| session | session::try_run |  |  |  |  |
| claim | claim::try_run |  |  |  |  |

## Build prerequisites through the public gate

The integrated macOS development binary 912366629feab4a4c534258d3437db6387f7f431c9f27ff1f28539dc81ae5df7 passed the CLI, English/German invocation, Ajv, and official MCP agreement checks for all 34 operations. Each operation reports its prerequisites. Semio inputs declares the backend-specific exception to whole-workspace dependency provisioning. The live locked Rust graph after the readiness crate split passed first-party source admission for all 378 units on macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. These cross-target source gates are separate from binary execution on each operating system.
