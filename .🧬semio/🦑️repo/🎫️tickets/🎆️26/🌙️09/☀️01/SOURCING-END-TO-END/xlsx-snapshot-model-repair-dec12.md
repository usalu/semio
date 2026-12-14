# XLSX Snapshot Model Repair — 2026-12-12

The existing snapshot model source had no package manifest or XLSX workspace registration. Its seven direct mounts and six recursively mounted production files exist. The new package manifest declares the 14 directly referenced first-party packages, and the XLSX workspace now registers the package and its workspace dependency.

The existing lock already contained a unique path-source version 0.1.0 identity for every one of those dependencies. Each was already an ordinary default-feature dependency of the existing base model. The only lock changes are the snapshot package's exact dependency row and the base model's edge to it. No unrelated lock row was changed, and the lock was not regenerated.

Validation:

- Before repair, the scoped limit check reported the missing workspace declaration and model lock dependency. After repair, `repo limits` passed for both manifests (two manifests and two compile units) and for the snapshot source (one file and one compile unit).
- `xlsx-snapshot-manifest-check-dec12.py` uses Python's independent TOML parser to check the package, workspace membership and dependency path, all 14 dependency identities, the exact lock row, and model edge. It passed under `repo tools exec --light`.
- `xlsx-snapshot-lock-census-dec12.py` independently confirmed the unique existing 0.1.0 path identities. A conservative static path graph traversed 567 manifests without a missing local path or a cycle back to the snapshot package. It does not resolve Cargo features or registry edges.

No Cargo resolver, compilation, or runtime verification was performed. Other XLSX workspace packages remain incomplete; full workspace lock regeneration was therefore not attempted. The generated logs remain under this active ticket's generated directory.
