ready to land: L2d (/Users/ueli/semio-wave-sp/1203/LND/L2), RM1g (/Users/ueli/semio-wave-sp/1203/RM1/stage), A1Rb (/Users/ueli/semio-wave-sp/1203/A1R/stage); precheck OK for all three, H476d and RT1c (22:56 12/04)

# RS29 restage (12/04 22:56)

## L2c -> L2d
- Live `owner-discovery/🟨️.mjs` gained the native authored-owner discovery (bounded source text, `retainObservedRowsV1`, `settleAuthorityTextV1`) at the lines the stage touched. Rebuilt as live plus the stage intent: `createRoundTableV1` joins the observation import and `wasmIndexRoundsV1=createRoundTableV1()`.
- A peer edited the same file again at 22:45 (clean merge). Re-merged `observation/🟨️.mjs`, `observation/🟨️.d.mts` and owner-discovery onto that live; all three bases are live now.
- Proof: overlay `boot-RS29` (nice 15, transpiler cache off). Observation exhaustive-hold, round-release and admission-memo: 24 pass. Stage-restricted typecheck of the 3 test files: 0 errors. Owner-discovery tests: 13 pass, 3 fail. The same 3 fail with plain live bytes in the overlay (peer authored-owner work: `generated import lookup`, 2x `body-edits`), so not from this stage.
- `after`: H476d now names L2d.

## RM1f -> RM1g
- Live moved the build catalogue into the `semio-framework-repo-build-catalogue` crate (`use ...::JSON as CATALOGUE`, a dependency of core and of its build script). The stage already used the crate in `build-surface` (RS26), so `build-surface/🦀️.rs` and the `build.rs` move needed no change: only the bases were refreshed (build-surface, core `Cargo.toml`, and the deleted core `build.rs`, which a peer had edited at 22:25).
- Core `Cargo.toml` stays without the catalogue and regex-automata dependencies (the build surface owns them now).
- `Cargo.lock`: the clean merge would have kept live's `repo-mcp -> build-catalogue` edge. Removed it in the tree lock (base = live lock).
- All conflicting live files were unchanged for more than 5 minutes (9.7 min, lock 6.8 min) when I merged.
- Tree files of RT1c are untouched (no tree file other than `Cargo.lock` changed, and RT1c holds no `Cargo.lock`), so RT1c stays RT1c; only its `after` now names RM1g.
- Proof: pinned nightly-2026-07-20 cargo, private target dir, `CARGO_BUILD_RUSTC` set, empty wrapper. Mini workspace of live mcp plus the stage tree, real hash crate and a stub build-catalogue with only `JSON`. `cargo check --lib --tests` on mcp, build-surface, build-runner, repository and stdio: clean (1 existing warning in mcp). Cli crates not compiled, as in RS26.

## A1R -> A1Rb
- The flagged base was neither A1d's nor RM1f's tree file (no queued stage holds `decision/🎫️queue/🦀️.rs`): a plain live edit at 21:35 added the exclusive-key occupancy rule (`occupied_by_other`, `State.occupied`, a `headable` filter, an `occupied` wait verdict and a guard on the queue-order line).
- Hand-merged, two hunks: `State` keeps both `occupied` and the stage's `forecasts`/`Barrier<'a>`; the `behind` filter gets `!line.occupied_by_other(&state.occupied)` in front of the stage's `behind` filter. Base = live. Parses (rustfmt); not compiled (cli and host-capacity crates need the full workspace; not run).
- `after` stays `A1d,RM1g`.

## Queue
`L2c->L2d`, `RM1f->RM1g`, `A1R->A1Rb`; `after` rewritten for H476d, RT1c and A1Rb. In-flight stages (B174648, B214845) were checked right before each edit and none was touched.

## Cleanup
Overlay `~/.l/3f08/boot-RS29`, the mini workspace and its target dir are deleted.
