# 320px toolbar audit

On the prototype at 6082, a 320 × 700 CSS-pixel viewport had no horizontal page overflow. The canvas measured 320 × 568 pixels; the palette measured 304 × 50 pixels and remained within the viewport. The visible controls inspected had accessible names. F10 entered the palette, arrows moved focus, and Escape returned focus to the canvas.

Before the fix, traversing the palette with arrows left the Eraser and Connector partly outside their scroll container at the next paint, and a horizontal touch swipe did not move the strip (`scrollLeft` 0 → 0). The canvas's descendant `touch-action: none` applied to the scroll strip and its controls.

The palette now permits horizontal touch gestures within its scroll strip and explicitly scrolls a keyboard-focused control into view. A further check exposed that the permanent right-edge gradient still faded a focused tool after scrolling, so the mask was removed. On the final rebuilt prototype, the browser probe passed 11/11 with no faults: all traversed focus targets fit within the strip, no mask faded them, and a touch swipe moved `scrollLeft` from 0 to 259 without selecting a tool. The probe is `🐍️narrow-toolbar-audit.mjs`; it uses Playwright and Chromium's touch dispatch. This covers the 320px toolbar and basic touch scrolling, not the full mobile gesture or screen-reader journeys.
