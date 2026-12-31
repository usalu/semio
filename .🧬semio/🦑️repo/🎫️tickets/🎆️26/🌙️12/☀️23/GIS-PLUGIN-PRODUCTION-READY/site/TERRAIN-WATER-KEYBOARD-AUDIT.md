# Terrain water keyboard audit

Read-only source inspection of the observed n4 water-level arrow-key issue. No browser, test, or product modification was performed.

`WorldTerrainLayer/🌊️water/🪧️control/🟦️.tsx` uses native range and number inputs with controlled values and `onChange`; it defines no keyboard handler. The range uses `step=any`, rounds changes to one decimal place and has grid-derived minimum/maximum. The number input uses step 0.1 and passes finite `valueAsNumber` unchanged. The range may legitimately stay at its maximum or round a sufficiently small native increment back to the same tenth; neither observation explains the number input without further evidence.

`⌨️editor-input/🟦️.ts:21-24` treats both inputs as editable; `🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts:64-73` says focused editable controls own keyboard events. `🌐️World3dHost/🟦️.tsx:510-519` captures arrow-key nudges only if the event target is the viewport itself or contains a canvas; a direct input does neither. Its camera handler requires the viewport itself as target. Terrain global key listeners inspected in `WorldTerrainLayer/🟦️.tsx:250-275` act only on Escape. These inspected paths do not establish an arrow-key cancellation; other handlers or a remount remain possible.

Capture the active element and its type, value/min/max/step, a capture and bubble record of `keydown` with `defaultPrevented`, and `input`/`change` events plus values before and after each arrow. Compare range and number at an interior value; observe whether the input element remains the same node. This distinguishes a boundary or rounding effect, prevented browser default, missing native input event, and controlled-value rollback.
