# Snapshot Read Test Dependency Closure

The dedicated snapshot-source-handback target was admitted, but its Cargo unit plan contained 405 units and compiled unrelated OS and UI packages. The live attempt is bound to source seal dba14d50c470. It still uses the original dependency graph.

An audit followed 26 Rust files from the snapshot-read library and the three integration target roots, including explicit path modules under the Store. It found no source references to the OS I/O, artifact-reference, or trace-memory-testing development dependencies. The Store registry birth test does directly use the Job test kit, so that dependency is required.

Removed the three unused entries from the snapshot-read manifest and only its affected entry in the framework lockfile. The manifest's normal dependencies are identical. The scoped limits check reported no lockfile mismatch. It still reports the pre-existing oversized library-test host at 308,663 bytes and 37 files. The dedicated handback target passed source admission earlier on its original seal.

A fresh target plan and native run are required to measure the reduced closure and verify the edited manifest. No speedup is claimed from the source audit alone.

The managed retest source-admission plan on seal `8bc0cba26c0a` counted 115 units, a reduction of 290 from the earlier 405-unit plan. This measures planned compiler units. The cache-reusing test run is still in progress, so elapsed-time speedup and runtime outcome remain open.

The managed retest finished with two passes and zero failures on `8bc0cba26c0a`. It covered exact registered SnapshotRead lease handback and factory-owned source authority with controlled retirement. Cargo reported 13 compiled units for this run and 4 minutes 39 seconds from Cargo start to completion. The four live source and target files in the feature comparison match the seal. The build reported unrelated post-seal worktree changes, so its native verdict remains bound to that snapshot.
