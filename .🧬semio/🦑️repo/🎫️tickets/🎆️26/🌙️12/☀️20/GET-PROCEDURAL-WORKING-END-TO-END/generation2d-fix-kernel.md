# 🖍️ generation2d: flow drawing kernel fixes

Owned tree: `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/**` (`K` below). Crate changed: `semio-os-flow-drawing`. No `Cargo.toml` change.

## Verdicts on audit findings
- 3.1 transform order: **verified**. Matrices are standard everywhere (`flatten_handle` parent∘child, canvas `ctx.transform`, SVG `matrix()`, generation2d `transformed_segments`). Only the three append sites composed the newest operator innermost. Fixed: later operators act on the earlier result (`step ∘ current`).
- 3.2 clip/boolean operands ignore transforms: **verified**. Group and Text operands silently empty: verified.
- 3.3 bounds: **verified**.
- 3.4 rotate: radians about the origin, positive turns +x toward +y (clockwise on a y-down page). Kernel unit unchanged, now documented.
- 3.6 validity: **verified** except that the NaN→`null` decode failure was not run.
- Clip overwrite, empty group clip painted as "no clip", 0.01 tolerance, boolean without cancel: **verified** by reading.
- Style W1/W2: the kernel writers lacked clip and gradient text: verified. W5 unfilled text: verified. W7 PDF: verified (`export_pdf_sync` calls `serialize_pdf`); it also ignored transforms and was mirrored (no y flip). Kernel SVG ignored transforms on every non-text node and wrote gradients in bounding-box units (not in the audits).

## Behaviour now
- Clips: stored in target-local space (what the painter expects), intersected with earlier clips; a group clip reaches every leaf; a fully clipped node is left out of the scene. **The painter needs no change for clipping.**
- Booleans: operands are placed by their transforms and clips, groups are unioned first, text is refused. Flattening tolerance `clamp(diagonal*5e-4, 1e-6, 0.01)`.
- `DrawingStore::boolean_job` → `DrawingBoolean::advance(budget)/cancel()/segments()` runs without the kernel lock; `finish_boolean` stores the result.
- Bounds: transformed Bézier extrema plus stroke, every shape kind. The page still starts at the origin: content at negative coordinates is cut off (`DrawingScene` has only width/height).
- Refusals `DrawingRefusal` (en+de, message `"<en> / <de>"` inside `DrawingError::InvalidInput`): non-finite, |v|>1e9, sizes/radii/stroke width ≤ 0, coincident line ends, zero scale, singular composed transform, text as clip/boolean operand, negative dash/radial radius, stop offset outside 0..1.
- New text is filled opaque black, so preview and export agree without a painter change. Unfilled means `fill="none"` in SVG.
- SVG: transform, clipPath, userSpace gradients (also on text), cap/join/dash/miter 10, opacity. PDF: y flip, transform, clip, fill and stroke colours with alpha; text, gradients and arcs are refused.

## Appearance changes in saved content
Only `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔤️generation2d-mounted-text` (label → translate(5,6) → scale(2,3)) uses transforms: the text moves from (25,66) to (30,78). No other saved `draw.xform.*` use found.

