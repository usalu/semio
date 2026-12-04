# Snapshot Read Test Dependency Closure

The dedicated snapshot-source-handback target was admitted, but its Cargo unit plan contained 405 units and compiled unrelated OS and UI packages. The live attempt is bound to source seal dba14d50c470. It still uses the original dependency graph.

An audit followed 26 Rust files from the snapshot-read library and the three integration target roots, including explicit path modules under the Store. It found no source references to the OS I/O, artifact-reference, or trace-memory-testing development dependencies. The Store registry birth test does directly use the Job test kit, so that dependency is required.

Removed the three unused entries from the snapshot-read manifest and only its affected entry in the framework lockfile. The manifest's normal dependencies are identical. The scoped limits check reported no lockfile mismatch. It still reports the pre-existing oversized library-test host at 308,663 bytes and 37 files. The dedicated handback target passed source admission earlier on its original seal.

A fresh target plan and native run are required to measure the reduced closure and verify the edited manifest. No speedup is claimed from the source audit alone.
