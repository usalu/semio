# 🔀 BRep boolean and transform fixes

Nothing was compiled: no cargo, Rust or wasm build. Every Rust change is checked by reading definitions only.

Paths: `B/` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E/` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`.

## Findings (audit F-number / task number)

| Finding | Verdict | Evidence and action |
|---|---|---|
| F1 / #1 SSI error drops a face pair | Confirmed, narrower than audited | `imprint-face-pairs` had `let Ok(..) else { return Ok(()) }`. But `IntersectError::Tangent` is legitimate (coplanar planes map `Infinite → Tangent`; plane/sphere and sphere/sphere point contact), so refusing it would break the flush and touching cases of the differential matrix. `Tangent` now means no curve; `Unresolved`/`Degenerate` refuse (`boolean.surface-intersection`). |
| F2 / #2 sync section one face | Confirmed | `SectionJob` built one face from all in-plane points. Now: exact boolean with a half space, then the faces on the plane (one per region, holes kept, curved faces work). |
| F3 / #3 hull fallback | Confirmed | `SplitJob` tessellated and fell back to convex hulls. Now both sides are exact booleans; a side left empty refuses (`split.plane-misses-solid`). Tessellation and hull code removed from the job. |
| F7 / #5 pattern counts | Confirmed for the `evaluate` path | `as usize` in `E/🔪️`. Now `pattern.count` refusal. The retained path already refuses fractions and negatives but still admits 0 (diff 2). |
| F11 / #12 empty result as value | Not changed | `BrepError::EmptyResult` is already a typed variant with localized text in generation3d. An empty-solid value is not in the handle contract; every consumer would need to learn it. |
| F6 / #8 compounds rejected | Confirmed | Transforms and copy return a compound of transformed members; booleans (sync and job admission) unite a compound operand first. Compound cut and patterns on compounds are in `operation-jobs` (diff 1). |
| F9 / #9 absolute tolerances | Confirmed | Engine booleans use `model_tolerance` (2e-7 × bounding diagonal, floor 1e-10); box detection compares volume relatively. `operation-jobs` `KERNEL_TOLERANCE` remains (diff 1). |
| F10 / #10 `expect` and 1e6 | Confirmed; the `expect` is practically unreachable (needs radius ≳1e22 or non-finite) | `transform.rs` refuses before building (`transform.unrepresentable-scale`): cylinder/cone faces beyond ±1e6 axially, and conics without a recipe. The representation files are unchanged. A bare cylinder/cone *surface* handle is still truncated at ±1e6. |
| F13, F14 / #13, #14 tests | Confirmed gaps | New fixtures below. Identical-solid cases already exist in the differential matrix (the audit's "0 files" is wrong). |
| New | Found while fixing | Disjoint union and contained cut copied outer shells only, silently losing cavities. Union now keeps void shells; the contained-cut shortcut requires single-shell operands. |

Observed, not changed: `Affine3::is_similarity` treats a uniform scale with `|det| ≤ 1e-12` as non-similar (vector matrix module). A concurrent change makes `general_marching` return `Unresolved` for untraced contacts; booleans now refuse there instead of skipping the pair.

Compound union of touching or overlapping members runs inside job admission, without progress or cancel.

## Files

Changed:
- `B/🛠️operations/🔀️boolean/`: `🦀️.rs`, `⏱️jobs`, `⚡️fast-paths`, `🖇️imprint-face-pairs`, `📏️aabb-math-and-stage`, `👁️mesh-preview-and-shell-helpers`
- `B/🛠️operations/🔁️transform/`: `🦀️.rs` (`transform_wire` now returns `Result`), `🧪️tests/🔬️unit/🦀️.rs`
- `B/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs`
- `E/🔪️booleans-and-transforms/🦀️.rs`
- Outside my area, because the job internals changed: `B/⚙️engine/🧪️tests/🧫️fixtures/⏱️operation-jobs/🔣️.json` (section units 19→2, split 80→2); `B/💡️queries/🧩tessellation/🧪️tests/🔒️internal/🦀️.rs` and `🧫️fixtures/🎟️ownership/🔣️.json` (removed the SplitJob tessellation probe)

