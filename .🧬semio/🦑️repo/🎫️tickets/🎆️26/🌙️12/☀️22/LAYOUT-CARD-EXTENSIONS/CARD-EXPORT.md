# Card export per format

Measured on one 260×260 page with cards of all five kinds: shape (4), vector, image, text, model (lines and shaded).
Difference = mean absolute channel error over white, 0 to 1. Reference = the card laws' SVG rendered by `sharp`.

## Ran and passed

`layout-cargo.sh` in the frozen clone: card-host 10/10, layout-engine lib 15/15, engine-export lib 21/21,
engine-export `cards` 5/5, layout-io 43/43 (lib 4, drawing birth 3, interchange 36).

Oracles: `card-export-oracle.mjs` (exit 0, threshold 0.01 on the page) and `card-dxf-oracle.mjs` (report only).

| Card | SVG (sharp) | PDF (pdf.js) | PNG (vs sharp reference) | PNG (vs laws raster) | DXF (own parser) |
|---|---|---|---|---|---|
| page | 0.00033 | 0.00210 | 0.00254 | 0.00724 | 0.08657 |
| shape plain | 0.00041 | 0.00357 | 0.00167 | 0.00420 | 0.07573 |
| shape star (translucent) | 0.00134 | 0.00205 | 0.00175 | 0.00160 | 0.04599 |
| shape dashed | 0.00014 | 0.00409 | **0.01069** | **0.04814** | 0.06297 |
| shape turned | 0.00043 | 0.00300 | 0.00189 | 0.00318 | 0.11224 |
| vector (opacity 0.5) | 0.00112 | 0.00392 | 0.00435 | 0.00242 | 0.33892 |
| image | 0.00010 | 0.00405 | 0.00208 | 0.00260 | 0.46362 |
| text | 0.00038 | 0.00277 | 0.00501 | **0.01204** | 0.03628 |
| model lines | 0.00045 | 0.00337 | 0.00556 | **0.01122** | 0.01556 |
| model shaded | 0.00017 | 0.00021 | 0.00020 | 0.00413 | 0.16064 |

The PNG test gates the page against the laws raster at 0.015; the oracle gates the page at 0.01. Neither was changed.
Per-card values are not gated. Those above 0.01 outside DXF:

- Dashed: the laws raster draws strokes undashed (0.048). Against the dashed SVG reference it is 0.0107: antialiasing
  of many short dash ends inside a small box.
- Text and model lines: thin glyph edges and hairlines against a four-samples-per-pixel raster; 0.005 to 0.006 against
  the `sharp` reference.

## DXF

- Read back only by `card-dxf-oracle.mjs`, a parser written for this check. It shares no code with the writer but is not
  a third-party reader. The repo's stdio DXF oracle uses the `dxf` crate, which is not in the local cargo registry, and
  nothing else in `node_modules`, the bun cache or cargo's registry reads DXF. Nothing was downloaded.
- One page: 5324 SOLID, 113 POLYLINE, layer `page-1`, colours 21, 94, 150, 169, 174, 177.
- Fills of any shape, with holes, fill rule and clips, become SOLID trapezoids and triangles. The test
  `dxf_fills_concave_outlines_and_holes_with_solids` checks a concave even-odd path with a hole by area.
- Losses: colours are the nearest AutoCAD index (plain shape 0.076); no transparency (vector 0.34); embedded images
  and shaded models are raster and are dropped (image 0.46, model shaded 0.16); no caps or joins.

## DWG

- **Self-check only**: our bytes decoded by our own reader (`decode_dwg`). Face count equals the DXF SOLID count,
  fill faces have invisible edges (15), polylines carry widths and more than three colours. No independent DWG reader
  exists locally.
- Fixed here: DWG export dropped all line widths and face flags, because `encode_drawing` wrote the native-geometry
  projection of the snapshot instead of the snapshot.
- Fills are `3DFACE`: filled only in shaded views. In a 2D wireframe view the coloured outline shows.
- Same losses as DXF.

## IDML

Each card holds one embedded PNG of at most one megapixel (test counts them). Not rendered by any third party.
A re-import gives an image, not a card.

## Orientation of DXF and DWG

The semio drawing is `y`-down (the SVG and raster writers take its coordinates unchanged); DXF and DWG are `y`-up. The
flip lives in the two drawing codecs only:

- Export mirrors about the page height (`y' = height - y`; the content's bottom when there is no page) and records the
  page as `$EXTMAX` / the header extents.
- Import mirrors back about those extents, else about the top of the content, never about a negative height.
- Arcs keep their radii and turn the other way (so a bulge changes sign), rotated axes and group rotations negate, text
  keeps its insertion point. DXF import now reads polyline bulges and the `SOLID` corner order 1, 2, 4, 3. DXF export
  flattens arcs by their real sweep (it assumed counterclockwise). `INSERT` blocks and text rotation are not carried by
  the drawing model, so there is nothing to flip.

| Producer or consumer | Change |
|---|---|
| Layout, draw, generation2d, puzzle2d exports (`y`-down pages) | none |
| gis world drawing and its DXF/DWG import | now `y`-down about `K = max(lat, 0)`; files still hold `(lon, lat)` |
| raster DWG import | its own flip removed (`page_drawing_cropped`) |

The fixture is `🖊️drawing/🚪️io/🧫️fixtures/🔣️upright.json`. `card-dxf-oracle.mjs` renders `y`-up from `$EXTMAX` and fails
when the upside-down rendering matches better. The gis and raster changes are not compiled: their workspaces were not
built.

## Fixed while measuring

- `CardServices::outline` reported zero width for a space, which glued words together in the preview and every export
  (`outline_advances_count_spaces`).
