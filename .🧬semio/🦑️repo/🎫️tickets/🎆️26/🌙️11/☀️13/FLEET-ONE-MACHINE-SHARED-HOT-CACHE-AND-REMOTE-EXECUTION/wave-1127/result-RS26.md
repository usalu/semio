ready to land: RM1f (/Users/ueli/semio-wave-sp/1203/RM1/stage), RT1c (/Users/ueli/semio-wave-sp/1203/RT1/stage, chained on RM1f), F2ac (/Users/ueli/semio-wave-sp/1203/F2/stage-a). Precheck prints OK for all three.

# RS26 restage (12/04 21:50)

## RM1e -> RM1f
- Live gained a build-activity observer (`BuildObserver`, `BuildActivity`, `BuildActivityOutcome`; `observer` argument on `register_build_tools_root`, `serve_workspace`, `serve_client_workspace`; progress callback `Option<&str>` in `process::run`; `--` for remote invocations; `pub(crate) remote` on `BuildTool`) while the stage was moving the same files into crates. No queued stage held those bytes, so no chain base: 3-way merged.
- Moved files: live's edits to `🏃️process` and `🧷️invocation` carried onto their new homes (`build-runner/🏃️process`, `build-surface/🧷️invocation`); bases of the deleted paths updated.
- `build-runner` crate: observer types and plumbing kept; `register_build_tools_root` is `pub` (cross-crate) with the `observer` argument.
- `stdio` crate: `serve_workspace` and `serve_client_workspace` pass the observer; the stage's crate re-exports `BuildActivity`, `BuildActivityOutcome`, `BuildObserver` explicitly (the core `mcp` crate keeps none of the build items).
- cli entrypoint: live's observer closure now names `semio_framework_repo_mcp_stdio::{BuildActivity, BuildActivityOutcome, BuildObserver}`.
- `build-surface`: `BuildTool::remote` made `pub` (live's new field was `pub(crate)`; the runner crate reads it).
- Proof: pinned nightly `cargo check --lib --tests` on mcp, repository, build-surface, build-runner, stdio: clean (one existing unused-qualification warning). Tests: all pass. The cli crates (entrypoint, repo-cli, mcp-verb) are NOT compiled: they need the full workspace; checked by rustfmt parse and a by-hand review of every `semio_framework_repo_mcp*` path.
  Overlay: a mini workspace of the mcp module (live + stage), the hash crate, and a stub `build-catalogue` (only `JSON`) because the real one pulls the validator closure.

## RT1b -> RT1c
- Chain: RM1f changed four files RT1 stacks on (cli entrypoint, build-surface, build-runner, stdio entrypoint). Re-based: RT1's tree 3-way merged from the old RM1e tree onto RM1f's, base := RM1f's tree file. stdio entrypoint hand-resolved: `workspace_server(.., observer)` calls `register_build_tools_root(.., observer)`; `registered_routes` passes `None`.
- Real conflict: live `🧭️repo-cli/🦀️.rs` gained many mods and fns at the same spot. Rebuilt as live plus the stage's intent (`route_inventory` mod, placed after `build_queries`). Base = live.
- `after` stays `RM1f,SR2e` (declared chain).
- Proof: same `cargo check --lib --tests` plus tests on the mcp crates with RM1f and RT1c layered: clean, all pass (routing and unit tests included). Cli crates not compiled (see above); `route-inventory` calls `semio_framework_repo_mcp_stdio::registered_routes`, which exists.

## F2ab -> F2ac
- Live already has a derive-root crate (created 19:27 today, nobody depends on it, 4 deps and a package-local `🦀️.rs` with 14 re-exports). The stage's crate is the F2 design (all items an expansion names, schema `🔣️.json`, expansion test), so it replaces live's: `Cargo.toml` rebuilt on live's bytes as base, and live's stray `📦️packages/🦀️rust/🦀️.rs` deleted (the stage's lib is the module-dir `🦀️.rs`). The extra `value_codec` re-export of live's copy is dropped (used nowhere).
- Dropped from the stage: `🧰️framework/Cargo.toml` (live already lists the member; merging would have added it twice) and the `📋️project.json` (same content as live, formatting only).
- Proof: `cargo check` of `semio-framework-value-derive-root` on the 133-crate closure from live plus the stage: clean. The expansion test target does not compile (24 x "cannot find `semio_framework_value` in the crate root"): the derive crate still emits the facade path until F2d lands. This is the stage order, not this change.

## Observed, not mine
- Currently red in the precheck, other lanes: LR1 (no-base), H445A1c, H445Bc, H447c, F2b5b, F2b8b. F2b5b/F2b8b bases are live-based, so live edits caused them.
- A peer is still editing `🔌️mcp` (process 21:07, build-surface assets 20:58). Re-run the precheck before RM1f's turn.
