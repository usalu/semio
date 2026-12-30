# XLSX mutations source budget and workbook selection

The mutation planner's incremental array creation preview moved into the existing array-metadata crate behind a payload and planning interface. The original concrete mutation and public preview alias remain in the mutations crate. Canonical planner size fell from 110,360 to approximately 94,800 bytes; the held source count predicts approximately 9.8 KB of remaining budget. The existing dependency edge required no manifest or lock change.

The workbook-selection declarations referenced two missing owners. No current Rust caller beyond the snapshot reexports exposed their former methods. New bounded cursors select workbook metadata children and exact content-type override paths. Focused laws exercise single-unit progress, namespaces, source identity, and OPC resolution. Compilation and tests await shared lock repair.

The relationship-owner module was restored from the earlier cell-address source. Its suffix search is public because the extracted shared-string-table caller is in a separate crate. Existing bounded selection tests cover these cursors; execution remains pending.
