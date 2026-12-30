# 🔍️ Read-only audit: shapes, paths and curves of the 2D engine

Scope: flow draw operators, `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw` (EXT), and `🧰️framework/🔨️modules/◻️2d` (MOD), plus the flow drawing kernel they call, `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing` (KER).
Excluded per brief: booleans/offset, style/text, SVG import/export, generation2d.
Method: code reading only. No build, no test run, no git write. Nothing is run; "runtime" claims are derived from the code and are marked as such.

Path aliases used below:
- EXT = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`
- KER = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing`
- MOD = `🧰️framework/🔨️modules/◻️2d`

Note: the separate plugin `✏️s/🔌️plugins/🖍️draw` (about 1555 files) is not the flow operator set and was not audited.

---

## 1. Operator catalogue

Source of truth for behaviour: `EXT/🦀️.rs` `register()` (lines 479-722). The JSON catalogue `EXT/🧩️component/🔣️.json` is a generated copy and is stale (see section 4).

Columns: declared inputs (manifest, `🔣️.json`) vs Rust registered inputs; output; implementation; refusals; degenerate handling.

| # | Operator id | Declared inputs (manifest) | Rust-registered inputs | Output | Implementation | Refusals / checks | Degenerate inputs |
|---|---|---|---|---|---|---|---|
| 1 | `draw.shape.rect` | x, y, width, height (number) | same, defaults 0,0,10,10 (`EXT/🦀️.rs:498`) | drawing | `KER/🧱️kernel-impl/🦀️.rs:7-9` → `rect_segments` (`KER/🗄️store-and-geometry/🦀️.rs:169-172`) | none | negative width/height accepted (mirrored path); no finite check |
| 2 | `draw.shape.ellipse` | cx, cy, rx, ry | same, defaults 0,0,10,5 (`:512`) | drawing | `kernel-impl:11-13` → `ellipse_segments` 4 cubics, K=0.5522847498 (`store-and-geometry:189-202`) | none | zero or negative radii accepted |
| 3 | `draw.shape.circle` | cx, cy, r | same, default r=5 (`:526`) | drawing | `kernel-impl:15-17` → `ellipse_segments(r,r)` (`store-and-geometry:120`) | none | r=0 or negative accepted |
| 4 | `draw.shape.line` | x1, y1, x2, y2 | same (`:540`) | drawing | `kernel-impl:19-21`, Move+Line (`store-and-geometry:121`) | none | coincident points accepted (zero-length line) |
| 5 | `draw.shape.polygon` | points (list) | same (`:548`) | drawing | `kernel-impl:23-28`, closed if >2 points (`store-and-geometry:174-187`) | <3 points → `InvalidInput` (`kernel-impl:24-26`) | duplicate and collinear points accepted; non-numeric coords become 0.0 (see 3.5) |
| 6 | `draw.path.polyline` | points (list) | same (`:553`) | path (open) | `kernel-impl:30-35` | <2 points → `InvalidInput` (`kernel-impl:31-33`) | duplicates accepted |
| 7 | `draw.path.rect` | x, y, width, height | same (`:564`) | path (closed) | `kernel-impl:37-39` | none | negative size accepted |
| 8 | `draw.style.fill` | drawing, colorR/G/B/A | same, colour defaults 1,1,1,1 (`:580-583`) | drawing | `set_fill(Solid)` (`kernel-impl:41-43`) via `read_rgba` (`EXT/🦀️.rs:58-65`) | none | missing R/G/B → 0.0 silently; no clamp; 0..1 range assumed, not documented |
| 9 | `draw.style.stroke` | drawing, width, colorR/G/B/A | same, width default 1.0 (`:600`) | drawing | `set_stroke` with **hard-coded** Butt cap, Miter join, empty dash (`EXT/🦀️.rs:279`) | none | width `unwrap_or(1.0)` (`:278`); negative width accepted; no stroke geometry built (see 4) |
| 10 | `draw.xform.translate` | drawing, dx, dy | same (`:619`) | drawing | `translate` → `multiply` (`kernel-impl:53-55`) | none | no finite check |
| 11 | `draw.xform.rotate` | drawing, angle | same (`:627`) | drawing | `rotate` (`kernel-impl:57-59`) → `Affine2D::rotate` uses **radians**, about origin only (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:125-128`) | none | angle unit undocumented; no pivot input |
| 12 | `draw.xform.scale` | drawing, sx, sy | same, sy defaults to sx (`:334`) | drawing | `scale` (`kernel-impl:61-63`), about origin | none | sx=0 accepted (degenerate); negative = mirror |
| 13 | `draw.group.merge` | a, b | same (`:646`) | group | `group` (`kernel-impl:65-72`) | empty children → `InvalidInput` (`kernel-impl:66-68`) | only two inputs exposed, kernel takes any count |
| 14 | `draw.bool.union` | a, b | same (`:651`) | path | `bool_operation` (`kernel-impl:149-154`) | — | **out of scope** (booleans). Operands' transforms are dropped (see 3.2) |
| 15 | `draw.bool.difference` | a, b | same (`:656`) | path | as 14 | — | out of scope |
| 16 | `draw.bool.intersection` | a, b | same (`:662`) | path | as 14 | — | out of scope |
| 17 | `draw.text` | x, y, text, size | x, y, text, size **and family** (`:681`) | drawing | `text()` (`kernel-impl:111-115`) | finite and size>0 check, 4096-byte limit | **out of scope** (text). Manifest lacks the `family` input (see 4) |
| 18 | `draw.gradient.linear` | drawing, x1,y1,x2,y2, start RGBA, end RGBA | same (`:690-715`), stops fixed at offset 0 and 1 (`EXT/🦀️.rs:451`) | drawing | `linear_gradient_fill` (`kernel-impl:49-51`) | none | x1==x2 and y1==y2 not checked |
| 19 | `draw.clip.apply` | target, clip | same (`:717`) | drawing | `apply_clip` (`kernel-impl:117-120`) | none | clip transform ignored; Group/Text clip becomes empty (see 3.2) |
| — | `draw.draw.drawing` | drawing, handle, kind → drawingOut, handleOut, kindOut, errors | **not registered** | — | **no implementation** (`grep` finds it only in `EXT/🧩️component/🔣️.json`) | — | manifest-only entry (see 4) |

Counts: 19 operators registered in Rust, 20 in the manifest. The kernel trait also exposes `bool_xor` and `bool_op_many` (`KER/🧰️kernel-trait-and-engine/🦀️.rs:42-43`) and a radial gradient fill (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:58`), which no operator uses.

