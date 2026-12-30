# Document switch cancellation feedback

The authored document-switch cover stayed at “Opening…” after cancellation while its asynchronous owner was still retiring. The switch cancellation aborts its signal without immediately replacing the externally observed switch object, so the cover previously continued to offer Cancel and could later offer recovery for a cancelled load.

The cover now observes that exact abort signal, announces cancellation in English or German, disables repeated cancellation and suppresses the delayed recovery action until the owner ends the cover. It still waits for the real owner to retire and restores focus through the existing cover lifecycle. A later switch gets its own signal and enabled action.

The neutral fixture `🧫️switch-cancel-feedback.json` and focused real-component browser runner `📜️switch-cancel-feedback-run.mjs` use the authored stylesheet and controlled pending backend. Before the fix Chromium observed “Opening…” where cancellation was expected. After the fix Chromium and WebKit passed both locales at 320 px: Escape or touch aborted the actual signal; the status changed, the action was disabled, 21 seconds of virtual time did not expose recovery, owner retirement restored editor focus, and a new switch remained actionable. The delayed timer is virtual; this is a component test, not a native Remodel reopen or a full reconstruction.

The existing document-switch Bun suite passed 30 tests across four files. No native build or full application browser session was run.
