# Mutation source authority anchor after the workspace split (2026-12-08)

## Peer target layout (as observed, undocumented in tickets)
- Root `package.json`, `bun.lock`, `nx.json`, `Cargo.toml` etc. deleted. Root keeps `📋️project.json` (name `workspace`), `📋️build-owners.json` (root registry, listed in the checkout-snapshot root files), `🔒️dependencies.json`.
- Per-scope Cargo workspaces: `🧰️framework/Cargo.toml`, `🌎️hub/Cargo.toml`, `🎓️teaching/Cargo.toml`, new `✏️s/Cargo.toml` (08:15). `🌎️hub`, `🎓️teaching`, `🏢️semio-tech` keep their own `package.json`; `🧰️framework` and `✏️s` have none. No `semio.mutationSourceAuthority.workspaceRoot` delegation exists in any file any more.
- No ticket documents the design; the only repo-wide singleton markers are `📋️build-owners.json` + `📋️project.json` at the root.
- Plugin trees (stdio, raster, ...) are being emptied and repopulated; `🌎️hub/Cargo.toml:681` still path-depends on `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📦️packages/🦀️rust` while repo cargo preflight demands `.../🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📦️packages/🦀️rust/Cargo.toml`.

## Change
Anchor = nearest ancestor with regular `📋️build-owners.json` beside regular `📋️project.json` (no JSON parse, no package.json, no delegation, no fallback). Build-owners without project.json, or symlinked/non-regular markers, are refusals. A crate-level `📋️project.json` or nested `package.json` is never an anchor. All four scopes sit under that one root, so every derive user resolves the same workspace-relative locators.

## Files changed (derive, all under `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/`)
- `🔖️mutation-source-authority/🦀️.rs` (anchor + docstrings, delegation removed)
- `🧪️tests/🦀️.rs`, `🧪️tests/🔬️mutation-source-authority/🦀️.rs`, `🧪️tests/🔬️mutation-aggregate-source-authority/🦀️.rs`, `🧪️tests/🔬️mandatory-mutations/🦀️.rs`
- `🧪️tests/🧫️fixtures/🛂️mutation-source-authority/🔣️.json` (3 delegation cases removed; `lockfile-nested-anchor` -> `nested-crate-project-is-not-an-anchor` accepted; new `package-json-workspace-is-not-an-anchor` refused)

## Not done / follow-ups
- TS twin not updated: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts` (`deriveWorkspaceRootV1`, `deriveMarkersV1`, decline text) and its test `🧪️tests/🗺️paths/🟦️.ts` still use package.json + delegation; offload will decline derive users until moved to the same markers.
- Other package.json-based roots (peer's): `🏠️workspace/🦀️.rs` + `🟦️.ts`, registry `workspace_root_above`, `os-run` `is_repository_root`, `semio_framework_test_fixtures::repo_root!`.
- `[package] workspace = "../../../../../../../.."` in the derive crate (and ~1300 others) still points at the deleted root Cargo.toml (framework is 7 levels up); peer's mass edit.
- Tests NOT run: `repo cargo ... test -p semio-os-kernel-dsl-derive --lib` (manifest `🧰️framework/Cargo.toml`) fails before compiling: missing stdio path dependency manifest (above). The raster/stdio mutation-leaves compile also not run (raster `Cargo.toml` and stdio trees currently empty). Nothing verified by execution.
- No `repo-mcp:install` run; one is not needed for this Rust-only change (the derive is compiled by cargo), though the offload TS twin would need it if the repo daemon caches it.
