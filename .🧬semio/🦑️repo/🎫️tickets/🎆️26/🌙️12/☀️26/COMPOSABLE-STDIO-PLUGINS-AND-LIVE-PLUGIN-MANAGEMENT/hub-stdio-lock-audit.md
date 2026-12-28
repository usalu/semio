# Hub stdio workspace and lock audit

The Hub stdio tree contains 156 Cargo manifests, all listed as Hub workspace members and all with corresponding package entries in Hub Cargo.lock. A direct comparison of dependency names in each manifest against its corresponding lock entry found no missing or extra dependencies, accounting for the `pack` package alias. The restored documents library and component are included.

This is a static name-level audit, not a Cargo resolution or version compatibility check. It cannot establish that `cargo check --locked` succeeds or detect all transitive dependency resolution differences.
