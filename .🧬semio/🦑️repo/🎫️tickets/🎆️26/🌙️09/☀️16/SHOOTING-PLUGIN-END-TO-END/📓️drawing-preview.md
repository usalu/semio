# 🔍️ Drawing preview (2026-12-28)

Sheet preview in `IconRenderHost` (`🔍️sheet-view`): white paper (or checkerboard) under transparent exports, shot colour when opaque, wheel/pinch zoom, drag pan, fit and 100 %, keyboard, English and German. Exports unchanged.

Why the preview passes `rasterPreview`: a PNG shot is composed at no more than 2048 px on its long edge for speed. The full size is composed only once the screen shows more pixels than that, with progress and cancel. SVG shots stay vector.

Passed on this Mac: `sheet-view` 3/3, `status` 7/7, `frame-presentation` 3/3. All three ran on the final source. No typecheck (the coordinator runs a combined one). The WGPU white paper is not compiled or tested.

Open: dark window screenshot and checkerboard screenshot (the harness set `.dark` below the root and jsdom dropped the gradient); no live browser gesture check.
