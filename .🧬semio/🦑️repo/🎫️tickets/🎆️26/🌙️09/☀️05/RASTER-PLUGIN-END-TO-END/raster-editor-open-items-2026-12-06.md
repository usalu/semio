# Raster Editor Open Items (2026-12-06)

Editor root: `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`

## 1. Inspector Resize Pixels uses stale config: source change complete, test exists
- `📌️panels/🔍️inspection/🌈️operations` now dispatches `transformImage` with `operation: resizeFromGrid` / `cropFromGrid` and zeroed extents.
- `🎮️commands/🔄️transform-image/🦀️.rs` `resolve_configured_grid` fills origin, extent and bilinear from the `RasterConfig` snapshot at the command gate (`transform_image_leaf`), so the values committed by the field changes are used.
- Native regression `configured_grid_resolves_the_current_committed_dimensions` (fixture `configured-grid.json`: 512x512, commit width 320, height 192, expect `resize` 320x192) applies the leaf and compares against `image::imageops::resize`. `configured_filter_uses_the_committed_kind_and_amount` covers Apply Filter.
- Not re-run in this session (see Verification).

## 2. Select All span: source and test exist
- Fixture `🎮️commands/🎯️select-pixels/🧪️tests/fixture.json` `semanticAll` (512x512, at most 64 turns, span `[0,262144,255]`).
- Test `semantic_selection_request_derives_geometry` (companion crate) asserts the single span, an empty dense `coverage` buffer, and equality to an `image::GrayImage` oracle.
- Not re-run in this session.

## 3. Merge Down cancellation
Static reading: `LayerBakeWork::begin_close` sets `closing` and cancels the owner. `step` then refuses with Canceled and `close_step` runs funded retained-owner close steps (`LayerBakeOwner::close_step` -> `RasterCompositeWork::close_step` -> `RetainedCloneClose` over `CompositeData`/`RasterStackRetirement`). The existing bake cancel test only used 2x1 images, so it never exercised close cost at 512x512.
Added native regression `merge_down_cancellation_settles_within_the_fixture_close_budget` in `🎮️commands/🥞️flatten-layers/🧪️tests/🦀️.rs`, driven by fixture `cancelSettlement` (side 512, advance turns 3/12/40/200/1000/4000, `maximumCloseTurns` 64). It cancels mid-merge, closes under the production `raster_mounted_owner_policy().close` grant, asserts terminal settlement within the turn limit and that the document (layers, assets) equals the original. It prints the measured close turns (`CANCEL advance=.. close_turns=..`).
Root cause is NOT yet confirmed and no production fix was made: the test could not be executed.

## Verification
`repo cargo` was unusable for this whole session because the build front door was being edited concurrently by other agents (`memorySafetyActiveV1` missing export, then `Actual single evaluated immutable loader required`, then `Preparation queue and executable belong to repository admission`). All runs aborted before reaching the compiler. The new test has therefore never compiled or run.
Next step once `repo cargo` works:
`repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-tests --lib -- --nocapture merge_down_cancellation configured_grid semantic_selection`
(items 1 and 2 live in `semio-s-artifact-raster-raster-command-tests` and the editor tests crate respectively; run `transform-image` tests via their owning crate). If close turns exceed 64, bound the close by retiring the `RasterStackJob` buffers in page-sized release steps or dropping them in O(1) via the cold-release path (`cold_bytes`/`cold_drop` in `ControlledRetirement`) rather than per-chunk steps.

## Update after tooling was promoted
The front door started again and my runs got through source snapshot and memory admission (long waits for the managed memory budget). Two attempts then failed before any compiler or test code ran, both from the Raster workspace directory and from the repo root, with the same repo-tool fault:
`Internal error: Native Cargo owner preparation failed ... error: Preparation defining root differs from its owner` (`admitCargoPreparationObservationV1` in `🛠️preparation/🧾️custody/🟦️.ts`, reference 2c48a4ba).
This is in the repo cargo preparation custody, not in Raster code, so I did not touch it.
Test outcomes: `merge_down_cancellation`, `configured_grid`, `configured_filter`, `semantic_selection` are still not run. The 64-turn close bound is therefore unmeasured and no close-path fix was made.
Re-run: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-tests --lib -- --nocapture merge_down_cancellation configured_grid configured_filter`
(`semantic_selection_request_derives_geometry` is in `semio-s-artifact-raster-raster-command-tests`.)

## Update 2026-12-07
Attempts after the cargo preparation fix: (a) killed by SIGTERM mid-build (exit 143); (b) ran 21,600 s and hit the `cargo:test` 6 h deadline ("Original resource loan deadline exhausted") after compiling 371 units while several Rust builds competed for memory; (c) stopped on purpose by the coordinator; (d) after the dev-raster-react process was gone, the single permitted run reported all 83 units as local hits and was then killed from outside with SIGKILL (not by this run; no compiler or test failure was reported). No test code has executed, so `merge_down_cancellation`, `configured_grid`, `configured_filter` and `semantic_selection` remain unrun and the 64-turn close bound is unmeasured; no close-path change was made.

## Update (latest)
The coordinator's identical run of `-p semio-s-artifact-raster-raster-editor-tests merge_down_cancellation configured_grid configured_filter` (without `--lib`) ended with "ok", reported to me only as a joined-job status without output; I have not seen the printed `CANCEL ... close_turns=` lines. My own `--lib --nocapture` re-runs since then failed in the repo tool before compiling (missing `host-capacity/pressure` module, then "Repository runtime registry handoff refused", twice). The measured close-turn counts therefore remain unseen; the 64-turn assertion inside the test would have failed the run if exceeded.
