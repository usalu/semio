# 🔤️ Rust names that are asked for and not defined (31 December, from 13:41)

Read with change-sets' `rust-names.py` so far: 24 findings in the hub, 17 in the framework's products. **Still being read at 13:54: the framework's modules and ✏️s.** "Not judged" are many thousands (macros, outside crates). None of the framework files behind the hub's findings changed since 06:25.

- **In product code:** `agent_mode_target` (mend in name-mends-1), `IconExportAssemblyFault` and `…Work` (used nowhere; mend in renderer-mends-2), `suppressed_dependency_owners` (needs its author, see `for-the-author-on-g1-m11-2026-12-31.md`), `semio_framework_pack` in the acoustic component (mend in acoustic-names-pack).
- **Not real:** four `__semio_dispatch_…` names, which macros create.
- **All others stand in tests,** most of them calls with an old number of arguments (`parse_document_pack`, `poll_kernel`, `plugin_render`, `plugin_create_app_with_id`).
