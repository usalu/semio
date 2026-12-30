# Keyboard selection case preflight

Source-only review; no browser or build was run. The two cases use fresh locale-specific contexts and `surface.press` focuses the surface. The fixture's selected/empty Properties strings exactly match the English/German panel owner. The line endpoints at 35% and 65% of surface width lie on its vertical midpoint; `canvasKeyboardCursorStepV1` initializes the first arrow at camera center without moving a step, so the first Enter is intended to hit that line. This assumes the rendered drawing camera and DOM surface box share the expected mapping; actual runtime hit remains unverified.

No definite failure was established. Docked Properties visibility, actual locale resolution and focus behavior still require the real packed Chromium run. No source was changed.
