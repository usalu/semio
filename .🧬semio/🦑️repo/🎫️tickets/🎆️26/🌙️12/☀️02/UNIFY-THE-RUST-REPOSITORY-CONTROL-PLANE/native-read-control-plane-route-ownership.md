# Build route ownership

Dispatcher SHA-256 `02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96`.
Selected generation `82244f78a2d869d58631894a592332b85289b5e6ac7829ec18fc14d6eb34e406`.
Selected executable SHA-256 `13b9e2b2598b0feabd5e81a2f332a8136214163faaf0e6370a64869cece8da1e`.

The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.

| Operation | Registered handlers | Observed command | Observed handler | Median ms |
|---|---|---|---|---:|
| run |  |  |  |  |
| run-many |  |  |  |  |
| affected |  |  |  |  |
| test-file | test_file_plan::try_run | test-file --dry-run 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/recipe_test.go --json --lang=en | test_file_plan::try_run | 9.77 |
| typecheck | typecheck::try_run |  |  |  |
| land | land_status::try_run |  |  |  |
| limits | limits::try_run |  |  |  |
| exec |  |  |  |  |
| watch |  |  |  |  |
| graph |  |  |  |  |
| show |  |  |  |  |
| inputs |  |  |  |  |
| reset |  |  |  |  |
| tools | tools::show_fast_tools_list, tools::try_light_exec | tools list --json --lang=en | tools::show_fast_tools_list | 8.12 |
| preflight | preflight::try_run |  |  |  |
| incremental | build_queries::show_fast_build_query | incremental list --json --lang=en | build_queries::show_fast_build_query | 5.85 |
| concurrency | build_queries::show_fast_build_query | concurrency list --json --lang=en | build_queries::show_fast_build_query | 5.74 |
| conformance | build_queries::show_fast_build_query | conformance list --json --lang=en | build_queries::show_fast_build_query | 5.80 |
| units | unit_plan::try_public |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run | bench list --json --lang=en | build_queries::show_fast_build_query | 6.08 |
| dependencies |  |  |  |  |
| cargo |  |  |  |  |
| cache | cache_status::try_run |  |  |  |
| remote-cache | remote_cache_status::try_run |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |
| leases | leases::try_run |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |
| scheduler | scheduler::try_run |  |  |  |
| service | resident::run_status | service host status --json --lang=en | resident::run_status | 10.01 |
| remote-execution | remote_execution_status::try_run |  |  |  |
| doctor | build_queries::show_fast_build_query | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 5.93 |
| session | session::try_run |  |  |  |
| claim | claim::try_run |  |  |  |
