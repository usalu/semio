# 🔧️ 2D geometry engines: fixes, oracles, operator APIs

## Findings against the audit (verified)

- W7 round offset tolerance: confirmed (angular step clamped to 1e-3, corner chords capped at 4096). Fixed.
- U2 "no third-party oracle": wrong for TS. Booleans already used `polygon-clipping` (first row) and `sharp` (all rows); trace uses `polygon-clipping` (all 512 3x3 masks) and `sharp`. Missing were region offset and polygon-clipping coverage of the other boolean rows.
- Found while writing offset fixtures: offset treated each input region separately, so shrinking overlapping or edge-sharing regions cut a gap through them and the reversed lobe of a self-crossing ring offset the wrong way. Fixed by merging the input (nonzero union) first.
- Boolean engine (TS): about 105000 random grid cases with coincident, collinear, self-crossing and degenerate rings against point winding showed no real mismatch (the five reported ones had the probe point exactly on an edge). Script `generation2d-fix-engines-fuzz.ts`.

## Changes

- `◻️2d/🧱️regions/🦀️.rs`: `offset_regions` returns `OffsetError` (`Refused(OffsetRefusal)` with `code()` and `text() -> (en, de)`, or `Boolean(BooleanError)`), merges input first, `MAX_ARC_CHORDS = 65536`, stable arc step.
- `◻️2d/🧱️regions/🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/🔮️offset-oracle/🔣️.json`, `🧪️tests/🟦️.ts` (polygon-clipping + sharp stroker oracle), Rust test `offsets_match_third_party_oracle_fixtures`.
- `◻️2d/🔀️booleans/🧪️tests/🧫️fixtures/🔣️.json`: 16 rows (holes, shared and collinear edges, XOR, self-crossing, n-ary). `🧪️tests/🟦️.ts`: polygon-clipping winding-level oracle over all rows.

## APIs for draw operators

All in `semio_framework_2d::{booleans, regions, trace}`; coordinates are `Vec2 = [f64; 2]`.

### Boolean, XOR, n-ary (paths)

`booleans::paths::PathBooleanJob::new(PathBooleanInput { operation, operands: Vec<PathBooleanOperand { segments, transform: [f64; 6], tolerance, fill_rule }>, epsilon, max_edges, max_parameters, max_atomic_edges, max_segments, max_work })`, then `advance(budget, &mut RetainedWorkLedger, &mut RetainedAllocationEffect) -> Result<PathBooleanProgress, BooleanError>` until `progress.done`, `result() -> &[PathSegment]`, `into_retirement()` (close it with granted turns).

- `BooleanOperation::{Union, Difference, Intersection, Xor}`; 1 to 1024 operands. Difference is first minus all others; XOR is odd coverage. Operands are folded left to right.
- Limits: `epsilon` 1e-12..16 and at least magnitude * eps * 16; `max_edges` <= 262144; `max_parameters` <= 1048576; `max_atomic_edges` <= 262144; `max_segments` <= 327680; `max_work` <= 1e9; per operand: 65536 segments, tolerance 1e-6..16, finite transform up to 1e9.
- Open contours are closed (fill semantics). Output is polygonal (Move/Line/Close), outers positive, holes negative.
- Cancel: stop calling `advance`, or `cancel()`; no partial result. Progress carries phase, counts and work.
- Polygon-only input: `BooleanJob` with `BooleanOperand { contours, fill_rule }` (65536 contours per operand).

### Region offset

`regions::offset_regions(&[Region], distance: f64, OffsetJoin, control: &mut dyn FnMut(&BooleanProgress) -> bool, turns: &mut impl EffectTurns) -> Result<Vec<Region>, OffsetError>`

- `Region::new(outer, holes)`; positive distance grows; 0 returns the input. `OffsetJoin::{Miter { limit >= 1 }, Bevel, Round { tolerance > 0 }}`.
- `control` is called between grants of 4096 steps; `false` cancels (`OffsetError::Boolean(BooleanError::Cancelled)`). It runs two arrangement jobs, so progress restarts once.
- Inside: epsilon `max(1e-8, magnitude * eps * 32)`, 262144 edges. Takes polygons only: flatten curves first. Open paths cannot be offset here (that is `path/stroke`).
- `region_boolean(operation, subject, clip, control, turns) -> Result<Vec<Region>, BooleanError>` is the blocking two-set form.

### Trace

`trace::BitmapTraceJob::new(BitmapTraceInput { width, height, mask: M: AsRef<[u8]>, threshold 0..1, simplify_epsilon 0..8192, max_pixels, max_edges, max_segments, max_work })`, then `advance(budget, work, effect) -> Result<BitmapTraceProgress, BitmapTraceError>`, `result()` / `take_result()`, `cancel()`, `into_retirement()`.

- Limits: width and height <= 8192, pixels <= 16777216, edges and segments <= 65536, work <= 1e9. A wrong contract surfaces on the first `advance`.
- Output is closed pixel contours; when simplification would change coverage or topology, the exact contours are returned (`progress.simplified == false`).
- The topology check is quadratic in edges (audit U1, unchanged).
- TS has `traceBitmap(input, { work, workBudget, signal, onProgress })`; Rust has no blocking helper.

Errors of booleans and trace are English only (`Invalid(&'static str)`); only offset refusals are bilingual. A draw operator must map them.

## Verdicts

No test-runner verdict for any change. Scratch checks only (assertions executed by a plain bun script with a shim, not `repo test-file`): region oracle 11/11 offset cases, boolean winding-level and SVG oracle tests. Local TS run was queued behind the shared lock and stopped; remote Rust run never reached a worker and was stopped on request.

Awaiting:
- TS: `◻️2d/🧱️regions/🧪️tests/🟦️.ts`, `◻️2d/🔀️booleans/🧪️tests/🟦️.ts`
- Rust: `◻️2d/🧱️regions/🧪️tests/🔬️unit/🦀️.rs` (`semio-framework-2d-regions`), `◻️2d/🔀️booleans/🧪️tests/🦀️.rs` (`semio-framework-2d-booleans`); consumers of `offset_regions`: BIM `💡️inferences/🏠️spaces`
