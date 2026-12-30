# Presented surface start watch

The shell explicitly does not judge openings with no camera. The existing test required a bound, presented camera-free surface to settle immediately, but the watchdog waited for the unrelated delivery deadline before checking the camera. It now observes presentation concurrently and resolves a camera-free presentation immediately; a camera-bearing presentation continues through the delivery, answer and confirmation checks. A superseded opening returns superseded before either camera-free settlement.

The prior full DocumentLibrary run had 1 failure in this case. The focused start-watch suite now passes 14 tests, including a neutral fixture for camera present, absent and superseded outcomes. Standalone strict TypeScript for the session module passed with no diagnostics. No browser launched.
