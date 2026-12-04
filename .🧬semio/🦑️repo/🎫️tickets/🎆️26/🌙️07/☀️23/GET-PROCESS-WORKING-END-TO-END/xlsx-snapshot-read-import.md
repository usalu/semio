# XLSX Snapshot Read Import

The Demonstrator dependency compile reported E0433 in XLSX inference scratch selection: `store::os_store::snapshot_read::SnapshotRead` referenced an undeclared crate alias. The inference package already directly declares `semio-os-kernel`; its crate root aliases that dependency as `protocol`, not `store`. The import now names `semio_os_kernel` directly. The kernel exposes `os_store`, whose snapshot-read module reexports the Store read types.

A small isolated rustc contract reproduced E0433 using the actual original import and passed with the corrected import against a stub of the declared kernel namespace. The check used temporary files under this ticket and did not touch the shared Cargo target. It verifies import resolution, not the full XLSX package; a fresh actual build remains necessary.
