# Retained post-publication custody

The original retained producer stores work in `Box<dyn ArtifactCommandWork<_>>`. The retained driver calls `needs_after_publish` on that box to select `AfterPublish`, then calls `after_publish` through the same box. The box implementation previously inherited the trait defaults instead of forwarding either call, so inner work requesting post-publication settlement was reported complete immediately. The box now forwards both callbacks to the original inner work. This fixes the active generic retained path, including consumers that hold proof or source owners after publication; it is a prerequisite for any Stock export work requiring such settlement.

The neutral fixture specifies a required two-turn pending/complete settlement. A Rust law explicitly invokes the boxed trait implementation with a funded fixture caller and checks the inner callback and exact count. The independent lodash oracle passed. `repo test-file --dry-run` selects `semio-plugin-tests-14-2`; `repo limits` reported no overages. Rust execution remains deferred while the native build runs.

StockCsvRun itself is still not mounted: its exact source-bound funded geometry evaluator and active-definition lease remain missing. This fix does not claim that a Stock export action is available.
