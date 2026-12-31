# Section contour visibility audit

A material-hidden mesh still produces visible section contours. A scene containing only a 2×2×2 box with `MeshBasicMaterial.visible = false`, an orthographic camera at z=10 and a section plane through the origin normal to +z renders an SVG containing a black closed rectangle in `section-lines`. The output contains no other content. This was reproduced directly through `drawIconSvg` with repo-managed Bun.

`cutFaces` records material visibility as `CutFace.shown` in `host-ports/🖋️drawing/✂️section/🟦️.ts`; `viewCaps` checks this flag, but `viewLines` in `host-ports/🖋️drawing/🔭️view/🟦️.ts` inserts section lines from all cut faces unconditionally. Filter section line insertion by the cut face's `shown` flag. Exercise visible and invisible bodies, including separate layers and styles, so their grouping and visibility do not interfere. An existing SVG integration test pattern is `host-ports/🎨️material/🧪️tests/🟦️.test.ts`.

A separate case also produces a closed section contour on a visible box from a camera at z=-10 (the retained side of the +z plane), although `viewCaps` intentionally suppresses the cap using `seesSection`. Whether contour suppression should follow the same rule is a rendering design decision; do not assume hidden-line semantics without checking the product contract.
