# 🕳️ 10: style operators of the flow draw extension (patch only)

Patch: `10-style-operators.patch` (38 files, `patch -p1`). Position: after the whole list of `../generation3d-next/apply-all.sh` (it is no longer in the list). Live sources untouched.

## Inventory
Already there, not re-added: XOR (`draw.bool.xor`), opacity (`draw.style.opacity`), stroke caps and joins, binary union, difference, intersection.

## Added
- `draw.style.fillRule` (Fill Rule / Füllregel): `rule` = `evenodd` (default) or `nonzero`.
- `miterLimit` input on `draw.style.stroke` (default 4).
- `draw.bool.unionAll`, `differenceAll`, `intersectionAll`: one `boolean_job` over the list, sliced with progress and cancel like the binary ones. Difference is the first drawing minus all others.
- Opacity and miter limit out of range are adjusted and reported (`draw.style.opacity-limited`, `draw.stroke.miter-limited`, en and de).

## Where the style shows
- Flow kernel: `StoredNode` and `SceneNode` carry `fill_rule` and `miter_limit`, inherited through groups. Booleans, clips, offset, area and contains follow the fill rule. Kernel SVG and PDF write both.
- Preview: layer `fillRule`, stroke `miterLimit`. The preview now always states 4; before, the canvas default of 10 applied, unlike SVG and PDF.
- Drawing model: new `DrawPaint.fillRule` (Rust, JSON schema, GraphQL, proto, TS). Stdio SVG, PDF and PNG paint it; the SVG importer reads it. DXF and DWG fill only simple polygons, where both rules agree.
- generation2d SVG, PDF, PNG and DXF export carry both. The reviewed SVG page fixture changes from miter limit 10 to 4.

## Verified
- Outside libraries: the oracle (`🧪️tests/🔬️oracle/🟦️.ts`, d3-polygon and polygon-clipping) passed under node 24 from the scratchpad with a `bun:test` shim, including every new geometric case.
- `rustfmt` parses the changed Rust files; the changed JSON parses.
- On a scratch copy the current list applied without a reject and this patch applied on top with `patch -p1 -F0`.
- Nothing was compiled; no cargo, bun or repo run.

## To run after applying
- `semio-s-plugin-flow-draw`, `semio-os-flow-drawing`, the flow preview unit tests (Rust and `🖼️scene-layers.test.ts`).
- stdio semio drawing: export, SVG import, SVG, PDF, PNG and schema tests; regenerate the record-spec JSON (follow-up 2 of `apply-all.sh`, needed for `DrawPaint` anyway).
- generation2d `2d-io` unit tests.
- `@semio-tech/flow-extension-draw-rust:package` for the manifest and descriptor.
- No manifest or lock change.

## Open
- `draw.inspect.area` adds nested same-direction contours under nonzero (a square with a square inside reads 136, not 100). Older behaviour, unchanged.
- A Text preview reply carries no miter limit, so a stroked glyph previews with the canvas default.
- The fill rule acts within one shape (compound path), as in SVG, not between the members of a group.

## Review (second reader)
Fixed in the patch:
- Clip lost the fill rule: `region` (used by `apply_clip`) returned the raw outline of a single even-odd shape, so clipping by a ring clipped as a full square. It is now rewound to nonzero outlines. New case: union of a ring-clipped square and a 1x1 square has area 65 (101 before).
- Text preview replies stated no miter limit (canvas 10). They state 4; the two reply fixtures follow. A custom limit on text is still not carried (`TextSceneView` has none).
- Oracle: `bool.union` now applies `clip.apply`.

Checked by reading: signatures, imports, moves, every `StoredNode`/`SceneNode`/`PageItem`/`PageStroke`/`DrawPaint` literal and pattern, derives of `DrawFillRule`, PDF operators, region job ownership. No further compile error found. Default 4 in kernel SVG/PDF, stdio SVG/PDF/PNG, generation2d page and preview. The canvas and wgpu fallback of 10 is reached only without a stated limit.
Recomputed: union/difference/intersection of the three squares 200/25/25, ring area 64, union with 1x1 65.
The draw oracle passes under node with a `bun:test` shim; `rustfmt` parses the two edited Rust files. Nothing compiled.

Open, not changed:
- A group that states a miter limit passes it to a child stroked with the default 4 (the default is stored as absent).
- The SVG importer does not inherit `fill-rule` from a `<g>`.
- `123-corner-radii.patch` shares no file with this patch and applied in the scratch run before it.
