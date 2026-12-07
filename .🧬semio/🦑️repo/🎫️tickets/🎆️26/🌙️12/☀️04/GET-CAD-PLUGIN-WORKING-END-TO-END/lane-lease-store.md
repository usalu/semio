# Lane lease store

## Problem
A nested `repo run` inside a snapshot lane (`~/.l/<id>/s/repo-N`) derived its lease store from the lane root. The lane is a link farm: `.cache/b/l/m` (and `.cache/f/*`) are symbolic links into the live machine state, so `databasePath` refused the linked database (`Invalid resource lease database ... symbolic link`). The refusal is correct and stays.

## Fix (final)
First attempt (a resolver inside `repositoryLeaseDirectoryV1` only) was too narrow: a nested `repo leases status` in a lane still printed the lane's own `.cache/b/l/m/data`, because `repo leases`, the graph lease directory and the cache partitions each derive the path through `machinePathV1`, the one place that knows where machine state lives. The resolution now lives there:
- Schema (`🏠️machine-state/🧬️schema/🔣️.json`): `shared.liveRootEnvironment` (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`) and `shared.prefixes` (`.cache/b/l`).
- TypeScript (`🏠️machine-state/🟦️.ts`): `machineSharedRootV1` and `machinePathV1` root such a path at the live root when it is absolute and canonical.
- Rust twin (`🏠️machine-state/🦀️.rs`): `shared_root`, called by `path`, driven by the same schema declaration.
- `repositoryLeaseDirectoryV1` is unchanged (the `repositoryLeaseRootV1` helper was removed); `databasePath` and its symbolic-link refusal are untouched.
- `join(store,"leases")` in the command configuration derives from `SEMIO_COMMAND_STORE` or the configuration file, not from the lane root, so it was left alone.

## Tests
- Shared language-agnostic cases `🏠️machine-state/🧪️tests/🧫️fixtures/shared.json` (lane, none, empty, relative, non-canonical, outside prefix, prefix itself, sibling prefix): TypeScript `📥️opening/🧪️tests/🛣️lane-root/🟦️.ts` (plus an independent Python reading) and the Rust test `shared_store_root_vectors`.
- `📥️opening/🧪️tests/🪆️nested/🟦️.ts`: end to end. The test file runs inside a snapshot lane and spawns a nested `repo leases status`; it must exit 0, not mention `Invalid resource lease database`, and report `Leases in <live root>` (proving the variable reaches the nested repo and the live store is used). Log: `🗑️generated/e2e.log`, `🗑️generated/e2e2.log`.
- `🏠️machine-state/🧪️tests/🟦️.ts` made hermetic against the live-root variable.

## Rust parity and compatibility
`shared_root` in `🏠️machine-state/🦀️.rs` reads `shared.liveRootEnvironment` and `shared.prefixes` from the same schema as TypeScript and is called by `path`; it depends only on the schema, `normalize` and the injected environment closure, so it survives the module becoming its own library crate. Test `shared_store_root_vectors` consumes `🧪️tests/🧫️fixtures/shared.json`, the same cases as the TypeScript test.
Rust run status: the module is `#[path]`-included, so it runs through an including crate; the dashboard daemon crate failed before compiling (source boundary 307477 of 262144 bytes, another agent is splitting it); the run through `repo-cli` is recorded below.
Rust run result: `repo test-file -- repo-cli/🦀️.rs` is refused with exit 2 ("Could not verify a Cargo test target": the CLI root is a binary, not a test target; log `🗑️generated/rs3.log`); the daemon crate run failed on its source boundary. `shared_store_root_vectors` is therefore written and shares its cases with the TypeScript test (9 pass) but has not been executed; run it through the machine-state library crate once the split lands (`repo test-file -- <crate root>` or `repo test -p <crate>`).
