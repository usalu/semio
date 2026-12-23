# Brief: paint stream

You own the `paint` stream of the lowpoly editor. Read `T/plan-2026-12-23.md` first (ownership, decisions, rules), then `T/audit-paint-uv-2026-12-23.md` and `T/audit-performance-2026-12-23.md` items 1, 2 and 4, then `lowpoly-texture-contract.md`, `flood-kernel.md` and `fill-runtime-plan.md` in T. T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END`.

Deliver, in this order, each as a batch that compiles:
1. Layers: new layers are transparent; blend modes really change the composite (normal, multiply, screen, overlay, add, darken, lighten), by one compositor used for the 3D view, the UV view and exports; panel with add, delete, duplicate, rename, reorder by drag, merge down, visibility, opacity slider, blend mode, clear, and thumbnails. Add the missing reorder and duplicate mutations with inverses.
2. Brush: falloff reaches zero at the rim, stroke opacity as one stroke (no build-up within it), source-over colour mixing, spacing, square pixel brush, size, hardness and opacity by slider and shortcut, brush outline under the pointer in 3D and UV, straight line with Shift, seam-safe painting across UV islands with margin bleed.
3. Colour: picker, palette with saved and recent colours, eyedropper, swap of two colours.
4. Fill: whole object, face, UV island, connected colour with tolerance; the bounded cursor of the pixels module, no run limit that refuses a valid fill, progress and cancel.
5. Texture size selectable (16 to 256 for pixel art, larger if the store's publication bound can be met by paging; establish that from source), with resampling; import and export of the texture as PNG.
6. UV window: the painted texture is always visible (remove the 26 KiB and 555 segment cuts by a proper resource path), checker, zoom and pan, select vertex, edge, face, island, move, rotate, scale, mirror islands, pack with rotation and margin, even texel density, seam marking in both views, projections (planar, box, camera), stretch display.
7. Unwrap in work steps with progress and cancel, and an explicit message instead of silent failure.
8. Painting works by dragging in the UV view and in the 3D view, live, with one undo step per stroke.

`lowpoly-core` owns session and the texture cache: take its cache interface, send it the exact lines you need there.

Done when: every point is implemented with tests, pixel results are compared with an independent oracle (for example Pillow or NumPy for blend modes and falloff), the crates compile, and `T/paint-2026-12-23.md` lists each feature with its verified state and what is open.

## Context and hard rules

The user wants the lowpoly artifact editor production-ready: feature complete, interactive, rich previews, very fast, robust. The coordinator runs six parallel streams (boot, core, modeling, viewport, paint, io) in one shared live checkout. Work autonomously, never wait for user input, never idle. Use your own subagents (Sonnet medium for implementation, Haiku medium for read-only exploration), only for clearly separate pieces, at most two at once, because the Mac has only 16 GB.

Hard rules: obey `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that modifies anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no legacy or compatibility layers, tests first with language-neutral fixtures and an independent oracle, texts in English and German. Do not open or close tickets; notes go into T, generated output into `T/🗑️generated`. Compile only through `T/lowpoly-native.sh <name> artifact check --tests -p <crate>` started in the Terminal panel; it queues, so write code while you wait. If a run ends with exit 143, repeat it with `GRANT_MB=1280`. Never stop processes or delete caches of other sessions or tickets. Keep nothing important in /private/tmp. Requests to another stream go into `T/requests/<stream>.md` (append: date, your stream, file, exact lines, why); read your own `T/requests/<your stream>.md` before each batch and answer there. Report verified facts separately from inference.
