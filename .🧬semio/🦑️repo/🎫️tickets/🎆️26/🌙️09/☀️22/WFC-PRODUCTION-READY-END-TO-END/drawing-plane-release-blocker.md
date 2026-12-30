# World drawing-plane release blocker

The Flow preview publishes text-only Canvas2D scene layers with an origin, two world axes and an interaction target. The missing React host component now paints those layers with the existing Canvas2D painter onto an affine world-space texture, reports world bounds for framing, routes selection, and retires its texture and geometry. The missing shared bounds-union helper was restored as a pure extraction of the host behavior.

Focused `repo tools exec --light bun -- test` checks pass for the language-neutral bounds fixture (three cases) and multiline text paint, transformed world basis and geometry bounds (eight assertions). The renderer module imports under Bun. Browser visual output, pointer selection, font loading, and native/WGPU parity have not been verified. Flow work remains in progress in the shared worktree.
