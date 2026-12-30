# 🔎 2D path operations audit (read-only)

Scope: `🧰️framework/🔨️modules/◻️2d` (booleans, regions, trace, path/flatten, path/stroke), the draw extension `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs`, and the drawing kernel it calls `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/` (`🧱️kernel-impl/🦀️.rs`, `🗄️store-and-geometry/🦀️.rs`, `🧭️kernel-types-and-path-segments/🦀️.rs`). Paths below are relative to the repo root; line numbers are from reading the code. No builds, tests or git writes were run.

Short names used below: `2d/` = `🧰️framework/🔨️modules/◻️2d/`, `draw/` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/`, `kernel/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/`.

## 1. Operation matrix

| Operation | Declared / registered | Implementation (what was read) | Verdict |
|---|---|---|---|
| Union / Intersection / Difference (path level) | `2d/🔀️booleans/🧬️schema/🔣️.json` enum; `2d/🔀️booleans/🦀️.rs:12-16` | Arrangement: intersections (`🦀️.rs:133-136`), classification by ray-winding probes (`:171-179`), boundary tracing with sharpest-turn rule (`:183-186`), fold over n operands (`:178`). Nonzero and evenodd handled per operand (`:178`). | Sound by reading. Kernel path is broken, see §2. |
| XOR (path level) | enum has `xor`; `2d/🔀️booleans/🦀️.rs:15` | Same engine, `a!=b` fold. | Works at 2D level. **No draw operator.** |
| XOR (draw) | not registered in `draw/🦀️.rs` (registrations at 651, 656, 662) | Kernel has `bool_xor` (`kernel/🧱️kernel-impl/🦀️.rs:86-88`), its test asserts only non-empty output (`kernel/🧪️tests/🔬️drawing-kernel/🦀️.rs:286-293`). | Promised by kernel, missing in extension. |
| Offset (grow/shrink) | `2d/🧱️regions/🦀️.rs:24-33, 268` | Bands + corner wedges + boolean (`:234-265`, `:268-278`). Miter/bevel/round in `:204-232`. | Only reachable from tests. **No draw operator, no kernel method.** Round-join tolerance violated (§2, W7). |
| Translate | `draw/🦀️.rs:614-619` | Multiplies `entry.transform` (`kernel/🧱️kernel-impl/🦀️.rs:53-55`). | Correct for rendering; **ignored by booleans and clip** (§2, W1/W3). |
| Rotate | `draw/🦀️.rs:627-628`, operator reads raw `angle` (`:317`) | `Affine2D::rotate` uses `sin_cos` on the raw value (`kernel/🧭️kernel-types-and-path-segments/🦀️.rs:125-127`), i.e. radians, origin pivot. | Units undocumented; no pivot; order issue (§2, W5). |
| Scale | `draw/🦀️.rs:633-638` | `sx`, `sy` default 1.0 (`:638`); operator falls back to `sx` only if channel missing (`:335`). | Test name `draw/🧪️tests/🔬️unit/🦀️.rs:195` expects `sy` defaults to `sx`, UI default is 1.0 (G5). Negative values give mirror. Origin pivot. |
| Mirror | none | none | Missing (use `scale(-1,1)`). |
| Matrix | none at draw level | Path level has `transform: [f64;6]` (`2d/🔀️booleans/🛤️paths/🦀️.rs:8`) | Missing at draw level. |
| Clip | `draw/🦀️.rs:717-718`, `:470-471` | Stores clip segments on target, overwrites previous clip (`kernel/🧱️kernel-impl/🦀️.rs:117-119`). Painter applies transform, then clip, then paint (`2d/🟦️.ts:146-152`). | Clip geometry ignores clip drawing's transform; empty clip silently disables clipping (W3, W4). Clips not honoured by booleans. |
| Regions (`region_boolean`) | `2d/🧱️regions/🦀️.rs:200-202` | Fixed epsilon `1e-8` (`:134`), nonzero within each set, cancel of opposite edges (`:80-125`). | Correct design; **no consumer outside tests**. |
| Trace (bitmap to contours) | `2d/🔍️trace/🦀️.rs:8-19` (inputs) | Scan, contour, compact, optional RDP simplify with topology and coverage checks falling back to exact base (`:125-161`, `:162-182`). | Self-checking; **no draw operator**; only consumer is a wasm action (`🕸️wasm/🎞️actions-b/📤️drawing-export-and-snapshots/🔍️trace/`). Topology check is O(E²) (`:162-165`). |
| Arc flattening | `2d/🛤️path/📏️flatten/🦀️.rs:48-65` | SVG F.6.5 correction and centre computation checked: radii scaled when `norm>1` (`:55-56`), centre formula (`:58-59`), zero radius → line (`:52`). Non-uniform scale handled by ellipse transform bound (`:62`). Error bound `2·bound·sin²(span/4)` with `span<=π` (`:107`). | Correct. |
| Bezier flattening | `flatten/🦀️.rs:98-108` | Control-point flatness measured in device space (`:102`), subdivision by de Casteljau (`:40-44`), depth cap 32 refuses instead of silently stopping (`:104`). | Correct and conservative. |
| Stroke | `2d/🛤️path/🖊️stroke/🦀️.rs:7-17, 86-92` | Outline in local units, pen transforms with path (SVG semantics); round tessellation bound in device units (`:92`, `:155`, `:234`). Dash pattern guard for zero total (`:263-266`). | Correct by reading. No draw operator produces stroke geometry for booleans. |

## 2. Findings with evidence

### Wrong results (ranked)

**W1. Boolean ignores transforms (concrete).** `kernel/🗄️store-and-geometry/🦀️.rs:116-127` `node_to_segments` returns raw geometry and never applies `entry.transform`. `kernel/🧱️kernel-impl/🦀️.rs:150-152` feeds those segments into the boolean with the identity transform (`:173`), and `register` stores the result with identity (`store-and-geometry/🦀️.rs:72-74`).
Input: `rect(0,0,10,10)` → `translate(dx=20)` → `union` with `rect(0,0,10,10)`. Renders correctly as two squares before the union. The union returns a single square at the origin, because the translation is dropped. Same for rotate and scale.
The kernel test that exists only checks non-emptiness (`kernel/🧪️tests/🔬️drawing-kernel/🦀️.rs:286-293`), so this is untested.

**W2. Group and text operands are silently emptied.** `store-and-geometry/🦀️.rs:124-125` returns `Vec::new()` for `Text` and `Group`. `boolean_path_operands` accepts empty operands without error (`kernel-impl/🦀️.rs:166-173`, `2d/🔀️booleans/🛤️paths/🦀️.rs:38`).
Input: `group(A,B)` then `difference(C, group)` returns `C` unchanged; `intersection(group, C)` returns empty. No error is raised.

**W3. Clip ignores the clip drawing's transform and replaces earlier clips.** `kernel-impl/🦀️.rs:117-119` takes `node_to_segments(clip)` (same defect as W1) and assigns `entry.clip = Some(...)`, overwriting any previous clip. Input: a clip rect translated by (100,0) clips at the origin; applying two clips leaves only the second.

**W4. Empty clip silently disables clipping.** `kernel-impl/🦀️.rs:117-119` with a Group or Text clip stores `Some(vec![])`. The painter checks `entry.clip?.length` (`2d/🟦️.ts:150`) and skips the clip, so the target renders unclipped.

**W5. Transform composition order is reversed relative to operator order (verify intent).** `kernel-impl/🦀️.rs:53-63` does `entry.transform = entry.transform.multiply(new)`. `multiply` (`kernel-types-and-path-segments/🦀️.rs` `Affine2D::multiply`) is the standard `A·B`, so the newest operator is applied to the geometry first.
Input: `rect(0,0,10,10)` → `translate(10,0)` → `rotate(π/2)`. Sequential reading gives corners x∈[−10,0], y∈[10,20]. The code gives x∈[0,10], y∈[0,10] (rotate first, then translate). Rendering is consistent with the code, so this is a semantic choice that should be confirmed.

**W6. Small circles degenerate to diamonds under a hard-coded absolute tolerance.** `kernel-impl/🦀️.rs:173` sets `tolerance: 0.01` for every operand, in drawing units, regardless of scale. A circle is four cubics (`store-and-geometry/🦀️.rs:189-200`). The control-polygon test (`flatten/🦀️.rs:102-103`) accepts a quarter arc as one chord when `0.39·r ≤ 0.01`, i.e. `r ≤ 0.0256`. For `r = 0.02` (2 cm in a metre drawing) the output is a 4-gon, about 29 % off the true circle.

**W7 (latent, not reachable). Round-join tolerance silently violated.** `2d/🧱️regions/🦀️.rs:221-222`: `step = 2·acos(1 − tol/d)` is clamped to a minimum of `1e-3`. Input: `d = 1000`, `tolerance = 1e-5` → step is 2.83e-4, clamped to 1e-3, sagitta `d·(1−cos 5e-4) = 1.25e-4`, which is 12.5× the requested tolerance. The clamp `n ≤ 4096` (`:222`) also breaks the bound for tolerances below about `7e-8·d`. No caller exists yet (G2), so this is latent.

**W8 (semantic, undocumented). Open paths are closed implicitly in booleans.** `flatten/🦀️.rs:10` keeps `closed`, but `2d/🔀️booleans/🛤️paths/🦀️.rs:42-43` only uses `contour.points` and always closes (`add_edge(previous, first)`, `2d/🔀️booleans/🦀️.rs:143`). Input: `polyline[(0,0),(10,0),(10,10)]` used as a boolean operand contributes a filled triangle of area 50. This matches SVG fill semantics but is not documented, and a user would expect a boundary-only operand to behave differently.

**W9. Boolean output drops styles, opacity and clip of operands.** `kernel-impl/🦀️.rs:153` registers the result as a fresh `Path` (identity transform, no fill/stroke/clip/opacity, see `store-and-geometry/🦀️.rs:73`). The 2D painter only paints fills when `entry.fill` is set (`2d/🟦️.ts:156`). Whether an unstyled boolean result is visible depends on a default I did not find.

### Promised but missing (ranked)

- **G1** XOR not exposed in draw (`draw/🦀️.rs` registrations 651-667); kernel has `bool_xor` (`kernel-impl/🦀️.rs:86`).
- **G2** Offset (`2d/🧱️regions/🦀️.rs:268`) and `region_boolean` (`:200`) have no consumer outside tests; no draw operator, no kernel method.
- **G3** No mirror and no matrix operator in draw. Negative scale gives mirror, but there is no operator for a raw matrix.
- **G4** Rotate and scale pivot is always the origin (`kernel-types-and-path-segments` `Affine2D::rotate/scale`); no centre parameter.
- **G5** Scale default mismatch: registration default `sy = 1.0` (`draw/🦀️.rs:638`), test expects `sy` defaults to `sx` (`draw/🧪️tests/🔬️unit/🦀️.rs:195`).
- **G6** Rotate angle unit undocumented and not converted: `draw/🦀️.rs:627`, `:317` pass the raw value to `sin_cos` (radians).
- **G7** Draw boolean path is synchronous, with no progress or cancellation: `kernel-impl/🦀️.rs:176-189` loops until done with no control callback. The 2D layer does support it (`2d/🧱️regions/🦀️.rs:135-147`). Repo rule requires progress and cancellation for expensive operations.
- **G8** Tolerance and epsilon not configurable from draw: `kernel-impl/🦀️.rs:173-174` (`0.01`, `1e-8`); regions use a fixed `1e-8` (`2d/🧱️regions/🦀️.rs:134`).
- **G9** Fill rule fixed to nonzero for booleans (`kernel-impl/🦀️.rs:173`), while the 2D painter exports `fill-rule="evenodd"` (`2d/🟦️.ts:242`). Inconsistent for self-overlapping inputs; not reproduced.
- **G10** Boolean output is polygonal (`2d/🔀️booleans/🦀️.rs:192` emits only Move/Line/Close); curves are lost silently at `tolerance` 0.01 (W6).
- **G11** Trace is not wired into draw at all; wasm action is the only consumer.

### Useful (ranked)

- **U1** Topology check in trace is O(E²): `2d/🔍️trace/🦀️.rs:162-165` pairs every flattened edge. For E = 30 000 after simplify that is about 4.5e8 grants, close to the 1e9 `max_work` cap (`:66`).
- **U2** No third-party oracle for booleans, regions or trace. Their "oracle_" tests are hand-written closed forms (`2d/🔀️booleans/🧪️tests/🔬️unit/🦀️.rs:41-142`). Only flatten has a third-party check (`flatten/🧪️tests/🎟️work/🦀️.rs:29`, tiny-skia). Repo rule asks for a third-party oracle per feature.
- **U3** Only 2D feature file is text alignment (`2d/📝️text/🧪️tests/⚓️alignment/🥒️.feature`); path operations have JSON fixtures shared by Rust and TS, which is acceptable as language-agnostic tests but has no `.feature` coverage.

## 3. What was checked and is correct

- Flatten: zero-radius arc to line, radii correction, centre formula, sweep sign, device-space tolerance, bounded subdivision with refusal (`flatten/🦀️.rs:40-123`).
- Boolean: winding probes, fill-rule fold, boundary tracing, compaction tolerance (`booleans/🦀️.rs:171-190`), refusal of invalid contracts (`:119-123`), cancellation (`:213`).
- Regions: wedges for miter/bevel/round at the correct corner turn sign (`regions/🦀️.rs:259`), hole assignment by smallest enclosing outer (`:188-196`), cancellation of opposite edges preserves winding (`:80-125`).
- Trace: pixel-centre tie fallback (`trace/🦀️.rs:172`), coverage check against mask (`:166-181`), exact base contours when simplify is 0 (`:119`).
- Stroke: dash pattern with zero total or no gap is solid (`stroke/🦀️.rs:263-266`), round tolerance in device units (`:92`, `:155`).
- Renderer applies node transform before clip (`2d/🟦️.ts:146-152`), and `flatten_handle` composes transforms correctly (`store-and-geometry/🦀️.rs:129-141`). Rendering is correct; only booleans and clip geometry are wrong.

## 4. Suggested test additions (not written; read-only audit)

1. Translate then union of two squares must return two squares (W1).
2. Group operand in difference must not be silently empty (W2).
3. Translated clip and double clip (W3).
4. Circle of radius 0.02 with draw tolerance (W6).
5. Translate then rotate order (W5), once intent is confirmed.
6. Round offset with `d = 1000`, `tolerance = 1e-5` asserting sagitta ≤ tolerance (W7).
