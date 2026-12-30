# 03 faults and wire

Apply with `patch -p1 < 03-faults-and-wire.patch` from the repo root. Dry run and real apply verified on a copy of the live files; nothing was compiled or run.

## Content

- (a) Operator faults: new code `generation2d.preview.operator-fault` with notice "An operator failed: {en}" / "Ein Operator ist fehlgeschlagen: {de}", built by `preview_eval_operator_fault` from the reply's own message (`english / german` halves). Viewer and editor raise it; the viewer declares the notices. The editor now also settles the window's outstanding reply on a fault (it returned before settling, the viewer already settled).
- (b) Scene-read wire carries cap, join and dash. `StrokeDash` holds at most 16 lengths inline (views stay `Copy`); longer patterns stay non-portable. `RECTANGLE_PROJECTION_MAX_BYTES` 512 → 1024. The text reply's `dash` is optional, absent = solid.
- (d) `scale()` accepts a zero factor, like `transform()`; `DrawingRefusal::ZeroScale` removed.

## Required in the draw extension (not patched, other owner)

`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/📡️text/🦀️.rs` compiles unchanged but sends the constants `butt`/`miter` and no dash, so round or dashed text outlines now show as butt, miter, solid (before: the text was not shown at all). Change `TextStroke` to:

- fields `cap: &'static str` (or `LineCap`), `color`, `dash: Vec<f64>`, `join`, `width`;
- tree keys `["cap", "color", "dash", "join", "width"]`, children from those fields;
- line 208: fill them from `view.stroke` (`stroke.cap`, `stroke.join`, `stroke.dash.lengths()`), plus whatever `Tree` demand or retirement accounting the `Vec` needs.

## Not patched: `txt` export registration (rows must land together with the `🚪️io` owner)

1. `🚪️io/🦀️.rs` `io_registry`: `EXPORT_TXT_DIALECT = { "s.stdio.txt", "utf-8", "*" }`, `compose_export_txt` like the json one over `export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes`, and its `ComposerEntry`.
2. `🌀️generation2d/🦀️.rs` `definition()`: capability `s.procedural.generation2d.composer.txt`, kind composer, descriptor `s.stdio.txt@utf-8/*`, claim composition route `29:s.procedural.generation2d@1/*19:s.stdio.txt@utf-8/*`.
3. `🧬️schema/🦀️.rs:221` `export_stdio_kinds`: add `"stdio.txt"` (already in `🚪️io` `export_stdio_kinds`).

## Not patched: composer export reports are English only (`🚪️io/🦀️.rs`)

Use `"<en> / <de>"`, as the kernel and the draw extension do:

| English | German |
|---|---|
| this format cannot carry a clipped drawing | dieses Format kann keine zugeschnittene Zeichnung aufnehmen |
| this format cannot carry a gradient fill | dieses Format kann keine Verlaufsfüllung aufnehmen |
| this format cannot carry a stroke under an uneven scale or skew | dieses Format kann keine Kontur unter ungleicher Skalierung oder Scherung aufnehmen |
| this format cannot carry this stroke cap, join or dash | dieses Format kann diese Linienenden, Linienverbindung oder Strichelung nicht aufnehmen |
| Generation2dComposerComposition: no source in a known read dialect | Generation2dComposerComposition: keine Quelle in einem bekannten Lesedialekt |
| Generation2dComposer export: build() failed | Generation2dComposer-Export: build() ist fehlgeschlagen |
| Generation2dComposer export: no native or json-bridge source provided | Generation2dComposer-Export: keine native oder JSON-Quelle vorhanden |

The `📤️export/📄️page/🦀️.rs` refusals ("… is not a finite number", "an ellipse radius is negative", "text holds a character no document can carry", …) need the same.

## (d) Reviewed, left as they are

- Non-finite, beyond 1e9, negative sizes, radii, stroke width, dash: no sensible answer (or the draw operator contract refuses them).
- Opacity and gradient offset outside 0..1: clamping would be sensible, but `DrawingKernel` has no channel to say what was adjusted.
- A path of a single move is refused; SVG would draw nothing. Undecided, not patched.
- Text as clip or boolean operand: no outline exists.

## Crates

`semio-os-flow` (drawing, scene-read, preview), `semio-s-artifact-procedural-2d-preview-eval`, generation2d editor and viewer crates. Consumers to type-check: draw extension.

## Tests

- preview-eval: `operator_faults_match_the_shared_fixture`, `🚨️operator-fault/🟦️.test.ts`; `🏭️factory.test.ts`; the fault-notice lint.
- scene-read: `🔣️wire/🧪️tests` (Rust, TS), `🧪️tests/🦀️.rs`, `🦀️rectangle.rs`, `🟦️rectangle.test.ts`, `📝️text/🧪️tests/🟦️.test.ts`.
- preview drawing unit tests (`received_text_layer_keeps_original_unicode_affine_and_style`, `preview_rect_handle_publishes_its_geometry`, `scene_layers_match_the_shared_fixture`).
- drawing kernel geometry: Rust and `🔬️geometry/🟦️.test.ts` (new bounds row `zero-scale-flattens-to-a-line`).
- Draw extension unit and size tests: `TextSceneView` and `RectangleView` grew, so check copy grants.

## Review 2026-12-23 (patch updated; nothing compiled)

- Fixed, compile error: the editor's fault settle ran `turn.result?` and `cx.consume_retained(…)?` (`ValueError`) inside `with_mut`, whose closure returns `Fault`; there is no `From<ValueError> for Fault`. Now `with_original_mut`, as in the viewer, with `settled != Some(true)`.
- Fixed, behaviour: round, square, bevel and dashed text outlines would have drawn as butt/miter solid. The draw extension's text reply now sends cap, join and dash (`📡️text/🦀️.rs`, `TextDash`); `StrokeDash` gained `artifact_retire_leaf!`. The section "Required in the draw extension" above is done. Extension crate to type-check and test.
- Apply order (03:06): 03, 07 and 08 apply cleanly in the `apply-all.sh` order. The full dry run stops earlier, at `01-export-formats-and-styles.patch` (patch 45 of 53), against the live tree; `01a-codecs-merge.patch` exists but is not in the list. 01, 02 and 02a belong to another worker (02/02a were being rewritten during this review).