## Needed outside the owned tree
- `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔤️generation2d-mounted-text/🦀️.rs:101,108,111`: matrix `[2,0,0,3,5,6]` → `[2,0,0,3,10,18]`.
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs` `semio_drawing_from_scenes` (~:186-300): never reads `clip`, keeps only solid fills (gradient shape unfilled, gradient text black).
- `🧰️framework/🔨️modules/◻️2d/🟦️.ts:~166`: painter reads `node.font`, the kernel emits `family`.
- Draw extension: rotate input is radians; booleans still run synchronously under `with_drawing_kernel` (use `boolean_job` for progress and cancel).
- Not fixed here: fill/stroke set on a group is ignored by `flatten_handle` (children keep their own style).

## Tests
- Fixture `K/🧪️tests/🧫️fixtures/geometry.json` + `geometry.schema.json`; TS oracle (gl-matrix, ajv) `K/🧪️tests/🔬️geometry/🟦️.test.ts`; Rust `K/🧪️tests/🔬️geometry/🦀️.rs` (usvg as third-party check).
- Updated expectations in `K/🧪️tests/🔬️drawing-kernel/🦀️.rs`.

## Run status
- TS `K/🧪️tests/🔬️geometry/🟦️.test.ts`, run `20261222T142518226Z-73497-onvgko` (local, via `one-local-run.py`): 5 pass, 1 fail. The failure was the oracle's own Float32 precision (gl-matrix default); fixed with `setMatrixArrayType(Array)`. **Not rerun.** Earlier attempt `20261222T133850900Z-97587-80lxlh` never started (promotion in flight).
- Fleet Rust: `20261222T134354892Z-20571-6pyyfd` (pinned-partition error) and `20261222T135156772Z-44792-yq2ei9` (no worker) ran nothing. **No Rust verdict exists.**

## Rust needing a verdict (crate `semio-os-flow-drawing`)
- `K/🧪️tests/🔬️geometry/🦀️.rs` (new)
- `K/🧪️tests/🔬️drawing-kernel/🦀️.rs` (updated)
- `K/🧪️tests/🔬️path-segment-json/🦀️.rs`, `K/🔐️scene-read/**/🧪️tests/*.rs`, `K/🔣️rectangle-pack/🧪️tests/🦀️.rs` (same crate, unchanged)
- Dependents to compile: draw extension, flow wasm/host, generation2d io; `mounted-text` will fail until its expected matrix is updated.

## Merge with g1-m22 (flow plugin ticket), 15:46 to 15:49
- g1-m22 replaced `K/🧱️kernel-impl/🦀️.rs` (my copy: `.cache/f/lost/1797950814128-9c115167a79c`) and `K/🧰️kernel-trait-and-engine/🦀️.rs` (which I had not edited). Their base lacked this ticket's changes; they added `path(segments)`, `set_opacity` and `transform(Affine2D)` (world space, after existing transforms).
- Merged: trait file as theirs; impl = my file plus their three operations, using typed refusals (`PathStart`, `OpacityRange` new; path numbers range-checked; a collapsing matrix refused). One boolean implementation (`🔀️boolean`); their copy of the old one is gone.
- No conflict in intent: their `transform` composes in the same order as the fixed translate/rotate/scale. Their translate/rotate/scale were only the unfixed base.
- Added: group opacity now multiplies into leaves (it was silently ignored); test `authored_paths_opacity_and_world_transforms_follow_the_same_rules`.
- Arcs are now reachable through `path`: clips and booleans flatten them, bounds are conservative, PDF export refuses them.
- No other drawing file had been replaced (mtimes checked; `replaced.log` lists only the bim and list extensions). Nothing compiled.

## Second g1-m22 version (16:35 to 16:37) and gap patch (applied 16:56:59)
This section replaces the merge above: the base is now g1-m22's whole `🖍️drawing` folder.
- Already in its version: operand transforms, group clips, second clip intersects, transformed tight bounds (negative origin too), clip/gradient/text in SVG and PDF, group style and opacity inheritance, `retain` keeps group children, arcs to cubics.
- Missing, now in `generation2d-kernel-gaps.patch` (applied once, after 20 quiet minutes; live files were still identical to the patch base): transform order (`step · existing` in translate/rotate/scale, docstrings, expected `matrix(2 0 0 3 10 18)`), typed en+de refusals, size-relative boolean tolerance, `boolean_job`/`finish_boolean` with progress and cancel (their boolean loop moved into `🔀️boolean`, one implementation), unfilled text filled black at flatten so preview and export agree (the painter paints text only with a fill).
- My `📐️region` module is removed; `🚨️refusal`, `🔀️boolean` and the geometry tests fit their version. The rule test is `order` in `geometry.json` (Rust `transforms_apply_in_node_order`, TS oracle with gl-matrix).
- Not covered by either version: stroke width in page bounds.
- **Not run:** no Rust (blocked), and the TS geometry test was not rerun after these edits. g1-m22's `scene-style.json` still has empty `svg`/`pdf` goldens.
- Changed expectation outside the tree stays: `generation2d-mounted-text` matrix `[2,0,0,3,10,18]`.

## 20:15 re-apply (g1-m22 replaced the crate root, store and drawing-kernel test at 20:06)
- `boolean_job`/`finish_boolean`, refusals and transform order had survived in kernel-impl and the trait, but the crate root no longer declared `refusal`/`boolean` (the crate could not compile).
- `generation2d-fix-kernel.apply.py <🖍️drawing> [--check]` now restores every gap fix idempotently and is the authoritative form; the `.patch` holds only the last delta.
- Refusals relaxed to the draw operator contract (its fixtures): zero sizes, zero stroke width, coincident line ends and collapsing matrices are accepted; negatives are refused. `scale()` still refuses a zero factor (draw uses `transform`).
