# Build route ownership

Executable SHA-256 `0fd9a752a69a2e161fe37e3cb927302c099a2d29797121080df7ef6a243ad431`.

The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.

| Operation | Registered handlers | Observed command | Observed handler | Median ms |
|---|---|---|---|---:|
| run | run_many_request::try_run_single |  |  |  |
| run-many | run_many_request::try_run |  |  |  |
| affected | run_many_request::try_affected |  |  |  |
| test-file | test_file_plan::try_run | test-file --dry-run 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/recipe_test.go --json --lang=en | test_file_plan::try_run | 8.93 |
| typecheck | typecheck::try_run |  |  |  |
| land | land_status::try_run |  |  |  |
| limits | limits::try_run |  |  |  |
| exec | run_many_request::try_exec |  |  |  |
| watch | watch_request::try_run | watch --projects=example --lang=en | watch_request::try_run | 4.57 |
| graph |  |  |  |  |
| show |  |  |  |  |
| inputs |  |  |  |  |
| reset |  |  |  |  |
| tools | tools::show_fast_tools_list, tools::try_light_exec | tools list --json --lang=en | tools::show_fast_tools_list | 7.67 |
| preflight | preflight::try_run |  |  |  |
| incremental | build_queries::show_fast_build_query | incremental list --json --lang=en | build_queries::show_fast_build_query | 4.72 |
| concurrency | build_queries::show_fast_build_query | concurrency list --json --lang=en | build_queries::show_fast_build_query | 4.85 |
| conformance | build_queries::show_fast_build_query | conformance list --json --lang=en | build_queries::show_fast_build_query | 4.49 |
| units | unit_plan::try_public |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run | bench list --json --lang=en | build_queries::show_fast_build_query | 5.39 |
| dependencies | dependency_request::try_run | dependencies sync --scope --lang=en | dependency_request::try_run | 5.06 |
| cargo | cargo_request::try_run | cargo --store=shared --configuration=prototype --lang=en | cargo_request::try_run | 5.63 |
| cache | cache_status::try_run |  |  |  |
| remote-cache | remote_cache_status::try_run |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |
| leases | leases::try_run |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |
| scheduler | scheduler::try_run |  |  |  |
| service | resident::run_status | service host status --json --lang=en | resident::run_status | 9.66 |
| remote-execution | remote_execution_status::try_run |  |  |  |
| doctor | build_queries::show_fast_build_query | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 4.80 |
| session | session::try_run |  |  |  |
| claim | claim::try_run |  |  |  |
