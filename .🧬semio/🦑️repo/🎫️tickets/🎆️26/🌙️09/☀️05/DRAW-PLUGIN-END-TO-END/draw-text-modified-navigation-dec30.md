# Text caret after modified native navigation

The overlay preserves a horizontal goal across consecutive up/down moves. Modified navigation returns to the browser for native behavior, but previously left that goal intact; the next unmodified vertical arrow jumped back to the old column. The mounted red cases for Control+Right, Meta+Home and Alt+Left all reproduced the stale goal in run 20261230T040457931Z-19306-3cy2v7.

Modified navigation keys now clear the goal without preventing their default action; non-navigation modified keys are unchanged. The neutral fixture is checked by Ajv, and D3 independently selects the expected target stop. The full mounted overlay suite passed 22/22 in run 20261230T040518748Z-30728-vhyjnd. JSDOM does not implement native key movement, so the test verifies the modified event is not prevented and explicitly sets the resulting caret before exercising the next vertical move. No browser or platform keyboard was run.
