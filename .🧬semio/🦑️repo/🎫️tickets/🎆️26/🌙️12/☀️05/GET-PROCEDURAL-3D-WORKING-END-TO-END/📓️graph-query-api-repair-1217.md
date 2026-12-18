# Graph Query API Repair

The current `read_task_plan` interface takes an `execute: bool`, and its implementation includes task declarations only for execution. The query now supplies its existing `executing = !plan.dry_run` value. The stale-for-output diagnostic predicate lives at the graph generation reader crate root, not in `public_catalogue`; the graph projection facade reexports the same non-consuming predicate and the query uses it for the existing exact-reason reseal condition. The reader's existing test checks that reason and the non-consuming behavior.

Rustfmt parsed all three edited files and reported formatting differences. `repo limits` reported one pre-existing `eprintln` debug policy finding at queries root line 35, with no source boundary finding. No typecheck or heavy test was run.
