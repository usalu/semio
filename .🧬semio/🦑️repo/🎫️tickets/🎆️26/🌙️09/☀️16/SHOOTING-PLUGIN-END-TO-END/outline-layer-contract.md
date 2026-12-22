# Outline Layer Contract

The reopened task asks for visible, hidden and other appropriate edge layers. Shot drawings had only visible and hidden lines. This contract adds an independently controllable outline layer: the drafting profile line, drawn where a visible edge borders the background.

## Fields

Added to `ShootingDrawing`, its patch, and the `drawing` object of the icon render and export request. All are placed directly after the matching `hidden*` field.

| Field | Type | Default | Range |
| --- | --- | --- | --- |
| `outlineLines` | boolean | `false` | |
| `outlineColor` | string | `#000000` | `^#(?:[0-9a-fA-F]{3}\|[0-9a-fA-F]{6})$` |
| `outlineWidth` | number | `2` | greater than 0, at most 64 |

Labels: "Outline" / "Umriss", "Outline color" / "Umrissfarbe", "Outline width (px)" / "Umrissbreite (px)".

## Classification

1. Visibility classification is unchanged. Hidden spans always belong to `hidden-lines`.
2. With `outlineLines` off, output is byte-identical to the previous output.
3. With `outlineLines` on, each visible span is tested on both sides. The span is offset by 0.25 output pixels along its screen normal, its depth is set to the far plane, and the offset edge goes through the existing visibility classifier. A "hidden" interval there means some occluder covers that side.
4. The outline part of a visible span is the union of the uncovered intervals of its two sides. The rest stays in `visible-lines`. An interval shorter than 2 output pixels is discarded unless it spans the whole visible span, because an interior edge that meets the profile sees background within the offset near its end.
5. No outline part is repeated in `visible-lines`. This holds when `visibleLines` is off: the outline is still drawn, and the rest is dropped.
6. The rule is the same for mesh edges, smooth silhouettes, sampled BRep trims and authored strokes. Holes through which the background shows have an outline too.

## Output

Group order is `background`, `fills`, `hidden-lines`, `visible-lines`, `outline-lines`. The outline is solid, with round caps and joins, and follows `mergeLines` and `lineEasing` like the visible layer. An empty layer emits no group.

## Known limit

A tessellated hole whose chords deviate from the analytic trim by more than 0.25 output pixels covers both sides of the trim, so that part stays in `visible-lines`.
