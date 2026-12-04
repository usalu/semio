# Build route ownership

Executable SHA-256 `b77e167d0f63683bd4f237a1764cd6a7d79c8733df82aaa92fcb221ef9400188`.

The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.

| Operation | Registered handlers | Observed command | Observed handler | Median ms |
|---|---|---|---|---:|
| run |  |  |  |  |
| run-many |  |  |  |  |
| affected |  |  |  |  |
| test-file | test_file_plan::try_run |  |  |  |
| typecheck | typecheck::try_run |  |  |  |
| land | land_status::try_run |  |  |  |
| limits | limits::try_run |  |  |  |
| exec |  |  |  |  |
| watch |  |  |  |  |
| graph |  |  |  |  |
| show |  |  |  |  |
| inputs |  |  |  |  |
| reset |  |  |  |  |
| tools | tools::show_fast_tools_list, tools::try_light_exec | tools list --json --lang=en | tools::show_fast_tools_list | 9.12 |
| preflight | preflight::try_run |  |  |  |
| incremental | build_queries::show_fast_build_query | incremental list --json --lang=en | build_queries::show_fast_build_query | 5.92 |
| concurrency | build_queries::show_fast_build_query | concurrency list --json --lang=en | build_queries::show_fast_build_query | 5.42 |
| conformance | build_queries::show_fast_build_query | conformance list --json --lang=en | build_queries::show_fast_build_query | 5.72 |
| units | unit_plan::try_public |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run | bench list --json --lang=en | build_queries::show_fast_build_query | 10.85 |
| dependencies |  |  |  |  |
| cargo |  |  |  |  |
| cache | cache_status::try_run |  |  |  |
| remote-cache | remote_cache_status::try_run |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |
| leases | leases::try_run |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |
| scheduler | scheduler::try_run |  |  |  |
| service | resident::run_status |  |  |  |
| remote-execution |  |  |  |  |
| doctor | build_queries::show_fast_build_query | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 5.94 |
| session | session::try_run |  |  |  |
| claim | claim::try_run |  |  |  |
