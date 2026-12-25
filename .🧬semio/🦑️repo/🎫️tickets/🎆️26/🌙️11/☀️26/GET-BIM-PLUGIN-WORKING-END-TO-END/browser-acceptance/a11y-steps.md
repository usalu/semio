
## Shell matters A1 to A7 (2026-12-23), each in English and German
1. Tab through the BIM editor: each of plan, section, sheet and model view is one stop with a visible focus line (also in forced colours and both appearances); arrows and Enter work on that stop at once.
2. Screen reader (VoiceOver and NVDA): focusing plan, section, sheet says its window name; the model view says it at least as the surrounding group. Arrows reach the canvas, not browse mode.
3. Schedule and family tables: table navigation (row/column keys) works, no application mode, no dead stop before the table.
4. A surface still loading keeps one stop; when its canvas appears focus moves onto it.
5. Light appearance: tree rows, table headers, menu items, inputs, tabs read at 4.5:1 (DevTools contrast) on window, panel, dialog, menu; dark unchanged in look; a custom theme's element colour still shows.
6. An info notice stays while hovered or focused, then closes; closing it from the keyboard returns focus. Clicks beside the notice still reach the canvas. A screen reader reads a repeated refusal again.
7. With reduced motion on: task manager, table loading rows, diagram loading do not pulse.
8. Context menu: Tab closes it and focus returns to the opener. Window tab close and focus buttons are read with the window title; tooltips show the same.

## Keyboard cursor on plan, section, sheet (host side; needs the BIM `keyboardCursor` record), English and German
1. Focus the plan (Tab). First arrow: crosshair at the view centre, nothing moves. Further arrows walk a 1-2-5 lattice; Shift ten steps, Alt a tenth (never below 1 mm on the plan, 0.1 mm on the sheet).
2. Hold ArrowRight past the edge: the view pans, the crosshair stays visible at the edge and on the same world point; wheel zoom and drag pan move the crosshair with the drawing.
3. Wall tool: Enter, Shift+ArrowRight, Enter, Enter draws one wall and ends the gesture; a door tool switch keeps the crosshair.
4. Select tool: Tab visits the elements under the crosshair and wraps; an arrow starts over; Shift+Tab leaves the canvas; while a gesture offers options, Tab cycles them instead.
5. Screen reader (VoiceOver, NVDA): holding an arrow reads one text per 700 ms, the last one; after Enter or Tab the new text comes at once.
6. Alt+ArrowUp/Down: fine step with the crosshair shown, storey up/down with it hidden. Alt+ArrowLeft/Right with the crosshair shown does not navigate the browser (also Windows and Linux).
7. Escape during a gesture ends the gesture; otherwise first hides the crosshair, second disarms the tool. Space in BIM mirrors, it does not press.
8. An app without `step` (drawing app): arrows 8 and 40 px; hold Space, press arrows: the button is held, the view does not pan.
