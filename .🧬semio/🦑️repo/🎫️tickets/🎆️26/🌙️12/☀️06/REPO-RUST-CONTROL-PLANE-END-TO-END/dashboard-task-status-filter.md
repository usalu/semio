# Dashboard task status filtering

The Overview accepts exact, case-insensitive `status=` selectors together with `worker=` and free-text terms. The filter uses the status shown by the Overview for each row, including `ready` for a task with a ready address and `unobserved` for an agent job whose running observation is stale. English and German share the same selector values. The filter field shows an example, and Keyboard Help lists the full set of values.

The terminal law drives the filter with keyboard input and paste in both locales. A language-neutral fixture covers 13 queries, including compound selectors, exact matching, the ready and stale states, and a task whose name contains a misleading status. The independent [SQLite oracle](dashboard-task-filter-oracle.py) reproduced all 13 sets of result IDs. The scoped whitespace and source-limit checks passed. Tree-sitter and the pinned Rustfmt parsed all three changed Rust source files without errors.

The local `repo test-rust` requests for the new law and existing retained-task text filter were stopped before compilation by the Cargo disk gate. The host had 6.6–7.0 GiB free against an 8.0 GiB minimum. The fleet test-file attempts found no ready Darwin ARM64 or Linux x64 checkout.

The shared Rust cache contains dependency artifacts such as Serde and the locale library. It has no compiled dashboard crate artifacts needed to link the terminal law. The status predicate is part of the private Overview projection, so an isolated Rust harness would have to replace the dashboard integration with test doubles.

After disk space recovered, the MCP retry timed out at its five-minute limit while waiting for memory. The grouped CLI retry compiled the production dashboard terminal library and reached the new law. The test used the wrong name for the Escape key enum variant, which has been corrected to `Key::Esc`. The corrected pair ran through the CLI using the same warm Cargo lane. The named laws `task_status_filters_match_exact_lifecycle_in_both_languages` and `retained_task_filter_reports_exact_ids_and_key_timings` both passed. Libtest reported 2 passed, 0 failed and 137 filtered out.
