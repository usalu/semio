# Role control keyboard audit

The React role switcher uses keyed `ButtonGroupItem` controls, which render native buttons and invoke the same `onClick` handler for pointer and keyboard activation. The switcher is conditionally absent if its focused session or role pair is unavailable, or if a spawned session lacks its document. Inactive buttons are disabled while a switch is busy or access is refused; active buttons remain enabled. The registered role shortcuts use modified chords, not bare Enter. The introduction can register bare Enter while active but does not request default prevention.

Baseline Playwright reported intermittent Enter failures in English and German while mouse activation passed. The source inspection alone does not establish a cause; focus, disconnection, default prevention, click delivery, and busy-state transitions need tracing during a failing run. No source change was made on this evidence.

A German trace captured an unprevented focus, keydown, click, and keyup for the first switch. On the attempted return the Editor button did not receive focus and key events targeted `BODY`. The inactive role is disabled while switching; unlike a click, Playwright's `locator.press` does not wait for enabled state. The trace is consistent with that race, but the disabled state and keyboard navigation after it clears still require verification.

The coordinator reran the keyboard test with an enabled selector, and both English and German passed. The reported failure was a test timing issue; no role-control source change was needed.