Cancellation: all draw operators are `OperatorPlanAdmission::immediate` (`EXT/🦀️.rs:122`, same in all 19). None reports progress or accepts cancel. The text operator has a cancel handler (`EXT/🦀️.rs:773`), the shape operators do not.

---

## 2. Per-operator verdicts (what the code does vs what it declares)

- Rect, ellipse, circle, line, polygon, polyline, rect path: inputs match the manifest, the result is correct geometry for valid input, and the refusals are only the point-count checks (rows 1-7). Missing: finite checks, sign checks, zero-size checks.
- Fill and stroke: channel names match the manifest (`EXT/🦀️.rs:569-611`), but stroke exposes no cap, join, miter or dash inputs and the kernel defaults are hard-coded (row 9).
- Translate, rotate, scale: inputs match. Composition is reversed for non-commuting operators (3.1). Rotate is radians with no unit in the declared input (3.4).
- Group: correct and refuses empty groups. Only two inputs are exposed.
- Gradient: inputs match. Two fixed stops, linear only.
- Clip: inputs match. The clip operand's own transform is ignored (3.2).
- `draw.draw.drawing`: declared but absent from Rust (section 4).

---

## 3. Findings ranked: wrong results first

### 3.1 Transform composition is reversed for non-commuting operators (wrong result)
- `Affine2D::multiply(self, other)` computes `self * other` (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:134-138`).
- Each new transform is appended as `entry.transform.multiply(new)` (`KER/🧱️kernel-impl/🦀️.rs:53-62`). So the newest operator is applied to the geometry first, not last.
- Hand check (not run): Rotate(90°) then Translate(10,0) applied to the origin gives `(0,10)`. The intuitive chain result is `(10,0)`.
- The existing test `rotate_and_scale_compose_into_transform` (`KER/🧪️tests/🔬️drawing-kernel/🦀️.rs:146-158`) uses a uniform scale, which commutes with rotation, so it cannot detect this. No test pins the order of non-commuting operators.

### 3.2 Operand transforms are dropped by clip and booleans (wrong result)
- `node_to_segments` reads only `node`, never `transform` (`KER/🗄️store-and-geometry/🦀️.rs:116-127`).
- `apply_clip` uses `self.entry(clip)?.node` (`KER/🧱️kernel-impl/🦀️.rs:118`). A clip shape that was translated, rotated or scaled is used at its untransformed position.
- `bool_operation` does the same for both operands (`kernel-impl:150-151`). So `Union(Translate(a,10,0), b)` ignores the translation. The boolean agent should check this too, since the root cause is in shared kernel code.
- Group or Text clip/operand: `node_to_segments` returns an empty segment list (`store-and-geometry:124-125`). The result is a silent empty clip or boolean. The renderer's handling of an empty clip is not checked.

### 3.3 Scene bounds ignore transforms and some shapes (wrong result in scene size)
- `scene_bounds` reads raw node coordinates, not the transform (`KER/🗄️store-and-geometry/🦀️.rs:216-241`). Only Rect, Circle, Ellipse and Text are considered; Line, Polygon and Path fall into `_ => {}` (`:237`).
- Effect: a shape moved far away, or a polygon or path beyond 512 units, is clipped by the scene viewport. `flatten_scene_sync` sets `width`/`height` from this (`:150-151`).
- The export consumer is not audited (excluded), but the bounds calculation is in the shape area. The existing test (`KER/🧪️tests/🔬️drawing-kernel/🦀️.rs:412-421`) only covers an untransformed rect and text.

### 3.4 Rotate angle is radians, undocumented, and tested with a degrees-like value (likely wrong result for users)
- `Affine2D::rotate` uses `angle.sin_cos()` (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:125-128`) → radians.
- The operator declares `angle` with no unit (`EXT/🧩️component/🔣️.json` and `EXT/🦀️.rs:627`).
- The operator test passes `45.0` and asserts only that the handle changed (`EXT/🧪️tests/🔬️unit/🦀️.rs:186-193`). A user who types 90 gets 90 rad ≈ 14.3 turns.
- Rotation is about the origin only (no pivot input).

