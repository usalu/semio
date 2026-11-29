# 🔗 Tests-05 Split Dependency Repair

## Scope
Rust sources under `🧰️framework` referencing `semio_plugin_tests_05_4` (and `semio_plugin_tests_05_5`) were mapped to the companion crates that mount them. The mounting happens via `#[path]` in each crate's `🦀️.rs` root and `[[test]]` path entries in its `Cargo.toml`. The scan is `scan-tests05-deps.py` in this ticket folder.

## Finding
Three crates transitively compile sources that reference `semio_plugin_tests_05_4` without declaring the dependency:

| Crate | Cargo.toml | Added |
|---|---|---|
| `semio-plugin-tests-08` | `🧷️companions/🍓️tests-08/📦️packages/🦀️rust/Cargo.toml` | `semio-plugin-tests-05-4` (dev-dependencies) |
| `semio-plugin-tests-mounted-grant` | `🧷️companions/🪜️tests-mounted-grant/📦️packages/🦀️rust/Cargo.toml` | `semio-plugin-tests-05-4` (dev-dependencies) |
| `semio-plugin-tests-12-2` | `🧷️companions/🪝️tests-12-2/📦️packages/🦀️rust/Cargo.toml` | `semio-plugin-tests-05-4` (dev-dependencies) |

Entry added, same style as `semio-plugin-tests-14-2`:
`semio-plugin-tests-05-4 = { path = "../../../🥬️tests-05-4/📦️packages/🦀️rust", features = ["artifact-app-testing"] }`
The path resolves to an existing `Cargo.toml` (checked with `ls`). Re-scan after the edit reports no missing dependencies.

All other crates referencing 05-4 (tests-10, tests-11-2, tests-16, tests-09-2, tests-14-2) already declared it. `semio-plugin-tests-05-4` itself declares `05-5`.

## Compile Result
Command: `cargo test -j 2 -p <crate> --no-run` with the requested env, run from the repo-root workspace (the companion crates are members of `/Users/ueli/Documents/semio/Cargo.toml`, not of `🧰️framework/Cargo.toml`, which excludes them).

| Crate | Result |
|---|---|
| `semio-plugin-tests-mounted-grant` | Compiles (exit 0). Only warnings, including an unused `semio_plugin_tests_05` import. |
| `semio-plugin-tests-08` | Fails (exit 101) with unrelated errors: `ArtifactChildRead`, `ArtifactChildSnapshotOwner`, `CHILD_CONTENT_ID_BYTES` not found in `store`. No tests-05 dependency error. |
| `semio-plugin-tests-12-2` | Fails (exit 101) with unrelated errors: `retained_command` not found in `crate`, `COMPOSITION_MAINTENANCE_GRANT`, `FrameworkSetSelectionModeJob` not found. No tests-05 dependency error. |

The two failures are pre-existing unrelated errors in other parts of the framework and were not fixed, per the instructions.

## Cleanup
`/Users/ueli/t/src-deps` deleted after the compile runs. Compile logs and scan output were removed from `🗑️generated`.
