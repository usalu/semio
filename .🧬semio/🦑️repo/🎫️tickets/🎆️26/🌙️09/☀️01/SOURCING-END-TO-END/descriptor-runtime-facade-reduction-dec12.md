# Descriptor Runtime Facade Reduction — 2026-12-12

The interpreter runtime now imports the defining kernel, kernel-identity, and SQLite snapshot crates directly. Its test-only root Fault reference now imports its existing diagnostic owner. The facade's previous exports are explicit reexports of those same types; no wrapper, runtime behavior, or feature change was introduced. Both root and Framework lockfiles received only the runtime package dependency-edge replacement. Every replacement has a unique existing local 0.1.0 identity in each lock.

The independent Python tomllib check verifies the real direct paths, package identities and both lock rows. The conservative descriptor path graph now reports 369 reachable local manifests, zero facade paths and no unresolved local paths; before the edit it reported 378. These are static path graphs, not Cargo unit counts or performance measurements. Scoped repository limits passed for the runtime source and manifest.

No Cargo compilation, interpreter execution, or descriptor byte parity was run. The active React attempt will use whichever immutable cut it captures; its receipt must establish whether it includes this change.
