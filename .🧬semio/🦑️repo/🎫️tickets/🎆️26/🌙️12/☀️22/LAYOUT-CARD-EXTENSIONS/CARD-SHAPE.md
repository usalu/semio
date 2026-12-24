# Shape card (lane `shapes`)

`S` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🔷️shape`

## Before

Ellipse, rounded rectangle (one radius), polygon, star; fill, stroke, stroke width, dash length. No line, no arrow heads, no cap or join choice.

## Added

| Field | Values and bounds | Default |
|---|---|---|
| `shape` | adds `line` | `ellipse` |
| `regular` (flag) | circle, square, regular polygon or star instead of stretching to the frame | `false` |
| `direction` | `horizontal`, `vertical`, `falling`, `rising` | `horizontal` |
| `separateCorners` (flag) | use the four radii instead of `radius` | `false` |
| `radiusTopLeft`, `radiusTopRight`, `radiusBottomRight`, `radiusBottomLeft` | 0..10000; shrink together when they do not fit | 0 |
| `cap` | `butt`, `round`, `square` | `butt` |
| `join` | `miter` (limit 10), `round`, `bevel` | `round` |
| `gap` | 0..1000; 0 means as long as the dash | 0 |
| `startArrow`, `endArrow` | `none`, `triangle`, `open`, `bar`, `dot` | `none` |
| `arrowSize` | 2..20 stroke widths | 4 |

`corners` (3..64) is the polygon side count. Every field and option has an English and a German label.

Behaviour:

- Everything stays inside the frame: line ends are inset by the reach of cap and head, mitred polygons and stars shrink until the tips fit, a clip is the fallback for degenerate frames.
- Heads are limited by the frame and share a short line without meeting; a head that would be narrower than the stroke is left out.
- A translucent line with heads fades as one group.
- Numbers are clamped to their bounds in the job, dashes are at least 0.25 long, a frame without positive finite size is refused (`card.shape.size`).
- Content that used only the earlier fields is drawn as before (ellipse, rectangle, polygon, star).

## Files

- `S/🦀️.rs`
- `S/🧫️fixtures/🔣️cases.json` (18 cases)
- `S/🧪️tests/🦀️.rs`
- `S/🧪️tests/🟦️.ts` (new): librsvg against native Skia drawing for 10 cases, and no ink outside the frame for every written SVG

## Tests run

- `card-tests.sh 🔷️shape`: contract 7 pass, 0 fail; shape 9 pass, 0 fail
- `bun test S/🧪️tests/🟦️.ts C/🧪️tests/🟦️.ts`: 6 pass, 0 fail, over 210 SVGs
- `card-host-tests.sh`: 18 pass, 0 fail
- Fixture renders and a sweep over frames, caps, heads and joins were inspected by eye.

## Not verified

- Lines, heads and the new fields in the running app: inspector, canvas preview, PDF, PNG, DXF and DWG.
- `cargo check` of the crate (workspace lints): queued, stopped at close-out before it produced a result.
- The contract's reference raster draws strokes round and undashed, so caps, joins and dashes are checked through the SVG renderers only.

## Open

### Gradient fill (needs a contract change; to be done as one change after the card host and export lanes land)

Not expressible today: `CardPath.fill` is `Option<CardColor>`.

1. `🃏️card/🖍️drawing`: `enum CardFill { Solid(CardColor), Linear { from, to, stops }, Radial { center, radius, stops } }` with `CardStop { at: f32, color: CardColor }` (2..=16 stops, ascending, local coordinates, pad spread); `CardPath.fill` becomes `Option<CardFill>`.
2. Follow-ups: `CardDrawing::bytes`; laws `rasterize`, `svg`, `check_drawing`; schema JSON and TS twin; card-host paint and encode (SVG `linearGradient` and `radialGradient`; PDF shading types 2 and 3 clipped to the path, soft mask when stop alphas differ); canvas preview node (the framework canvas needs gradient paint); PNG raster; DXF and DWG (gradient hatch, else mean colour).
3. Shape card fields: `fillKind` (`solid`, `linear`, `radial`), `fillEnd` (colour), `fillAngle` (0..360).

### Inspector

The descriptor cannot say when a field applies, so all 21 fields show for every shape (arrow fields on an ellipse, corner radii on a line). A `visible when` rule on `CardField` would fix this for every card kind.
