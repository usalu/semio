# Tender native boundary review

Static read-only inspection after the split found no concrete compile blocker in the inspected source. The native crate declares its own kernel aliases and direct dependencies, owns the snapshot and mutation types and root constants, and exports the snapshot limit, viewer helpers and profile helpers used across the new boundary. The component re-exports the former native types and viewer and re-exports profiles through its editor. The large-file test now imports editor-owned helpers from its current parent; the viewer fixture is separately mounted for native and component tests. Hub declares the native workspace member and workspace dependency and its lock file contains the package.

This review did not compile or expand macros and does not establish a successful Cargo build, native tests, or release. The existing Cargo check is authoritative for compilation. No production files were changed.
