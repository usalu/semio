# 📋️ Retained coverage, 2D draw operators

Read, not run (2026-12-23). Live tree plus the `generation3d-next/apply-all.sh` patch list (78 patches) on a scratch copy; 07 and 08 did not apply there (UI/labels only, no draw files). Paths: E = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`, S = same folder, K = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing`, V = `…/🌊️flow/🖼️preview/✏️drawing/🦀️.rs`, G = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`, N = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`. K `🔣️wire` = `🔐️scene-read/🔣️wire/🦀️.rs`, K `📝️text` = `🔐️scene-read/📝️text/🦀️.rs`. Line numbers are live.

## Execution: no operator-level difference

The 3D pattern (retained job refusing what `evaluate` does) does not occur. All 62 live operators are `immediate_operator!`: `step_plan` hands the input back and the retained engine calls the same `evaluate` through `registry.dispatch` (`N/⏱️evaluation/🦀️.rs:197`; macro `🌊️flow/🗃️operators/✍️authoring/🦀️.rs:14-28`). List broadcast uses the same limits (65 536 runs, 8 levels, `N/📔️registry/🗺️mapping/🦀️.rs:13-19`). The stack's staged booleans and offset run the same future as `evaluate` (`⏳️staged/🦀️.rs`); only refusal texts are cut to 512 bytes. No other flow extension yields `draw.drawing` for a 2D graph (brep only registers the draw module in its own inferences).

The gaps are on the **read side**: what the editor, viewer and export can get back from a drawing handle.

- **P1 preview blank.** A drawing crosses as handle, kind, projection, name (`S 🧰️values/🦀️.rs:164-166`). Projection exists only for an untransformed, unclipped, opaque rect node with solid fill and butt/miter stroke (`K 🔣️wire:53-72`); otherwise it is `""` (`:39`). V `:240` falls back to the kernel scene only for `"unsupported"`, so `""` fails to decode and returns no layers (V `:243`). This holds in one process too.
- **P2 export refused.** The editor export renders handles with `render_scene_json` in its own process (`G/✏️editor/📤️svg-file/🧵️work/🦀️.rs:79`; `G/🚪️io/📤️export/📄️page/🦀️.rs:57-58` refuses the error). The handles live in the draw component's store; the guest offers only `evaluate`, `evaluateCancel`, `readText`, `readTextCancel` and nothing imports drawing packs into the host. The product editor does not link the draw crate (dev-dependency of `2d-io` only). Assumes the usual one-instance-per-component deployment (`Linked` sharing a store was not found); confirm in the browser. A fix to P1 by falling back to the host kernel would fail the same way: a retained scene read from the extension is missing.
- **P3 text.** Text is requested only for direct output ports whose `kind` is `text` (`G/🧵️preview-eval/📝️text/🔎️candidate/🦀️.rs:115`, `:130`): never inside a list or group. Clip or gradient is Unsupported (`K 📝️text:25-27`). The viewer requests no text at all (`G/👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs:42`). Live text replies send butt/miter and no dash (stack 03 fixes).

## Live operators (62)

"Retained accepts" = what `evaluate` accepts. The first citation is the table row. B = preview blank (P1) and export refused (P2).

