# Viewer Stall Pagehide Probe

The e389 renderer and verified 45ee guest failed the normal Viewer baseline: both Viewer document witnesses remained absent. The chrome census at opportunity 64 showed the prior raster-composite surface in Document close, with the single scene retirement slot occupied. Its raster checkout was clear and an external component close token existed but was not terminal.

The isolated test run `20261211T041047453Z-59351-x9g3qf` switched Editor to Viewer, waited for that exact nonterminal-token witness, then dispatched pagehide. Native frame close advanced through phases 1–7, context close completed, and the frame worker emitted `closed`; the probe exited zero. This demonstrates that shutdown can retire the pending ownership, while the normal Viewer publication remained blocked. The phase-5 stall diagnostic did not fire during the successful shutdown, so this run does not identify which component-close substep ran or why the ordinary path failed to publish its terminal.

The ticket-only `RASTER_WGPU_CLOSE_AFTER_VIEWER_STALL=1` option in `wgpu-close-transport-probe-2026-12-10.ts` selects this sequence and retains the existing shutdown transport instrumentation. It does not change product code.
