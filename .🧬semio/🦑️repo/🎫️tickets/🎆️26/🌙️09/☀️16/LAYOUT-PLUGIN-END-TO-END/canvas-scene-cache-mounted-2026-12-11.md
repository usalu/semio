# Canvas Scene Cache Attached Session

The actual `JsonLayersCanvasSession` was attached to a controlled canvas context and rendered a neutral fixture. The test checks a first scene and an unchanged repaint parse once, a changed scene parses once and paints its new geometry, a repeated valid non-array value is safely treated as empty, and returning to the first scene parses and paints it again. The test observes the actual `JSON.parse` calls and canvas `moveTo` calls.

Focused Vitest passed 1/1 (`20261210T235526147Z-61282-phtmq6`). This does not claim a browser or WGPU run.
