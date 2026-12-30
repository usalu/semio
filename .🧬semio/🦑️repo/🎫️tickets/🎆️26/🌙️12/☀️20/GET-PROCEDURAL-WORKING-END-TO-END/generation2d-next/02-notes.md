# 🖍️ 02: next draw operators (patch only)

Patch: `02-draw-operators.patch` (`patch -p1` from the repo root). Live tree untouched.

**Depends on `../generation3d-next/00-result-notices.patch`** (`Notice`, `with_notices`, `output_notices`): apply that first. Checked on a scratch copy of the touched files: 00 dry run clean, 00 applied, then 02 dry run clean. 02 alone also applies textually but does not compile without 00.
Nothing was compiled or tested: no cargo, no repo test run, no bun. Only `patch --dry-run` and a rustfmt parse of the edited Rust files.

## Inventory (already present, not re-added)
Spline, regular polygon, star, rounded rectangle, matrix, mirror, offset (own naive code), bounds query (`draw.inspect.bounds`), close path, arc, quadratic, cubic, four booleans. All 62 operators had German labels (66 with the patch).

## Changes
- New operators: `draw.path.move` (Start Path / Pfad beginnen), `draw.path.lineTo` (Line To / Linie bis), `draw.path.curveTo` (Curve To / Kurve bis), `draw.path.arcTo` (Arc To / Bogen bis; turn angle in degrees, counter-clockwise).
- `draw.xform.rotate`, `draw.xform.scale`: pivot inputs `cx`, `cy` (default 0).
- `draw.path.offset`: closed contours through `semio_framework_2d::regions::offset_regions` (mitre limit 4), so holes and overlapping shapes are right. Open contours stay parallel lines.
- Booleans: `boolean_job` + sliced `advance` + `finish_boolean`; the kernel is not locked while slicing.
- No operator gained or lost an output channel. Adjustments are reported through the shared contract: `with_notices` under the reserved `$notices` key, codes `draw.boolean.empty` (param `operation`), `draw.offset.collapsed` (`distance`), `draw.path.t-limited` (`t`), each with en and de text. Shared fixtures list the expected codes under `expect.notices`.
- Translations (en, de) for all new operators and channels.

## Refusals relaxed (in the patch)
- Boolean with an empty result: empty drawing + notice.
- Offset that collapses: the surviving parts (possibly an empty drawing) + notice.
- `path.at` with `t` outside 0..1: clamped + notice.

## Refusals that could be relaxed (not patched)
- `ring` with `inner >= outer`: swap the radii.
- `dimension` `decimals` outside 0..9: clamp.
- `group.layers` with more layer numbers than drawings: ignore the extra ones.
- Colour parts outside 0..1: clamp.
- Negative `width`/`height`: extend the other way (the kernel refuses too). Negative radii: absolute value.
- `sector` with sweep 0 or radius 0, `arc` likewise: empty drawing.
- Offsetting or editing an empty drawing (e.g. after an empty boolean) still refuses "no outline to edit": should pass it through.
Kept: skew at 90°, arrow or dimension with equal points, work limits, text as boolean operand, `arcTo` with a turn of 360° or more.

