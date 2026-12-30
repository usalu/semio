# 🦀 ab inherited dependency scan

Read-only `workspace-inheritance-audit.py` inspected the 144 Cargo.toml writes in the six ab stage descriptors against `/Users/ueli/.l/3f08/pool-0` using Python tomllib. Run `20261229T170423985Z-2041-fhyvie` found 131 manifests with inherited workspace dependencies, four nearest workspace owners (BIM model, PDF, DXF and semio artifact roots), zero missing inherited dependency keys and zero parse/read errors. It checks normal/dev/build and target-specific dependency tables and follows an explicit `package.workspace` path within the overlay. No actionable missing key was found in that scope.

This is not Cargo workspace membership or resolution: nearest ancestor is an approximation, it does not enumerate untouched members, workspace glob exclusions, nested ownership subtleties, inherited package fields, target activation, config, features, lockfiles or registry behavior. Neither overlay nor live inputs were held against concurrent mutation during the read; it is a point-in-time diagnostic, not evidence for landing. No Cargo invocation, overlay mutation or heavy scan was performed.

## Extended nearby scope

Run `20261229T170501210Z-3707-rptk9s` additionally checked existing literal members of `✏️s/Cargo.toml` and all Cargo.toml files under Block and Puzzle subtrees, without following directory symlinks. It visited 6,336 directories, was not truncated by its 8-second/12,000-directory bound, and checked 366 distinct manifests: 338 inherited workspace dependencies across 13 approximated owners. Missing keys: zero; parse/read errors: zero. Glob members outside these two subtrees and actual Cargo membership remain outside this static check; the prior limitations and no-Cargo/no-mutation caveats remain.
