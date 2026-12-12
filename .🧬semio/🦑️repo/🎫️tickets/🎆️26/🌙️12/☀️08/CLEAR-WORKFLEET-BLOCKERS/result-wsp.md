# Lane WSP result (wave 12/11): repo cargo / test-rust for root-excluded framework crates

## Design found
- Root `Cargo.toml` lists 911 framework crates as members and `exclude`s `🧰️framework`, which is its own Cargo workspace (`🧰️framework/Cargo.toml`, 550 explicit members, e.g. semio-ui-contract-builder with `workspace = "../../../../../.."` = 🧰️framework). Root only holds the rest as non-member path deps, whose dev-dependencies it never resolves (the "unresolved serde_json" / "did not match any packages" class).
- The designed mechanism already exists in the native `repo cargo` ingress: `package_manifest::bind` (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🦀️.rs) rewrites `-p <crate>` into `--manifest-path <crate manifest>` so Cargo resolves the owning workspace. It located crates only through `📋️build-owners.json`, which lists Cargo rows only for owners without a `📋️project.json` beside them: 1054 of 1465 framework manifests (all ui contract crates, surface-paint, tiled-map, plane, ...) are absent, so bind silently fell back to root. That is the systemic hole. There is no generated framework workspace manifest and no per-crate runner needed for them (the pixels runner script convention is only the separate module-owner entry for companions).
- `repo test-rust` already resolves nested workspaces for crate names (TRS fix: `declared_crates`, `testRustWorkspacesV1`); its final `repo cargo ... test -p` run goes through the same `bind`, so the one fix covers both front doors.

## Done
- `package-manifest/🦀️.rs`: `locate` gains a fallback for names with no Cargo owner row: the members of the nested workspaces the root declares in `[workspace] exclude` (non-glob entries; the package of the dir and its explicit non-glob members, read from manifests only when a name is unlisted; ambiguous names stay Cargo's). `workspace_owner` (wasm component profile registration) deliberately stays index-only so unregistered nested workspaces never become a profile refusal.
- Fixture `🧪️tests/🔣️.json`: third tree "nested workspace excluded by the root" with 7 cases (project.json-only member binds, listed member binds, cwd-relative, two members share, nested+root mixed stays, glob member stays, name in two nested workspaces stays).
- Lock-scope error: NOT a tooling bug. `repo dependencies lock --scope <owner>` is the Bun/JS dependency-owner lock; `--scope cargo` names no owner, so `requested.some(scope => no plan)` throws "Declared current lock scope required" (💾️storage/🟦️.ts:1192). Cargo.lock is refreshed by the Cargo lock path automatically (LCK). The message is poor (it does not name the scope) but behaviour is correct; no edit.

## Verified-by
- `repo cargo -- test -p semio-framework-repo-cargo-request --lib package_manifest`: 2 passed (includes the shared vector with the new nested-workspace tree, 7 new cases) - run 20261211T152935136Z-69288-21ml6d.
- `repo cargo -- check --manifest-path <ui contract builder Cargo.toml> -p semio-ui-contract-builder --tests`: exit 0 (lib test compiled, 499 style warnings only; the exact words `bind` now emits) - run 20261211T160529159Z-57043-rmdppw. Before: the root-workspace run of the same `--tests` check never resolved the dev-dependencies (LCK/TRS evidence).
- Second framework crate (semio-framework-async-timer, `--manifest-path ... --tests`) was submitted but still waiting in the host capacity queue after ~25 min; I cancelled it: NOT run.
- NOT verified end to end: `repo cargo -p semio-ui-contract-builder --tests` / `repo test-rust` through the new bind, because the installed native binary predates the change (needs the install).

## Not done
- INSTALL REQUEST filed: the installed native binary predates the fix, so `repo cargo -p <framework crate> --tests` only works after the install.
- surface-paint / tiled-map oracle tests are PNT's (untouched).