| operator | retained accepts | refuses / partial | file:line | missing in the retained UI |
|---|---|---|---|---|
| draw.shape.rect | x y width height | negative size | E `🦀️.rs:224`; S `🔷️shapes/🦀️.rs:22` | preview OK (identity, solid); export refused (P2) |
| draw.shape.ellipse | cx cy rx ry | negative radius | E `🦀️.rs:225`; S `🔷️shapes/🦀️.rs:31` | B |
| draw.shape.circle | cx cy r | negative radius | E `🦀️.rs:226`; S `🔷️shapes/🦀️.rs:40` | B |
| draw.shape.line | two points | negative/non-finite (kernel) | E `🦀️.rs:227` | B |
| draw.shape.polygon | list of point/vector | >20 000 points; non-point item; <3 points | E `🦀️.rs:228`; S `🧰️values/🦀️.rs:66`, `:60`; K `🧱️kernel-impl/🦀️.rs:36` | B |
| draw.shape.star | numbers | count outside 2..500 | E `🦀️.rs:229`; S `🔷️shapes/🦀️.rs:66` | B |
| draw.shape.roundedRect | numbers | negative size/radius | E `🦀️.rs:230`; S `🔷️shapes/🦀️.rs:76` | B |
| draw.shape.sector | numbers | r=0 or sweep=0 | E `🦀️.rs:231`; S `🔷️shapes/🦀️.rs:88` | B |
| draw.shape.ring | numbers | inner ≥ outer | E `🦀️.rs:232`; S `🔷️shapes/🦀️.rs:106` | B |
| draw.shape.regularPolygon | numbers | sides outside 3..1000 | E `🦀️.rs:233`; S `🔷️shapes/🦀️.rs:121` | B |
| draw.shape.grid | numbers | columns/rows outside 1..500 | E `🦀️.rs:234`; S `🔷️shapes/🦀️.rs:132` | B |
| draw.shape.arrow | numbers | equal points | E `🦀️.rs:235`; S `🔷️shapes/🦀️.rs:158` | B |
| draw.shape.dimension | numbers, label, family | decimals ∉0..9; unknown family; equal points/size 0; yields a group | E `🦀️.rs:236`; S `🔷️shapes/🦀️.rs:178`, `:180`, `:183`, `:213` | B; its label text is lost too (P3) |
| draw.path.polyline | list of points | <2 or >20 000 points | E `🦀️.rs:237`; K `🧱️kernel-impl/🦀️.rs:44`; S `🧰️values/🦀️.rs:66` | B |
| draw.path.rect | numbers | negative size | E `🦀️.rs:238`; S `🛤️paths/🦀️.rs:25` | B |
| draw.path.arc | numbers | r=0 or sweep=0 | E `🦀️.rs:239`; S `🛤️paths/🦀️.rs:40` | B |
| draw.path.quadratic | numbers | non-finite / >1e9 | E `🦀️.rs:240`; K `🚨️refusal/🦀️.rs:76` | B |
| draw.path.cubic | numbers | non-finite / >1e9 | E `🦀️.rs:241`; K `🚨️refusal/🦀️.rs:76` | B |
| draw.path.spline | list of points, closed | <2 or >20 000 points | E `🦀️.rs:242`; S `🛤️paths/🦀️.rs:70` | B |
| draw.path.svg | path data text | >20 000 segments; bad syntax | E `🦀️.rs:243`; S `📐️geometry/🦀️.rs:617`, `:543-614` | B |
| draw.path.close | drawing (group outlines) | text/empty: no outline | E `🦀️.rs:244`; S `🛤️paths/🦀️.rs:90` | B |
| draw.path.reverse | drawing | text/empty: no outline | E `🦀️.rs:245`; S `🛤️paths/🦀️.rs:90` | B |
| draw.path.offset | drawing, distance | collapse refused; live: one uninterruptible turn (stack: staged job, progress+cancel) | E `🦀️.rs:246`; S `🛤️paths/🦀️.rs:137` | B |
| draw.path.simplify | drawing, tolerance | contour >5000 points; one turn | E `🦀️.rs:247`; S `🛤️paths/🦀️.rs:150` | B |
| draw.path.at | drawing, t | t∉0..1; no length (stack clamps t) | E `🦀️.rs:248`; S `🛤️paths/🦀️.rs:169`, `:172` | none |
| draw.path.divide | drawing, count | count ∉1..10 000 | E `🦀️.rs:249`; S `🛤️paths/🦀️.rs:182` | none |
| draw.style.fill | drawing + color or RGBA | parts ∉0..1 | E `🦀️.rs:250`; S `🧰️values/🦀️.rs:91` | shows only over untransformed rect or direct text; else P1; P2 |
| draw.style.stroke | drawing, width, color, cap, join, dash list | negative width; >64 or all-zero dash | E `🦀️.rs:251`; S `🎨️style/🦀️.rs:28`, `:39` | live: round/square cap, non-miter join or dash blanks even a rect/text (K `🔣️wire/🦀️.rs:70`); stack 03 allows ≤16 dashes; P2 |
| draw.style.opacity | drawing, opacity | ∉0..1 (stack 10 adjusts) | E `🦀️.rs:252`; S `🎨️style/🦀️.rs:50` | opacity≠1 blanks a rect (K `🔣️wire/🦀️.rs:55`); text OK; P2 |
| draw.gradient.linear | drawing, line, two colors | parts ∉0..1 | E `🦀️.rs:253`; S `🧰️values/🦀️.rs:91` | B; text read Unsupported (K `📝️text/🦀️.rs:27`) |
| draw.gradient.radial | drawing, center, r, colors | negative r | E `🦀️.rs:254`; S `🎨️style/🦀️.rs:75` | B; text read Unsupported |
| draw.xform.translate | drawing, dx dy | — | E `🦀️.rs:255` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.rotate | drawing, angle | — | E `🦀️.rs:256` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.scale | drawing, sx sy | zero factor (lifted by stack 03) | E `🦀️.rs:257`; K `🧱️kernel-impl/🦀️.rs:95` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.skew | drawing, ax ay | right angle | E `🦀️.rs:258`; S `🔀️arrange/🦀️.rs:50` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.mirror | drawing, line | — | E `🦀️.rs:259` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.matrix | drawing, 6 numbers | non-finite result | E `🦀️.rs:260`; K `🧱️kernel-impl/🦀️.rs:101-103` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.xform.fit | drawing, box, proportional | empty / no extent; >20 000 points | E `🦀️.rs:261`; S `🔀️arrange/🦀️.rs:74`, `:87` | non-identity result blanks a rect (K `🔣️wire/🦀️.rs:55`); transformed direct text OK; P2 |
| draw.arrange.align | list of drawings | 0 or >1000 drawings | E `🦀️.rs:262`; S `🧰️values/🦀️.rs:117` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.arrange.distribute | list of drawings, axis | 0 or >1000 | E `🦀️.rs:263`; S `🧰️values/🦀️.rs:117` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.array.linear | drawing, count, step | count ∉1..1000 | E `🦀️.rs:264`; S `🔀️arrange/🦀️.rs:124` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.array.polar | drawing, count, center, sweep, turn | count ∉1..1000 | E `🦀️.rs:265`; S `🔀️arrange/🦀️.rs:133` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.array.grid | drawing, columns, rows | product >1000 | E `🦀️.rs:266`; S `🔀️arrange/🦀️.rs:163` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.group.merge | two drawings | — | E `🦀️.rs:267` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.group.named | list, name | 0 or >1000 | E `🦀️.rs:268`; S `🧰️values/🦀️.rs:117` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.group.layers | list, layer numbers | more numbers than drawings | E `🦀️.rs:269`; S `🔀️arrange/🦀️.rs:270` | result is a group: always blank, texts inside lost (P1, P3); export refused |
| draw.bool.union | two drawings | empty result (stack: notice); text operand; live: one uninterruptible turn (stack: staged) | E `🦀️.rs:270`; S `🔀️arrange/🦀️.rs:292`; K `🧱️kernel-impl/🦀️.rs:214` | B |
| draw.bool.difference | two drawings | empty result (stack: notice); text operand; live: one uninterruptible turn (stack: staged) | E `🦀️.rs:271`; S `🔀️arrange/🦀️.rs:292`; K `🧱️kernel-impl/🦀️.rs:214` | B |
| draw.bool.intersection | two drawings | empty result (stack: notice); text operand; live: one uninterruptible turn (stack: staged) | E `🦀️.rs:272`; S `🔀️arrange/🦀️.rs:292`; K `🧱️kernel-impl/🦀️.rs:214` | B |
| draw.bool.xor | two drawings | empty result (stack: notice); text operand; live: one uninterruptible turn (stack: staged) | E `🦀️.rs:273`; S `🔀️arrange/🦀️.rs:292`; K `🧱️kernel-impl/🦀️.rs:214` | B |
| draw.clip.apply | drawing, clip shape | clip without outline; text as clip | E `🦀️.rs:274`; K `🧱️kernel-impl/🦀️.rs:214` | B; clipped text Unsupported (K `📝️text/🦀️.rs:26`) |
| draw.text | numbers, text, size, family, align, angle | >4096 bytes or >256 lines; unknown family | E `🦀️.rs:275`; S `🔤️label/🦀️.rs:14`, `:17` | multi-line/angled = group/transform; shown only in editor on a direct port (P3); export refused |
| draw.text.size | text, size | negative size | E `🦀️.rs:276`; S `🔤️label/🦀️.rs:48` | none |
| draw.inspect.bounds | drawing | empty drawing | E `🦀️.rs:277`; S `🔍️inspect/🦀️.rs:24` | none |
| draw.inspect.area | drawing | > measure limits | E `🦀️.rs:278`; S `🧰️values/🦀️.rs:129`, `:140` | none |
| draw.inspect.perimeter | drawing | > measure limits | E `🦀️.rs:279`; S `🧰️values/🦀️.rs:140` | none |
| draw.inspect.contains | drawing, point | > measure limits | E `🦀️.rs:280`; S `🧰️values/🦀️.rs:140` | none |
| draw.inspect.points | drawing | >20 000 anchors | E `🦀️.rs:281`; S `🔍️inspect/🦀️.rs:72` | none |
| draw.inspect.count | drawing | — | E `🦀️.rs:282` | none |
| draw.inspect.name | drawing | — | E `🦀️.rs:283` | none |
| draw.export.svg | drawing | kernel errors only | E `🦀️.rs:284` | none |
| draw.export.pdf | drawing | kernel errors only | E `🦀️.rs:285`; S `🔍️inspect/🦀️.rs:115` | none |

