# Lane PF3 result (12/12)

## Before (PFV logs, `--workspace --tests` check)
- fem 2d: exit 101, 4 stale-test/derive errors (below).
- fem 3d: exit 101, 1 error (model-window config unit test).
- drawing: exit 101, raster scene-support lib errors (peer PagedRaster migration, now lane DRW).
- root: last PFV run (`v-root`) exited 0.

## Done (fem 2d, clean fixes, all under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/`)
- results `🫧️transient/🧬️schema/🦀️.rs`: `FemPlaybackClock` serde test attr now carries `deny_unknown_fields` to match `#[value(deny_unknown_fields)]` (derive consistency check refused the mismatch; caused 10 ToValue/FromValue errors).
- `🎮️commands/🎞️results/📦️packages/🦀️rust/Cargo.toml`: added `semio-framework-async-macros` (tests use `#[async_test]`).
- results `🧪️tests/🔬️unit/🦀️.rs`: `merge_carrier(.., payload.as_str())` (API takes `&str`).
- `🎮️commands/🖱️canvas-pointer-down/🧪️tests/🔬️unit/🦀️.rs`: `CanvasPointerUp { .., path: Vec::new() }` (new field).

## Verified by
- 2d full `--workspace --tests --keep-going` check (`🗑️generated/pf3/2d-6.log`, 08:17): every crate and every test target compiled except `editor_app`, which was never compiled: admission gave no 7344 MB grant growth within 15 min (grant 2792 MB; FMD's editor_app run held the room), exit 101 is that admission failure, zero rustc errors. So the four fixes are verified for the lib-test crates (results-state, results-window, result-commands, editor lib test) and `editor_app`/`editor_app_2` remain unproven. Earlier infra faults: lane p9979c6 full -> cargo hung; a lane p4a762 `No space left on device` (LNF growth bug).

## Not done
- fem 3d: GREEN: `--workspace --tests --keep-going` (3d-1.log, run ended exit 0 at ~08:55). PFV's only error (`Box::new(..Patch::replacing(&base))`, model-window config unit test line 11) is already fixed by a peer (patch is unboxed). Re-check `🗑️generated/pf3/3d-1.log` was started 08:19 and was still queued behind the capacity ledger when I stopped; result unknown. Its `editor_app` unit will need the same ~7 GB grant; run it when no other editor_app is running.
- 2d `editor_app` / `editor_app_2` check: rerun when FMD's editor_app run is done (grant room).
- drawing: deferred until DRW posts a green lib.
- root: not re-run (last PFV: exit 0).

## Handoff (10:30)
- FMD's 2d `editor_app` test run (repo wrapper pid 87463, cargo pid 29911, since ~08:25) was still running; its rustc wrappers sat in the capacity queue. I did not start a competing 7 GB `editor_app` check.
- When that pid exits, rerun: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --manifest-path "$PWD/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.toml" -p semio-s-artifact-fem-2d-editor --test editor_app --test editor_app_2 --test editor_live_cleanup` (run from /Users/ueli/Documents/semio).
- Draw `--tests`: still pending DRW's drw8 result; PF3 fixes test files only.
