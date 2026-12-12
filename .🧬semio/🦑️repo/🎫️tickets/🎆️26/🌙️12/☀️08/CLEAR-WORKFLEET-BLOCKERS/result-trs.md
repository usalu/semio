# TRS Result (12/11): repo test-rust tooling defects

## Findings (root causes)
1. "Cargo could not describe the workspace test targets" for `semio-ui-scene-plane`: the crate is NOT a member of the root workspace by design. The root `Cargo.toml` lists 911 framework crates, the nested workspace `🧰️framework/Cargo.toml` (declared in the root `[workspace] exclude`) lists 546 others, plane among them (`workspace = "../../../../../../.."` points at it). `declared_crates` (Rust planner + TS twin) mapped crate name to workspace only for excluded directories that have a `[package]`; `🧰️framework/Cargo.toml` is a virtual workspace without one, so it was silently dropped. A crate-name query for plane then never selected the framework workspace, was "unqualified" in the root workspace, and the planner ran `cargo test --workspace --tests --list` over the whole root workspace, which fails/compiles forever (any broken member) and reports discoveryFailed. File-path queries worked because `file_workspace` walks ancestors. So (3) needs no membership change: plane lives in the framework workspace; `cargo test -p` at the root cannot see it, `--manifest-path 🧰️framework/Cargo.toml` can.
2. "Cargo runs only through the native repo binary" (REP, FWV, replica-daemon run 12:14): the TS `repo test-rust` path spawned `repo cargo ...` / `repo tools exec ... cargo metadata` from inside the bun script envelope with the raw inherited environment (script/snapshot private caller variables, no Cargo contract pin). Every other TS caller of native `repo cargo` goes through `nativeCargoEnvironmentV1` (strips `SEMIO_SCRIPT_PROCESS_INVOCATION`, `SEMIO_SOURCE_SNAPSHOT*`, adds `SEMIO_NATIVE_CARGO_CONTRACT_SHA256`); test-rust's `runRepoV1` did not, so the child fell to the TS door whose `cargo` branch refuses with that text, then the follow-up reported discoveryFailed. `repo cargo ... test` typed in a shell is a fresh public caller, hence worked.

## Done
- Rust `🦀️test-rust/🦀️.rs`: `declared_crates` now also maps the explicit (non-glob) `[workspace] members` of every excluded directory to that directory's manifest (package of the directory and members; virtual workspaces included); shared `workspace_list` parser.
- TS twin `🦀️test-rust/🟦️.ts` `testRustDeclaredCratesV1` same; Python oracle `🧪️tests/🐍️.py` `declared` same.
- Fixtures `🧪️tests/🔣️.json`: `n/ws` expectation gains its member; new row `virtual-workspace-lists-its-members` (virtual workspace, trailing slash member, glob member skipped, absent member skipped, duplicate name resolves once).
- TS `🦀️test-rust/⌨️command/🟦️.ts` `runRepoV1`: child env via `nativeCargoEnvironmentV1(environment,{},root)` (fresh public caller, pinned contract).

## Verified
- `repo test-file .../🦀️test-rust/🧪️tests/🟦️.ts`: 22 pass, 0 fail (includes the Python oracle comparison and the new row).
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-test-runner --lib -- test_rust`: 8 passed (declarations vector incl. new row).
- NOT reproduced from a shell: `SEMIO_SOURCE_SNAPSHOT=/x repo cargo ...` still runs natively, so cause 2 is derived from the code contract and the failing run logs (`.cache/f/runs/20261211T130115441Z-58524-yvnuvp`, `...T121417599Z-47142-2z8xkk`), not from a live repro of the refusal; the end-to-end `repo test-rust semio-ui-scene-plane::plane_unit::...` run sat >10 min in the implementation-promotion/capacity queue with no output and was cancelled by me, so the full chain is NOT verified end to end (unit vectors and Rust/TS twins are).

## Not done / notes
- Native `--no-merge` path (`try_run`) already runs as a fresh process; its Rust `declared_crates` fix is in the source but the installed native binary predates it: INSTALL REQUEST filed.
- plane tests may still fail to compile on the lost overlay lane (FWV finding), independent of this fix.
- `repo test-rust` under today's host load spends minutes in capacity waits; that is queueing, not a defect.