## Progress and cancellation (added by review)
Booleans and `draw.path.offset` are staged operators (`⏳️staged/🦀️.rs`): one resumable computation, run to the end by `evaluate`, or as a hand-written `OperatorJob` (modelled on the text extension's `TextJob`), one bounded turn per step. Cancel drops the computation, which releases the boolean or region job; only the last turn stores a drawing. They always admit a job.
Offset needed a resumable region job: `semio_framework_2d::regions` gains `RegionJob` / `RegionStep`, and `region_boolean` / `offset_regions` now drive it (same signatures, same `control` contract). Law added in the regions unit test; progress, same-answer and cancel laws in the draw unit test.

Still single turns (not sliced):
- `DrawingStore::boolean_job` merges the leaves of a group and applies clips synchronously. Needed in the flow drawing kernel: `DrawingBoolean` must take the operand leaves and run those unions in its own `advance` slices.
- `flatten_scene`, `store.path`, `finish_boolean`, and per contour `geometry::flatten` / `simplify` / open-contour `offset` (bounded by `MAX_POINTS`).
- Progress counts turns; the total of a boolean is not known in advance. The phase labels (`draw-compute`, `draw-output`) are not translated, like other extensions' phases.

## Files (all under `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/`)
`🦀️.rs`, `📐️geometry/🦀️.rs`, `🛤️paths/🦀️.rs`, `🔀️arrange/🦀️.rs`, `🌐️translations/🔣️.json` (untracked in git), `🧪️tests/{🧫️fixtures/🔣️.json, 🔬️unit/🦀️.rs, 🔬️oracle/🟦️.ts}`.
No kernel or manifest change (`regions` and `retirement` come through `semio-framework-2d`; the notice types through `neural_engine`). Patch 00 adds `semio-framework-diagnostic` to the neural engine model, so cargo will add that one line to the extension's own `Cargo.lock`.
While this was written another agent changed `📐️geometry/🦀️.rs` (added the missing `Arc` arm) and `📦️packages/🦀️rust/Cargo.toml` in the live tree; the patch is based on the newer geometry file.

## To run after applying
- Crate `semio-s-plugin-flow-draw` (`@semio-tech/flow-extension-draw-rust:test`), and the bun oracle `🧪️tests/🔬️oracle/🟦️.ts`.
- `@semio-tech/flow-extension-draw-rust:package`: regenerates `🧩️component/🔣️.json` and the descriptor; `packaged_descriptor_carries_the_registry_manifest` fails until then.
- Check consumers that list draw operators.

## Rebase note
Resolved: the patch was regenerated on the live `📐️geometry/🦀️.rs` and no longer has the `PathSegment::Arc` hunk. Apply the whole patch.

## Review findings
- Fixed: the draw unit test `evaluate` returned `dispatch_cold`'s `ColdOwner<Dictionary>` as `Dictionary` (would not compile; present before this patch).
- Fixed: progress and cancellation (above); one redundant `std::f64::consts::TAU` path.
- Checked against definitions, no change needed: `Notice`/`with_notices`/`output_notices`, `boolean_job`/`finish_boolean`, region engine calls, operator table vs translations (66/66, all channels) and fixture coverage, unique icons; expected values of the new fixtures recomputed by hand.
- Additional files: `⏳️staged/🦀️.rs` (new), `🧰️framework/🔨️modules/◻️2d/🧱️regions/{🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}`.
- Verified: `patch -p1` after 00 on a fresh copy of the live files; rustfmt parses the edited Rust files. Nothing compiled or run. Main compile risk not provable by reading: `Send` of the futures, which hold `DrawingBoolean` or `RegionJob`.
- To run in addition: crate `semio-framework-2d-regions`.

## Rebase onto the g1-m22 rewrite of 00:29

- Order: `../generation3d-next/00-result-notices.patch`, `02a-draw-merge.patch` (our degree and two-language fixes on their files), then this patch. The live tree was not written.
- Their modules import through `super::`; this patch now does the same, including `super::staged::…` in `staged_operator!` (`crate::staged` does not resolve: the sources are mounted as `crate::component`).
- Verified on a copy of the live files: 02a, 02 and 08 apply clean and give the intended files; 03 and 07 apply on live and share no file with 00 or 02. One hunk of 00 (the model re-export line in the neural engine `🦀️.rs`) no longer applies to live.

## Rebase at 03:06 (after the 01:00 replacement of `🦀️.rs` and `Cargo.toml`)

- `02a-draw-merge.patch` and `02-draw-operators.patch` regenerated on the live files; their new operator icons are kept, ids, abbreviations and icons stay unique, and every operator has translations, a group and cases.
- **Manifest change:** `02a` adds `semio-framework-expression` to the draw `Cargo.toml`. It carries no lock hunk: the live draw `Cargo.lock` lacks the edge, so the lock refresh after applying (`refresh-locks.sh`) must cover it.
- `apply-all.sh --check` stops at patch 45 (`01`), because `01a-codecs-merge.patch` is not in its list; with `01a` added in a copy, `01a` itself rejects. A copy of the stack without `01a` and `01` passes (52 patches, `-F0`). Nothing compiled.
