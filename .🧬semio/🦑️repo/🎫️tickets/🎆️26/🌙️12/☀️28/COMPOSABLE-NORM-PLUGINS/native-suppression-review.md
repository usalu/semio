# Native group suppression review

Explicit group selection must allow a previously unloaded source-scoped member to be acquired again. Unselected suppressed prerequisites and foreign residents remain refused. Acquisition failures are added to the foreign set before replanning; ownership suppression is restored only during successful publication, so failed and cancelled operations retain suppression.

The portable planning cases cover explicit roots, selected prerequisites, foreign collisions, acquisition failure, and unselected suppressed prerequisites. The independent SQLite recursive-query oracle checks the expected admitted roots for those cases. The native Rust test is `native_hub_group_plans_portable_source_bound_cases` in `📇️native-hub-group/🧪️tests/🦀️.rs`; it has not been run as part of this review. The planner parsed successfully with rustfmt.

React's group intent passes selected IDs to its suppression gate and clears suppression after commit. WGPU similarly exempts selected IDs from the source-scoped prerequisite check and clears them after commit. Static inspection did not establish the same defect in either path.
