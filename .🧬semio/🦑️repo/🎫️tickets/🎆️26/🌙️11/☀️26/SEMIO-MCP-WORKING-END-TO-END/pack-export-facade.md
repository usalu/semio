# Snapshot Pack Export Facade

The I/O facade re-exported `OriginalSnapshotPackContiguous`, which the actual exporter does not define and no Rust consumer references. Removed that name only. The existing paid paged output, transfer and retirement behavior is unchanged.

A neutral export fixture checked with SQLite failed before the edit and passes after it, confirming that the four remaining exported types are defined by the actual owner. No native compile was started; the live launcher retry will verify the compiler graph.
