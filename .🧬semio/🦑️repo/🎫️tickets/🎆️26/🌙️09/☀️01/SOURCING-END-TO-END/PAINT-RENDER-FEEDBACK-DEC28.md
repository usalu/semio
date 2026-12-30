# Paint render feedback recovery

The shared Paint2d host imported a render-feedback module that had not arrived in the live workspace. The failing Vitest import and production source-link scan reproduced the break. The dedicated feedback owner now renders localized progress, cancellation, tool switching and render faults in one keyboard-accessible surface lane. Existing held-input guards recognize the control marker, so cancellation is reachable during a tool transition and never becomes a scene gesture.

The neutral English and German fixture runs through three mounted jsdom cases. It verifies the native progress element, exactly one cancellation callback, retained button focus, gesture isolation, attachment and render errors, and explicit handling when there is no configured language. The live browser source linker now resolves all 2,455 modules.

The browser-link scan that starts from the frozen variant still resolves some package exports through the live workspace. Its result checks that mixed launch path, not a byte-for-byte browser release. The native cut itself predates the new live Paint2d owner and retains the prior inline feedback that requires no new import.

The full held-input Paint2d suite passed all 104 mounted cases. The mixed frozen-variant launch scan passed all 2,465 modules after restoring the live owner.
