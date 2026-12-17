# Typecheck planning budget: active work apart from waiting (CRT, DRAFT, uncompiled Rust)
Apply after FLIGHT 89 LANDED, in this order, then `repo cargo check` of semio-framework-repo-typecheck-command and test `the_local_budget_counts_active_work_and_reports_waiting`:
1. trace.rs.diff -> 🧰️framework/🔨️modules/⏱️trace/🦀️.rs (exposes the existing orphan turn-time module with `thread_cpu_time`; it has its own tests in ⏲️turn-time/🧪️tests)
2. Cargo.toml.diff -> 🔬️typecheck/⌨️command/📦️packages/🦀️rust/Cargo.toml (workspace dep semio-framework-trace exists in root Cargo.toml:1301)
3. local.rs.diff -> 🔬️typecheck/🏃️local/🦀️.rs ; texts.json.diff -> 🔬️typecheck/📖️texts/🔣️.json (planner.timeout gets {waiting}, en/de)
4. delete 🏃️local/🧪️tests/phase-budget.json and the old TS test "local planning time excludes host admission and compiler service time" (the new vectors active-budget.json and TS test are already live and green).
Rule: the 600 s counts CPU time of the planning thread; time starved by load, waiting for promotions/resources or in service calls is waiting and reported in the refusal; the wall is still bounded by workflowBudgetMs.
