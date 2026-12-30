# 🖼️ Retained SVG export

SVG export now uses retained command work. The scene SVG job scans bounds and writes items in separate slices, reports completed work, and can be dropped on cancellation. It retains the original canvas dimensions, scene contents, item order, SVG formatting and raw text download. Direct synchronous SVG remains available through the same serializer. DXF is unchanged.

The language-neutral slice-size fixture exercises progress and byte parity with the synchronous scene API. A separate line fixture expects the SVG path M2 50L98 50 for a horizontal line fitted to a 100 by 100 canvas. Independent arithmetic in svg-projection-oracle.cjs yields endpoints (2, 50.0000000048) and (98, 50.0000000048), which serialize to those coordinates.

Focused repo test-rust request g49:32 is pending. No native test or actual SVG rasterization has completed. Work is bounded by item count, not the segment or text length inside an individual item; an unusually large single entity can still block one step. The completed SVG string is transferred as one result.

Three.js independently verified the fixture’s projected SVG endpoints in repo run `20261227T005932527Z-24722-utv9st`. This is geometry evidence. Actual native serialization and rasterization remain unverified.
