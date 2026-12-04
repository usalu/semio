ready to land: /Users/ueli/semio-wave-sp/1203/RM1/stage

# RM1: split repo-mcp into domain crates

Baseline refusal (live, `repo cargo check -p semio-framework-repo-cli-verbs --lib`): "Rust crate semio-framework-repo-mcp exceeds its source boundary before the compiler: 15 of 32 files, 396784 of 262144 bytes". The dead 655360-byte `unitLimits` row in `caching/policy.json` is removed (it never applied).

## Crates (source-closure bytes)

| crate | before | after | share of 262144 |
|---|---|---|---|
| semio-framework-repo-mcp (protocol, event log, session, tasks, routing) | 396784 | 87292 | 33% |
| semio-framework-repo-mcp-repository (path/ticket pages, schemas, descriptions) | in mcp | 72440 | 27% |
| semio-framework-repo-mcp-build-surface (surface, fleet, policy, invocation, build.rs 40685) | in mcp | 90458 | 34% |
| semio-framework-repo-mcp-build-runner (+ process) | in mcp | 20164 | 7% |
| semio-framework-repo-mcp-stdio (entrypoint + client-roots) | in mcp | 17050 | 6% |
| semio-framework-repo-build-operations (catalogue const only) | in mcp | 216832 | 82% |

Flag: build-operations is data (`🔣️catalog.json`, 216333 B); it cannot shrink without splitting the catalogue itself. build-surface takes it as a build-dependency const so build.rs stays small.

## Changes
Real module ownership, no `#[path]` beyond own subdirectories, no re-exports. Dependents updated: cli, repo-cli verbs (drops core), mcp-verb, entrypoints, ticket/path pages. Root Cargo.toml members, Cargo.lock, build-owners, new project.json files. `invocation` moved to build-surface (orphan rule for `impl BuildTool`).

## Proof status (honest)
- Compiler proof NOT obtained: every `repo cargo` run waited 20+ min at `door.capacity` (scheduler lock holders by pid, load 50-90, cache volume short of its 16 GiB floor); jobs were stopped, no compile errors seen, none ruled out.
- Interim proof: byte/file arithmetic above, explicit-import rewrite of all `use super::*`/glob paths, probe crate for dependents' `use` paths, static API-presence sweep of items made `pub`, longest path 131 chars.
- `repo limits` skips ticket paths (0 files), so admission per crate must be run after landing, then `repo cargo check -p semio-framework-repo-cli-verbs`. Expect possible small import fixes (e.g. client-roots tests use `super::*`).
