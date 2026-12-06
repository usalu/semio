# Build route ownership

Executable SHA-256 `02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96`.

The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.

| Operation | Early Rust handlers | Native graph requests | Observed command | Observed handler | Median ms |
|---|---|---|---|---|---:|
| run | run_many_request::try_run_single | pinned-task-plan |  |  |  |
| run-many | run_many_request::try_run | pinned-task-plan |  |  |  |
| affected | run_many_request::try_affected | pinned-task-plan |  |  |  |
| test-file | test_file_plan::try_run |  | test-file --dry-run 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/recipe_test.go --json --lang=en | test_file_plan::try_run | 16.94 |
| typecheck | typecheck::try_run |  |  |  |  |
| land | land_status::try_run |  |  |  |  |
| stage |  |  |  |  |  |
| limits | limits::try_run |  |  |  |  |
| exec | run_many_request::try_exec |  |  |  |  |
| watch | watch_request::try_run |  | watch --projects=example --lang=en | watch_request::try_run | 13.91 |
| graph |  | current-graph |  |  |  |
| show |  | current-graph, current-catalogue |  |  |  |
| inputs |  | pinned-inputs |  |  |  |
| reset |  |  |  |  |  |
| tools | tools::show_fast_tools_list, tools::try_light_exec |  | tools list --json --lang=en | tools::show_fast_tools_list | 20.03 |
| preflight | preflight::try_run |  |  |  |  |
| incremental | build_queries::show_fast_build_query |  | incremental list --json --lang=en | build_queries::show_fast_build_query | 12.88 |
| concurrency | build_queries::show_fast_build_query |  | concurrency list --json --lang=en | build_queries::show_fast_build_query | 12.43 |
| conformance | build_queries::show_fast_build_query |  | conformance list --json --lang=en | build_queries::show_fast_build_query | 11.48 |
| units | unit_plan::try_public |  |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run |  | bench list --json --lang=en | build_queries::show_fast_build_query | 11.93 |
| dependencies | dependency_request::try_run |  | dependencies sync --scope --lang=en | dependency_request::try_run | 12.88 |
| cargo | cargo_request::try_run |  | cargo --store=shared --configuration=prototype --lang=en | cargo_request::try_run | 10.59 |
| cache | cache_status::try_run |  |  |  |  |
| remote-cache | remote_cache_status::try_run |  |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |  |
| leases | leases::try_run |  |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |  |
| scheduler | scheduler::try_run |  |  |  |  |
| service | resident::run_status |  | service host status --json --lang=en | build runtime handoff | 132.63 |
| remote-execution | remote_execution_status::try_run |  |  |  |  |
| doctor | build_queries::show_fast_build_query |  | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 10.02 |
| session | session::try_run |  |  |  |  |
| claim | claim::try_run |  |  |  |  |

## Service status observation

The installed executable handed this specific successful status request to the build runtime. The live resident schema differs from its embedded schema in two messages for each language. The native status owner compares the whole document. The successor debug executable with a matching schema handled the same request through `resident::run_status`. The table therefore reports the observed owner of each invocation independently of the catalogue’s conditional handler list.
