# 📋️ Draw feature matrix, state before the work of 2026-12-22

Read-only code survey, nothing was run. "Package" names who closes the gap. Update a row only with evidence.

## Present
Resize handles with shift/alt, rotate with 15° steps, add/delete/convert node, smooth/corner/symmetric, join/split/reverse/simplify in one path, boolean operations, align/distribute, stacking order, nested groups, rename, lock/hide per layer, nudge, undo/redo, SVG/PNG/PDF/DXF/DWG/TXT/JSON export.

## Gaps
| Feature | Before | Package |
|---|---|---|
| Select all, deselect, invert, flip, rotate 90°, tool letters, group/duplicate/stack shortcuts, lock/hide selection | absent or unbound | selection |
| Zoom fit/selection/100 %, grid, rulers, artboard resize UI | absent (`SetArtboard` exists without UI) | view |
| Snapping, smart guides | absent | snapping |
| Pencil, rounded rectangle, star, regular polygon, arc, spiral | absent | tools |
| Outline stroke, offset, flatten boolean, cross-layer join, compound paths, scissors | absent | paths |
| Miter limit, dash offset, stroke align, arrowheads, eyedropper, copy/paste style | absent | stroke (schema 1) |
| Pen curves by dragging, close and continue with the pen, space and middle-button pan | pen draws lines only | pen |
| SVG import of use, symbol, image, tspan, styles; paste SVG; PNG scale; selection export | unknown elements fail the import | exchange |
| Gradient handles on canvas, swatches, context menu, paste in place | absent or partial | paint |
| Multi-line text, alignment, weight, italic, spacing, line height, on-canvas editing, text to outlines, text on path | absent or partial | text (schema 2) |
| Clipping and masks, shadow and blur, conic and pattern fills, stroke gradients | absent | effects (schema 3) |
| Multiple artboards, background, symbols, image crop and replace | absent | document (schema 4) |
| Skew handle | absent | pen |
| Manual guides | absent | document (schema 4) |
| Variable-width brush with pen pressure, eraser, simplify command with preview | absent | brush |
| Transform panel (numeric size, reference point, units), align to artboard or key object, layer search and drag reorder, Alt-drag duplicate, duplicate again | unknown, being checked | panels |
| Speed at 1,000 to 50,000 layers | not measured | performance |

## Not in the program (checked against the sources, 24 December)
- **Gradients are fills only**: no gradient on strokes; a pattern fill cannot be chosen.
- **No guides** (rulers are there).
- **No shared editing on the static page**: it has no hub.

Text to outlines **is** there: "Create Outlines / In Pfade umwandeln" (Cmd/Ctrl+Shift+O, command `outlineStroke`); "Convert to path" (`toPath`) is for shapes only. Read in the sources, not used.

## Unknown
Numeric width/height editing, flip through negative scale, background colour.

## Open gaps found while working
- Bold and italic text: not offered. The three text families of Draw (Anta, Kelly Slab, Share Tech Mono) ship one regular face each; checked in the font assets on 2026-12-22.
  - Italic is possible without new files: `LibertinusSerif-Regular` and `LibertinusSerif-Italic` ship with the document compiler (`📚️compiler/🌍️world/🔤️fonts`) and could become a fifth family.
  - Bold needs a font file that is not in the repo for any text family.
  - Libertinus Serif was not added at first: both files are CFF (`OTTO`) and the framework outline reader accepts only TrueType `glyf`/`loca`, in Rust and TypeScript. The OFL licence file is present. A CFF reader is in progress as its own package; family and italic field follow it.

## State on 2026-12-22, 17:36
Every package above except on-canvas text editing, effects, document, brush, panels and performance has a first version in source. **Nothing of it has been compiled or run**: the `repo` install is broken on this machine and the fleet refuses with `no-cut`. No gap counts as closed before a compile and a passing test.
