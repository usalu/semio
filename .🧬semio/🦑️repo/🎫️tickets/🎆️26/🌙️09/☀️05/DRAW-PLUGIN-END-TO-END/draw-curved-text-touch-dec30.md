# Draw curved text touch selection

Draw’s text-on-path editor publishes curved line stops. The canvas overlay disables pointer events on its textarea for that layout and draws an SVG hit surface, but the hit surface previously listened only to mouse events. Mounted touch and pen pointer drags reproduced an unchanged selection.

The curved hit surface now handles touch and pen pointer down, move, up and cancellation, captures the active pointer, suppresses the compatibility mouse press and clears drag ownership when the edit changes. Mouse behavior remains on its existing path.

Validation: the full mounted text-overlay suite passed 12/12. The neutral drag fixture checks selection offsets against the existing curved-line fixture and an independent d3 nearest-stop oracle; tests also cover competing pointers and cancellation. This is mounted pointer-event evidence, not a live mobile browser or device test.