### 3.5 Silent coercion of bad input to zero or defaults (wrong result, no error)
- `read_point_list` turns a non-numeric x or y into `0.0` (`EXT/🦀️.rs:52-53`, `unwrap_or(0.0)`). Points that fail to parse become the origin. Non-numeric list keys are dropped silently (`:47`, `filter_map`).
- `read_rgba` defaults missing R, G, B to 0.0 and missing A to 1.0 (`EXT/🦀️.rs:58-65`).
- Stroke width defaults to 1.0 on any read failure (`:278`). Scale `sy` defaults to `sx` on any read failure (`:334`).
- `read_channel_number` returns `MissingInput` only for a missing key. A key that is present but not numeric is not checked here.

### 3.6 Missing validity checks on primitives and transforms (degenerate and huge inputs)
- No finite or sign checks in `rect`, `ellipse`, `circle`, `line`, `rect_path`, `translate`, `rotate`, `scale`, `group`, `set_fill`, `set_stroke`, `linear_gradient_fill` (`KER/🧱️kernel-impl/🦀️.rs:7-72`). Only `text` checks finiteness (`:112`).
- NaN and infinity: kernel accepts them. `StoredNode::encode_pack` uses `serde_json::to_vec` (`KER/🧰️kernel-trait-and-engine/🦀️.rs:119-121`), and `derive_node` encodes before storing (`KER/🗄️store-and-geometry/🦀️.rs:57-62`). Runtime is not run; from serde_json's known behaviour, non-finite floats serialise as `null`, which fails to decode later at `entry()` (`store-and-geometry:90-92`). The operator then returns `InvalidInput` with an opaque message.
- Zero or negative radii, zero scale and negative widths are accepted and produce degenerate geometry with no error.
- Huge finite values: the kernel has no bound. The flatten and stroke engines refuse coordinates beyond 1e9 (`MOD/🛤️path/📏️flatten/🦀️.rs:28,32`; `MOD/🛤️path/🖊️stroke/🦀️.rs:70,86`). A drawing accepted by the kernel can therefore be unrenderable through those engines. Whether the renderer uses them is not checked.

