# Crop corner hover cursor audit

The active crop preview chooses a corner cursor from the angle between the crop frame center and the corner. Consequently an unrotated, wide or tall rectangle shows a one-axis resize cursor for a two-axis corner drag.

Source evidence:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:240` transforms the handle points; lines 246–254 quantize the center-to-handle angle to `ew-resize`, `nwse-resize`, `ns-resize`, or `nesw-resize`; line 443 publishes the crop cursor zones.
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/✂️crop-tool/🦀️.rs:105` captures the selected handle; line 117 passes it to `image_crop_resize`. The latter in `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/✂️crop/🦀️.rs:52` independently applies delta to both axes for corner anchor `[0, 0]`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx:60` resolves pointer coordinates against those zones and sets the element cursor.

For an identity transform and a 200 × 40 crop, the upper-left vector is `[-100, -20]`, quantizing to `ew-resize`. For 40 × 200 the vector is `[-20, -100]`, quantizing to `ns-resize`. The same corner of a square quantizes to `nwse-resize`. Thus the displayed direction changes with aspect ratio even though the same handle controls both axes.

This is source and arithmetic evidence, not an executed browser or Rust regression. It establishes an inaccurate affordance, not lost crop geometry. A follow-up should define expected transformed handle orientations, including rotations and skew, then test the emitted cursor metadata and actual pointer hover before changing it.

## Follow-up implementation

The crop preview now derives each handle direction from the transformed, separately normalized local axes. This preserves orientation under rotation and reflection, and avoids changing the cursor merely because the crop frame or transform has unequal axis scales. For a sheared frame this chooses the angular bisector of the transformed unit axes; a singular basis uses a deterministic fallback. Crop hit testing and geometry are unchanged.

The native metadata regression covers wide/tall frames, a quarter turn, reflection, unequal scales and rotations on either side of the 67.5° cursor boundary. It was added before the implementation, but was not run: even an isolated Rust compiler invocation was held by the repository capacity guard and canceled. The standalone vector-boundary oracle `crop-cursor-boundary-dec30.mjs`, driven by `crop-cursor-boundary-dec30.json`, passed all five cases through `repo tools exec --light node`; this checks the expected directions independently and does not execute Rust or a browser. The previous formula gives `ew-resize` and `ns-resize` for the wide/tall examples, respectively. No mounted or real-browser run was attempted.
