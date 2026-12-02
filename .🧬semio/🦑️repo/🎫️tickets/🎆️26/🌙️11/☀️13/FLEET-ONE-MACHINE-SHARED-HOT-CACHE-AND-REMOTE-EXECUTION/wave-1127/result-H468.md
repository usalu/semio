# Result H468: closed per-plugin Cargo build graph (stage only)

## Problem reproduced (fixture, real cargo nightly-2026-07-20)
Root workspace with members fem, fem-core, util, docx (path dep to a missing dir), store (invalid TOML): `cargo tree -p fem` in the root fails on the unrelated members. Cargo loads every member of the enclosing workspace for any member. A generated workspace elsewhere that lists real member paths fails too ("member of the wrong workspace").

## Design
- `closureV1(root, load, rootManifest)`: transitive closure over `path` dependencies (dependencies, dev-, build-, `[target.*]`; `workspace = true` resolved through root `[workspace.dependencies]`). Reads only directories it reaches; a missing member of the closure is reported in `missing`, never silently dropped.
- `closedWorkspaceV1`: generated root manifest with `cargo-features`, resolver, the root's inheritable tables verbatim (`workspace.package|dependencies|lints`, `profile`, `patch`, `replace`) and exactly the closure as `members`.
- `materializeClosedWorkspaceV1`: mirrors each member as a directory link (junction on Windows, no privilege) at the same root-relative layout, so every relative path and `workspace = true` path stays valid; seeds Cargo.lock from the root lock so versions stay pinned. Unrelated members do not exist in the graph.
- `runClosedCargoV1`: one `cargo <sub> --manifest-path <generated> -p <pkg>` invocation; the receipt (closure digest, manifest digest, members, argv, status) is built from that same call.

## Proof (3 tests pass, bun test, nice 10; tsc --strict clean)
- closure equals the Python oracle (tomllib, uv python 3.12) and a load spy proves only fem, fem-core, shared/util were read.
- a broken path dep inside a closure is reported as missing.
- real cargo: root workspace invocation fails on unrelated docx/store; closed invocation succeeds with docx and store (and a dangling `[workspace.dependencies]` entry) present; receipt argv equals the single spawned argv.

## Not done / not measured
- Warm FEM iteration not measured: repo compile ingress refuses default cargo rustc outside the repo launcher; the test uses `cargo tree` with an explicit rustc. Mirrored sources compile under the generated path, so artifacts are cached per closed workspace (one stable dir per plugin), not shared with root-workspace builds.
- Not wired into the repo run/test operations or the store receipt; follow-up: call `closedWorkspaceV1` from the Rust build tool's invocation, keep generated dir under the cache, and issue the existing receipt from `runClosedCargoV1`.
- Dependencies via `[patch]` path, `package.workspace`, and git/registry-only members are not followed.