### 3.7 Path construction is limited to polylines, rect and polygon (missing, see section 5)
- `PathSegment` supports Quad, Cubic and Arc (`MOD/⚙️engine/🦀️.rs:27-34`). No operator can build a quadratic, cubic or arc path. The only curves come from the internal ellipse builder.

### 3.8 Flatten and stroke engines are not used by any draw operator
- `DrawingStore` never calls `PathFlattenJob` or `StrokeOutlineJob` (`KER/🧱️kernel-impl/🦀️.rs`, `KER/🗄️store-and-geometry/🦀️.rs`). A grep for those types outside MOD found no production caller in the flow draw path. The renderer side was not checked.
- Consequence: `draw.style.stroke` stores a style record. Stroke geometry is implemented and tested in MOD but is not reachable from the draw operators.

---

## 4. Catalogue and contract drift

- `draw.draw.drawing` is in `EXT/🧩️component/🔣️.json` but has no Rust implementation and no registration (`grep` confirms the id appears only there). Promised but missing.
- The generated manifest is stale in other places: the `draw.drawing` schema lacks the `projection` field that Rust adds (`EXT/🦀️.rs:113` versus the JSON's two fields `handle` and `kind`), and `draw.text` lacks the `family` input (`EXT/🦀️.rs:681`).
- The manifest test only checks two substrings (`EXT/🧪️tests/🔬️unit/🦀️.rs:40-44`). It does not compare the manifest with the registry, which is why this drift is not caught.
- The TypeScript drawing contract `MOD/📐️drawing-contract/🟦️.ts` declares text `font`, `anchor`, `baseline` (`:28`) and scene `opacity` (`:17`). Rust text carries `family` and no operator sets opacity. Opacity is always 1.0 because `register` hard-codes it (`KER/🗄️store-and-geometry/🦀️.rs:73`); the scene default is at `KER/🧭️kernel-types-and-path-segments/🦀️.rs:184-185`.

---

## 5. Concurrency and cancellation

- The whole kernel sits behind one global `Mutex<DrawingStore>` (`KER/🌉️json-bridge/🦀️.rs:6`, `with_drawing_kernel` at `:58-61`). Every draw operator serialises on it.
- The boolean job runs up to `max_work: 100000000` inside that lock (`KER/🧱️kernel-impl/🦀️.rs:174`). Its loop has no cancel point (`:176-189`). Long booleans freeze every draw operator. This conflicts with the immediacy rules.
- Flatten and stroke expose `cancel()` (`MOD/🛤️path/📏️flatten/🦀️.rs:135`, `MOD/🛤️path/🖊️stroke/🦀️.rs:314`) but no draw operator uses them.

---

## 6. Existing tests and third-party oracles

Shape and draw tests (what is covered):
- Extension unit tests cover each operator's happy path and the two point-count refusals (`EXT/🧪️tests/🔬️unit/🦀️.rs:22-290`). Translate, rotate and scale tests assert only that the handle changed, not the geometry (`:177-200`).
- Kernel tests cover SVG and PDF output of each primitive, translate of the origin, and a commuting rotate+scale (`KER/🧪️tests/🔬️drawing-kernel/🦀️.rs:5-160`). Ellipse curve count is checked with a local string counter, not a third-party oracle (`:457-458`).
- Not covered: non-commuting composition, transformed clip or boolean operands, transformed scene bounds, zero or negative radii, NaN and infinity, huge values, cancellation.

Flatten and stroke tests (MOD):
- Shared fixtures with budget-independence, cancellation, invalid-input refusal and retirement (`MOD/🛤️path/📏️flatten/🧪️tests/🦀️.rs:22-75`; `MOD/🛤️path/🖊️stroke/🧪️tests/🦀️.rs:7-32`).
- Third-party oracles: stroke uses `sharp` (`MOD/🛤️path/🖊️stroke/🧪️tests/🔮️oracle/🟦️.ts:2`) and `@napi-rs/canvas` (`MOD/🛤️path/🖊️stroke/🧪️tests/🟦️.ts:5`). Flatten uses `sharp` and `three` (`MOD/🛤️path/📏️flatten/🧪️tests/🟦️.ts:3,5`). Whether these oracles compare against the actual stroke region was not verified.
- Not checked: the numeric accuracy of the arc flattening (`flatten/🦀️.rs:45-65`) and stroke join geometry, since no test run was done.

Policy note (not a bug): the drawing kernel uses `serde` and `serde_json` at runtime (`KER/🧰️kernel-trait-and-engine/🦀️.rs:106-125`). The rule says to avoid runtime third-party libraries or put them behind an interface.

---

## 7. Gaps for a working parametric 2D drawing tool

Ranked by how much they block parametric work. Each item notes what the code already has.

Wrong results to fix first (section 3): composition order (3.1), transforms in clip and booleans (3.2), scene bounds (3.3), radian rotate with no unit (3.4), silent coercion (3.5), validity checks (3.6).

Promised but missing:
1. Catalogue entry `draw.draw.drawing` with no implementation (section 4).
2. Stroke geometry is not reachable from any draw operator (3.8). Cap, join, miter and dash exist in the stroke engine (`MOD/🛤️path/🖊️stroke/🦀️.rs:5-11`) but are not exposed.
3. Radial gradient exists in the kernel (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:58`) with no operator. Multi-stop gradients are not supported (two fixed stops, `EXT/🦀️.rs:451`).
4. XOR and n-ary union exist in the kernel trait (`KER/🧰️kernel-trait-and-engine/🦀️.rs:42-43`) with no operator (out of scope to fix here, but a gap).
5. `draw.drawing` opacity exists in the scene type (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:184-185`) with no operator.

Useful for a parametric tool, not yet present:
1. Arc (SVG-style radii and flags, or centre/start/end angles). Engine support exists in flatten (`MOD/🛤️path/📏️flatten/🦀️.rs:48-65`), no operator.
2. Quadratic and cubic Bezier segments, and a path builder with move, line, curve, close. `PathSegment` already has the variants (`MOD/⚙️engine/🦀️.rs:27-34`).
3. Smooth curve through points (Catmull-Rom or spline).
4. Regular polygon (n sides), star, rounded rectangle (corner radius). Each is a generator over existing primitives.
5. Rotate and scale about a pivot. Today only the origin is possible (`KER/🧭️kernel-types-and-path-segments/🦀️.rs:121-132`).
6. Arbitrary affine matrix operator (the `Affine2D` type already exists).
7. Explicit angle unit (degrees with a conversion, or documented radians).
8. Bounds query: a transformed bounding box for a drawing (needed for layout, fixes 3.3 for users).
9. Dash, cap and join inputs on stroke, and miter limit.
10. Cancellation and progress for booleans and any large flatten or stroke job.
11. Validity errors for zero or negative sizes where geometry is meaningless (rect, circle, ellipse, polygon area zero).

---

## 8. Not checked

- Renderer and export consumers of `SceneNode`, `DrawingScene` bounds, and clip segments (excluded export; renderer not audited). Whether an empty clip renders as nothing or everything.
- Whether any renderer uses flatten or stroke output, and whether it applies the transform to local-space contours (flatten and stroke emit local coordinates, `MOD/🛤️path/📏️flatten/🦀️.rs:86`, while tolerance is device-space).
- Runtime behaviour of any operator (no tests or builds run). All "wrong result" claims in section 3 are from reading and hand computation.
- Whether `serde_json` serialises NaN as `null` in the version used (behaviour assumed from known serde_json behaviour).
- Numeric accuracy of arc flattening and stroke joins.
- Booleans internals (excluded), text (excluded), SVG import and export (excluded), generation2d (excluded).