## Added by the stack (8, total 70)

| operator | retained accepts | refuses / partial | file:line | missing in the retained UI |
|---|---|---|---|---|
| draw.path.move | x y | — | stack only | preview blank; export refused |
| draw.path.lineTo | drawing, point | no outline | stack only | same |
| draw.path.curveTo | drawing, controls | no outline | stack only | same |
| draw.path.arcTo | drawing, point, turn° | turn ≥360° | stack `🛤️paths` | same |
| draw.style.fillRule | drawing, rule | — | stack only | sets fill_rule: blanks even a rect (stack `🔣️wire` rectangle_view); export refused |
| draw.bool.unionAll | list | as binary booleans | stack `🔀️arrange` | preview blank; export refused |
| draw.bool.differenceAll | list | as binary | stack `🔀️arrange` | same |
| draw.bool.intersectionAll | list | as binary | stack `🔀️arrange` | same |

## Engine-wide limits (both paths unless noted)

- Request source and dependency ≤ 16 MiB (retained only): `🌊️flow/🧩️extensions/🕸️wasm/🧰️input-preparation-and-envelope-source/🦀️.rs:75`.
- 16 concurrent evaluation jobs per extension, then "capacity remains owned by pending work" (retained only): same file `:202`; `🎫️evaluate-request-admission-and-drive/🦀️.rs:222`.
- Flatten: group depth 256, 65 536 visits (`K 🗄️store-and-geometry/🦀️.rs:36-38`, `:204`).
- Immediate operators report no progress and cannot be cancelled inside their one turn.

## Gaps, most likely met first

1. Any shape other than a plain rectangle is invisible in the preview (circle, line, polygon, path, group, boolean, gradient, any moved rect). 45 live operators always produce such output; fill, stroke, opacity do over most inputs.
2. Editor export refuses every drawing of a draw-component evaluation, rectangles included (P2, not run).
3. Text disappears when mapped over a list, grouped, multi-line, clipped or gradient-filled, and always in the viewer.
4. Styled rectangles vanish: opacity, gradient, transform; live also round caps/joins and dashes (stack adds fillRule).
5. Booleans and offset block without progress or cancel until the stack's staged jobs.
6. Size limits (20 000 points, 1000 copies/drawings, 4096 text bytes): same on both paths.

Counts: 62 live operators, 50 with a retained gap (all that return a drawing); the 12 value, inspect and export-text operators have none. With the stack: 70 and 58.
