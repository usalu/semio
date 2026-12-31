# Responsive workbench release smoke

The packed browser journey now reuses the already rendered material-and-light document in a touch-enabled Chromium context. At 390 × 760 it opens and closes the accessible Panel with touch, opens it with Space, checks Escape and focus restoration, and checks that the modal canvas becomes inert only while the sheet is open. It samples the rendered unlit fixture and checks viewport fit without horizontal document scrolling.

At 900 × 1000 the sheet is replaced by the tablet layout. The same document remains rendered. The scenario taps its Lit node, changes Position X, waits for the rendered instance transform, reverses the edit with Undo, restores the desktop viewport and compares the exported GLB bytes to the original. The empty initial editor and desktop baseline still use the existing packed smoke.

The language-neutral fixture records both viewports and the edit. The adjacent layout/focus and device breakpoint suites passed 17 selected tests in `20261230T192629983Z-82788-gws1kk`. glTF Transform round-tripped the neutral fixture edit and Khronos Validator accepted its GLB in `20261230T192744013Z-63812-s3wh92`. Strict TypeScript passed in `20261230T192744016Z-63814-2r2kqr`. Packed browser and real mobile-device evidence are pending.
