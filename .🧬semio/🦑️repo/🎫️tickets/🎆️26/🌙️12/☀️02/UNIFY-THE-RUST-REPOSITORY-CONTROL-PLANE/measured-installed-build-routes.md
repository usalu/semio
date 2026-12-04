# Build route ownership

Dispatcher SHA-256 `02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96`.
Selected generation `519a4b29535212053d2d08b7a0008f2a9a3b23173d01aba03c95eda436ace878`.
Selected executable SHA-256 `06379df1f4c3ad0f176db9b7d068e1b2d248ac509d8fb3a20a9987bfdf2c0606`.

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
| tools | tools::show_fast_tools_list, tools::try_light_exec | tools list --json --lang=en | tools::show_fast_tools_list | 10.99 |
| preflight | preflight::try_run |  |  |  |
| incremental | build_queries::show_fast_build_query | incremental list --json --lang=en | build_queries::show_fast_build_query | 7.83 |
| concurrency | build_queries::show_fast_build_query | concurrency list --json --lang=en | build_queries::show_fast_build_query | 7.96 |
| conformance | build_queries::show_fast_build_query | conformance list --json --lang=en | build_queries::show_fast_build_query | 9.40 |
| units | unit_plan::try_public |  |  |  |
| bench | build_queries::show_fast_build_query, latency::try_run, bench_compare::try_run | bench list --json --lang=en | build_queries::show_fast_build_query | 11.49 |
| dependencies |  |  |  |  |
| cargo |  |  |  |  |
| cache | cache_status::try_run |  |  |  |
| remote-cache |  |  |  |  |
| capacity | capacity_observation::try_run |  |  |  |
| leases | leases::try_run |  |  |  |
| fleet | rust_change::try_run, fleet::try_run |  |  |  |
| scheduler | scheduler::try_run |  |  |  |
| service | resident::run_status |  |  |  |
| remote-execution |  |  |  |  |
| doctor | build_queries::show_fast_build_query | doctor --build-routes --json --lang=en | build_queries::show_fast_build_query | 10.56 |
| session | session::try_run |  |  |  |
| claim | claim::try_run |  |  |  |
