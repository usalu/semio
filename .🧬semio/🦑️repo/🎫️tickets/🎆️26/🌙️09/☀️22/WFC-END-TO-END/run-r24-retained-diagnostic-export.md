# Retained diagnostic exports

Grid2D browser run 20261220T190316303Z-1715-dqs0gi advanced into component compilation and failed E0432 in semio-framework-replication: its package root imports RetainedDiagnosticList, RetainedDiagnosticPart and TextReadView from semio-framework-replication-retained. The inner retained module already publicly exported these existing types, but the retained crate package root omitted them.

The latest exact-path put found across mounted journals is g1-m04 HLC 1797768197730-000052-g1-m04 in /Volumes/semio-store/v1/origins/g1-m04/segments/000000000126.jsonl. Its verified 2,112-byte blob SHA-256 6815b21549eff0a9c83fa29d145520a98a2ddaf5704b03c3481e56ee566a9f73 differs from the old live root SHA e51d12057de4f5fc4831cdc38b9544dd6ed3ab0cb8faf0633e53e42b4646f9cc only by those three root reexports. The old live hash and published blob hash were rechecked immediately before restoring the exact published bytes. No dependency or lock changed.

Python regex source oracle failed before recovery (run 20261220T191536487Z-36564-w4oro7) and passed afterward (run 20261220T191606278Z-38103-1yl1a6). It verifies named inner and outer exports, not Rust compilation. Scoped repo limits reported zero over. The parent owns a fresh browser/native compiler verdict.
