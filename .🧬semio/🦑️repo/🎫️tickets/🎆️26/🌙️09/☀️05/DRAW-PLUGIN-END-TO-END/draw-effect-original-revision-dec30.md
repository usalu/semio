# Effect cache and asynchronously loaded image originals

The session schedules a repaint after a document original decodes, but the filtered scope cache previously saw the same source records and the same stamp: the stamp counted only working-preview images. Thus a cached effect could continue displaying its earlier image after a sharper original became available. Replacing one preview with another while preserving the number of decoded previews had the same stamp weakness.

The session now advances its paint revision on decoded preview and original insertion and removal, and includes that revision in its effect stamp. Stable frames retain the same revision. This conservatively invalidates all effect scopes on image custody changes; it does not change loading, cancellation, or authoring.

A mounted `JsonLayersCanvasSession` regression with controlled original decoding first failed with identical `0:0:` stamps before and after original arrival (run `20261230T054307457Z-8039-0hmlu3`). After the change, the focused suite passed 5/5 (run `20261230T054353469Z-69503-xydbap`); its neutral JSON cases also check unchanged frames, eviction, and reloading. The test observes the actual session's compositor inputs while mocking the compositor and image port; existing effect cache source uses the stamp as part of its key. It is not a browser pixel or release validation.

Command: `repo tools exec --light vitest -- run --maxWorkers 1 --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-original-cap-vitest-dec29.mjs --configLoader native`.
