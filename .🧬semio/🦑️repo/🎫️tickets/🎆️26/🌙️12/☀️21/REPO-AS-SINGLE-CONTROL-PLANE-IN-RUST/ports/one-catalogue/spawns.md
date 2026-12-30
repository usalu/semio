# 🪟️ Build tools that start a second `repo` process

Every build tool of the MCP server runs the installed or own `repo` executable as a child (`build-runner`, `Process::run`). Process start alone costs 20–50 ms here (`repo --version`, five runs); `repo claim list --json` took 70–430 ms in all. Writing and long-running tools stay as children: they need their own process tree for cancellation.

Prepared in `apply-inprocess.py` (run after `apply.py`): `claim_list`, `claim_who` and what the build-query renderer serves (`incremental_list`, `concurrency_list`, `conformance_list`, `conformance_plan`, `bench_list`) answer inside the server; a command line the renderer hands off still starts the child.

`apply-answers.py` (run after `apply-inprocess.py`) adds one shared `version::Call` (directory, environment, cancellation, `out`, `err`). A converted handler has `reads` (reading form only), `run(args, call)` and `try_run` over the process streams; the server answers only when `reads` holds, and returns standard output and standard error as the child would.

| Reading tool | Command | Native handler | In process |
| --- | --- | --- | --- |
| plan_task | run | run_many_request::try_run_single | stays a child: progress or own processes while it runs |
| run_record_show | run-record show | run_record_command::try_run | prepared (apply-answers.py) |
| limits | limits | limits::try_run | stays a child: progress or own processes while it runs |
| graph | graph | TypeScript only | needs a Rust implementation first (starts Bun too) |
| show_projects | show projects | TypeScript only | needs a Rust implementation first (starts Bun too) |
| show_project | show project | TypeScript only | needs a Rust implementation first (starts Bun too) |
| show_targets | show targets | TypeScript only | needs a Rust implementation first (starts Bun too) |
| inputs | inputs | TypeScript only | needs a Rust implementation first (starts Bun too) |
| tools_verify | tools verify | tools::show_fast_tools_list,tools::try_light_exec | stays a child: progress or own processes while it runs |
| tools_list | tools list | tools::show_fast_tools_list,tools::try_light_exec | not converted: the tools module prints |
| preflight | preflight | preflight::try_run | stays a child: progress or own processes while it runs |
| incremental_list | incremental list | build_queries::show_fast_build_query | prepared where the renderer serves it |
| incremental_plan | incremental plan | build_queries::show_fast_build_query | not converted: the renderer does not cover plan |
| concurrency_list | concurrency list | build_queries::show_fast_build_query | prepared where the renderer serves it |
| concurrency_plan | concurrency plan | build_queries::show_fast_build_query | not converted: the renderer does not cover plan |
| conformance_list | conformance list | build_queries::show_fast_build_query | prepared where the renderer serves it |
| conformance_plan | conformance plan | build_queries::show_fast_build_query | prepared where the renderer serves it |
| units_plan | units plan | unit_plan::try_public | stays a child: progress or own processes while it runs |
| bench_list | bench list | build_queries::show_fast_build_query,latency::try_run,bench_compare::try_run | prepared where the renderer serves it |
| bench_compare | bench compare | build_queries::show_fast_build_query,latency::try_run,bench_compare::try_run | not converted: records a run and prints from the comparison |
| cache_status | cache status | cache_status::try_run | stays a child: progress or own processes while it runs |
| cache_gc_plan | cache gc | cache_status::try_run | not converted: shares one entry with the real collection |
| cache_verify | cache verify | cache_status::try_run | stays a child: progress or own processes while it runs |
| remote_cache_status | remote-cache status | remote_cache_status::try_run,remote_cache_evidence::try_run | stays a child: progress or own processes while it runs |
| remote_cache_evidence | remote-cache evidence | remote_cache_status::try_run,remote_cache_evidence::try_run | not converted: reads the remote store and reports progress |
| capacity_status | capacity status | capacity_observation::try_run | not converted: its diagnostics are a function pointer used by the capacity runner too |
| leases_status | leases status | leases::try_run | prepared (apply-answers.py) |
| fleet_status | fleet status | rust_change::try_run,fleet::try_run | not converted: the readers crate prints |
| fleet_why_not_ready | fleet why-not-ready | rust_change::try_run,fleet::try_run | not converted: the readers crate prints |
| scheduler_status | scheduler status | scheduler::try_run | prepared (apply-answers.py) |
| service_host | service host | resident::run_status | not converted: the resident status module prints |
| remote_execution_status | remote-execution status | remote_execution_status::try_run | stays a child: progress or own processes while it runs |
| doctor | doctor | doctor::try_run,build_queries::show_fast_build_query | stays a child: progress or own processes while it runs |
| session_status | session status | session::try_run | prepared (apply-answers.py) |
| session_list | session list | session::try_run | prepared (apply-answers.py) |
| claim_list | claim list | claim::try_run | prepared |
| claim_who | claim who | claim::try_run | prepared |
| serve_status | serve status | serve_status::try_run | prepared (apply-answers.py) |
| serve_list | serve list | serve_status::try_run | prepared (apply-answers.py) |
| serve_logs | serve logs | serve_status::try_run | not converted: the log reader and follower share one emitter |
