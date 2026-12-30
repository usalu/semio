# Preview rendering acceptance

The real candidate test checks visible canvas and serialized mesh and instance geometry, but does not check the rendered frame. A blank canvas with populated host data can satisfy the current checks. Add an asynchronously settled renderer frame or deterministic bounded pixel assertion that distinguishes actual 2D and mixed 3D geometry from the empty background. This is a risk, not an observed candidate failure. No build was run.

## Existing renderer signals

World3d instance-node lines 130–145 writes canvas data-world-geometry-drawn, data-world-geometry-mesh, data-world-geometry-revision and data-world-geometry-vertices inside Three.js onAfterRender for mesh, line and point draws. Candidate acceptance can poll the canvas revision against the surface world geometry revision, require a positive vertex count and correlate the drawn instance with preview data. This proves an issued renderer draw callback for the named geometry and revision, not visible pixels or GPU completion. The signal is in current source; only a candidate browser run proves it is present and exercised in shipped bytes.

A bounded search of Canvas2dHost found no equivalent DOM paint completion signal. Its paint tests use instrumented contexts, useful for isolated logic but not proof of actual candidate raster output. No build was run.

## Current runner review

The current drawing-and-shape-preview case calls preview(drawing), which waits only for a visible canvas, then verifies mixed world geometry and its current draw signal and outline behavior. It never asserts the drawing canvas contains rendered authored ink. The saved screenshot is diagnostic; no pixel content is asserted. A blank 2D canvas can therefore pass this part despite valid outline data. This is a coverage gap, not an observed candidate failure.

A focused follow-up at flow-acceptance.ts drawing-and-shape-preview should use a known authored drawing and an asynchronously settled, bounded visual or paint oracle that distinguishes its ink from the empty background on the actual receipt-pinned candidate. Account for antialiasing and preserve the existing page/request error watchers; do not replace the real candidate with a stand-in. The mixed 3D draw callback proves issued geometry drawing, not GPU pixels. No runner edit, browser or build was performed in this review.

## Authored drawing and remaining candidate observations

The acceptance fixture selects draw.shape.ellipse as its drawing output node. The Draw extension declares defaults cx=0, cy=0, rx=10, and ry=5; its neutral operator fixture expects an ellipse with bounds [-10,-5,20,10]. These are drawing-space values, not verified canvas pixels. The projection depends on the settled camera and viewport, while theme and painter styling determine color. The infinite grid also renders in an otherwise empty canvas, so visible or nonuniform pixels alone do not prove ellipse output.

Before strengthening the runner, observe a genuine candidate after drawing evaluation and painting settle: (1) the exact canvas and its CSS/device-pixel dimensions, (2) the settled camera transform and resulting ellipse screen bounds, (3) the actual ellipse stroke/fill and theme colors, and (4) a matched pre-insertion or otherwise controlled baseline with the same viewport, camera, grid and theme. Compare candidate screenshots without obtaining or changing the canvas rendering context, and verify that the expected ellipse region differs from that baseline. Confirm the comparison across both acceptance languages and supported viewport/device scales. Until those observations establish a reliable comparison, the existing visibility assertion remains unchanged.

Sources: 🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json, ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs, and ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🧫️fixtures/🔣️.json. No candidate browser run was performed for this observation.
