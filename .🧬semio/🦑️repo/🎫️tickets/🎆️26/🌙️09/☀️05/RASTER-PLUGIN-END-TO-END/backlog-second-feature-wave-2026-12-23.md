# Second feature wave (2026-12-23)

Source: `raster-feature-audit-2026-12-23.md` and the reviews in the `notes-*-phase3-*` files. The audit was made by reading only; confirm each gap before working on it.

## How to work during a build round
Write in new files and new crates that nothing mounts or registers yet. Collect the edits to existing files (mounts, registry rows, labels, manifests) in your notes and apply them when raster-build opens an edit phase. Compile fixes for the current round and the gaps from your own review come first.

## When this wave is mounted
Only after raster-build reports a green base: the raster workspace compiles, its tests pass and the playground has run paint, undo, save and reopen. Until then an edit phase contains compile fixes, test fixes and the small gaps of the first wave (notices, transform and crop controls, text wrapping), nothing else.
Then the wave is mounted one session at a time, in the order colour, geometry, content, with one build round each.

## Required
| Feature | Owner |
| --- | --- |
| Apply, Cancel and flip controls for free transform and crop in the wgpu host; Tab and Escape there; vertical skew, pivot, keep proportions; undo restores the moved selection | geometry |
| Move tool picks the layer under the pointer (can be switched off) | geometry |
| Zoom tool: click, alt-click, drag a rectangle | geometry |
| Stroke the selection and the shape outline with the current colour | geometry |
| Notices in the wgpu host: locked layer, missing clone source, retouch on a mask; wrong or missing notices from the audit | colour |
| Curves editor: drag points on the curve, in both hosts, beside the numeric fields | colour |
| Lock transparent pixels of a layer | colour |
| Pen pressure for size and opacity, can be switched off | colour |
| Brush presets: choose, save, delete | colour |
| Magic eraser | colour |
| Layer thumbnails in the layer list | content |
| History panel, using the framework's panel | content |
| Drop an image file onto the canvas as a new layer | content |
| Merge or flatten any selected set of layers | content |
| Select the opaque pixels of a layer | content |
| Export with scale | content |
| Import: convert an embedded colour profile to sRGB; reduce 16 bits per channel to 8 correctly | content |
| Layer styles: drop shadow and outline, not destructive | content |

## Afterwards, only when everything above is verified in the browser
Pen and path tool, symmetry, pattern fill, content-aware fill, rotated canvas view, quick mask, polygon lasso by keyboard, SVG export from the editor, PSD import, editing with more than 8 bits, conflict display for several users, focus model and screen reader check in both hosts.

## Required for release, coordinated separately
Tiled storage (`plan-tiled-switch-2026-12-23.md`): all images in a document together are limited to about 2.3 megapixels today.
