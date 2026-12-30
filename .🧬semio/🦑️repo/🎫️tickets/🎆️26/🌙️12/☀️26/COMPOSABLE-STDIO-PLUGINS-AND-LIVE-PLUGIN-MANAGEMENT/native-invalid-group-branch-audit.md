# Native invalid group branch isolation

For reload, group selection can include a resident owner whose source entry has disappeared. `native_plugin_load_plan` excludes selected resident entries on reload, so the withdrawn owner has no candidate graph row. `native_store_group_safe_ids` partitions only explicit Store failures; `apply_native_plugin_selection` then applies `order_plugin_group` and `resolve_load_order` to the combined selected closure using `?`. A missing, cyclic or version-invalid branch can therefore reject healthy independent branches. The per-root fallback in `native_plugin_load_closure` is used for preflight/witness construction, not final admission.

Partition unavailable or invalid roots and their related incumbent/candidate dependency closures before retirement; retain old residents for refused branches, recompute surviving required closure, validate the resulting full resident graph and exact version pins, and preserve atomic authority checks. Include withdrawn resident plus healthy independent root, missing and cyclic dependencies, version mismatch, and shared prerequisite cases. Existing native group cases in plugins-chat and shared frame-worker group fixtures are the nearest neutral/Rust test seams; browser partial admission is a related planner, not an identical native contract.

Read-only source inspection; no builds or runtime changes.
