# Cargo Workspace Ownership

The Rust syntax package explicitly selects the repository root workspace, which also lists it as a member. The framework workspace excluded the corresponding root-owned TOML syntax package but did not exclude Rust syntax. Cargo therefore tried to claim Rust syntax as an implicit framework member and rejected the conflicting owner.

Added the Rust syntax package to the framework workspace exclusions, alongside TOML syntax. Before the change, framework locked metadata failed with the wrong-workspace error. Afterward, `cargo metadata --manifest-path 🧰️framework/Cargo.toml --locked --no-deps --format-version 1` succeeded, and `cargo locate-project --manifest-path <rust-syntax-manifest> --workspace --message-format plain` reported the repository root `Cargo.toml`.

`cargo fetch --manifest-path 🧰️framework/Cargo.toml --locked` advanced past workspace validation but failed because the framework `Cargo.lock` requires an update. The offline variant also reported an uncached `parry3d` index entry. No lockfile was changed during this check.

## Lockfile and registered retry

2026-12-04T05:31:01.505Z — The pinned Cargo tool reconciled the framework lockfile. Comparing package records showed exactly one new workspace-path package (semio-framework-rust-syntax 0.1.0) and one new dependency edge from semio-framework-compiler, with no registry version changes. The standalone Cargo fetch then reached the repository’s compiler-ingress refusal during its version probe, so it did not prove a successful fetch. Registered Cargo locked no-deps metadata on the exact framework package manifest exited 0. The stale outer generator run ended 1. The full registered Draw TypeScript target, including its framework generation dependency, was then started from the updated live tree as handle 84171.
