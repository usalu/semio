# WGPU Raster editing and desktop evidence

The parent observed desktop WGPU at http://127.0.0.1:6160/?plugin=raster: the colored emblem appeared in Composite and Navigator, with no console error. Changing Example from Demo to Emblem Study changed both scene documents to emblem-study and displayed the Emblem pixel layer in the Artifact panel. This confirms rendering and example switching; editing, undo, redo, and export remain unverified. Fresh component generation: afdf553345bfc768f11610bb. Build and custody details are in wgpu-browser-2026-12-04.md.

## Candidate live editing steps

These steps are inferred from source and require actual WGPU interaction.

1. In Composite, open the bottom-left Utilities chip (hammer icon), folded by default. Select Brush in the Paint group (paintBrush). Eraser and Bucket are also declared. Choose the visible Emblem pixel layer in the Artifact panel if it is not already active.
2. Left-drag a short stroke inside the image in Composite. The WGPU pointer implementation forwards non-selection gestures to RasterHost and publishes paintStroke with the layer and pixel coordinates; Navigator does not accept painting. Verify visible changed pixels and an updated scene or image identity.
3. Open the top-left Actions chip (play icon) to reveal the command tree. Categories default open. A command ending in an ellipsis opens a staged form; supply required values and press Execute. Undo and redo bindings are mod+z and mod+shift+z. Compare pixels before the stroke, after undo, and after redo.
4. Exercise export via Actions and compare exported pixels if the download path is available. The separate React workflow includes PNG and archive round trips; those results do not establish WGPU behavior.

The WGPU surface is a canvas, so React DOM selectors and its Painting toolbar are not reliable WGPU controls. window.semioWgpuIntrospection.dumpChrome() reports hit rectangles and action journal entries to locate chips and confirm dispatch; a hit or dispatch alone is not proof of changed pixels. No WGPU editing interaction has been observed in this subagent.

## Source evidence

- Shell WGPU staging windows chrome-paint-and-navbar/🦀️.rs: pane anchors, labels, and icons.
- Shell WGPU staging window-actions window-actions-and-commands/🦀️.rs: action categories, staged commands, Execute.
- Raster editor app-assembly/🦀️.rs: Composite utility definitions and undo/redo bindings.
- EngineCanvas WGPU paint2d/🦀️.rs: brush pointer and action routing.