Created:
- `🚫️refusal/🦀️.rs` under `🔀️boolean` and `🔁️transform` (same enum pattern as blend/primitives)
- `plane-cuts` fixture, Rust and TS tests (boolean)
- `non-uniform-scale` fixture and TS test (transform)
- `compound-operands` fixture, Rust and TS tests (engine)
- `pattern-count` fixture, Rust and TS tests (`E/🔪️`)

## Diffs needed in files I do not own

1. `B/⚙️engine/⏱️operation-jobs/🦀️.rs`
   - `Section`, `Split`, `CompoundCut`, patterns: replace `KERNEL_TOLERANCE` with `model_tolerance(&x.body, &[..operand ids])`.
   - `operation_job_sync`: a count of 0 must return `Err(BrepError::InvalidInput(BooleanRefusal::PatternCount.to_string()))`, not the input handle. A count of 1 should still produce a fresh `compound`, as the channel declares (`single_instance_patterns_answer_immediately` needs updating).
   - Linear and grid patterns: `require_direction` on `direction`, `dir_x`, `dir_y` (audit F8, confirmed by reading).
   - `CompoundCut` and `plan_pattern`: expand compound handles instead of `solid_id` only.
2. `E/〰️analytic-curves/🦀️.rs`, `pattern_recipe`:
   ```rust
   if !(1.0..=4096.0).contains(&value) || value.fract() != 0.0 {
       return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "pattern.count: A pattern count must be a whole number from 1 to 4096 / Eine Musteranzahl muss eine ganze Zahl von 1 bis 4096 sein"));
   }
   ```

## Tests run

None produced a result: **no test of this work has passed or failed.**

- `20261222T140717843Z-22031-kafgke`: local `test-file` with the four TS oracle files, stopped while still capturing the source snapshot (coordinator asked to finish).
- An earlier unwrapped run of the plane-cuts TS test was cancelled when the one-at-a-time rule arrived. No `repo fleet run` was started.

## Verdicts still needed

TS oracle test files:
- `B/🛠️operations/🔀️boolean/🧪️tests/🔬️plane-cuts/🟦️.ts`
- `B/🛠️operations/🔁️transform/🧪️tests/🔬️unit/🟦️.ts`
- `B/⚙️engine/🔀️boolean-transform-and-copy/🧪️tests/🔬️compound-operands/🟦️.ts`
- `E/🔪️booleans-and-transforms/🧪️tests/🔬️unit/🟦️.ts`
- Existing, affected by fixture or behaviour changes: `B/🛠️operations/🔀️boolean/🧪️tests/🔬️unit/🟦️.ts`, the differential matrix (`registerBooleanDifferentialTests`), and any TS reader of the operation-jobs or ownership fixtures

Rust test files (and compile):
- `B/🛠️operations/🔀️boolean/🧪️tests/🔬️plane-cuts/🦀️.rs` (curved cuts, especially `sphere-cap`, have never run)
- `B/🛠️operations/🔀️boolean/🧪️tests/🔬️differential/🦀️.rs` and `🔬️unit/🦀️.rs`
- `B/🛠️operations/🔁️transform/🧪️tests/🔬️unit/🦀️.rs`
- `B/⚙️engine/🔀️boolean-transform-and-copy/🧪️tests/🔬️compound-operands/🦀️.rs`
- `B/⚙️engine/🧪️tests/` operation-jobs, shape-values, analysis (tolerance and unit counts changed)
- `B/💡️queries/🧩tessellation/🧪️tests/🔒️internal/🦀️.rs`
- `E/🔪️booleans-and-transforms/🧪️tests/🔬️unit/🦀️.rs`

Cargo packages:
- `semio-framework-3d-brep-construction`
- `semio-framework-3d-brep-boolean`
- `semio-framework-3d-brep-engine`
- `semio-framework-3d-brep-tessellation`
- `semio-s-plugin-flow-brep`
- Dependents of the engine: the generation3d and process3d inference packages
