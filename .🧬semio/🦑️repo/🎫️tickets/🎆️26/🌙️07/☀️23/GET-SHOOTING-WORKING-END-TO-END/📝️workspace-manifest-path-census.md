# Workspace manifest path census

Run `20261227T140247590Z-39074-z085yj` used the ticket's `workspace-manifest-path-census.py`, Python's TOML parser, and the live root, Hub and framework workspace manifests. It recursively examined 3,485 reachable manifests, literal workspace members and globs, workspace dependency declarations, and ordinary, build, dev and target-specific local path dependencies.

Exactly one missing path was reported: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧩️worksheet-primitives/📦️packages/🦀️rust`, declared by the inferences package as `semio-s-artifact-stdio-xlsx-base-worksheet-primitives`. Another agent owns its recovery. The scan had no unmatched workspace glob or TOML parse error.

This is a non-custodied live-tree observation, not Cargo metadata or dependency/feature resolution, a test of Rust module sources, or a guarantee about a later immutable capture. It examines declared paths even if a particular target or optional dependency is not selected. No product files, lockfiles, services or builds were modified.

After exact peer recovery, the same advisory resolved 3,486 live manifests, with zero missing paths, unmatched workspace globs, or TOML parse failures (`20261227T140740625Z-51433-k1zdb6`). The managed compiler snapshot still verifies and settles its own captured lock.
