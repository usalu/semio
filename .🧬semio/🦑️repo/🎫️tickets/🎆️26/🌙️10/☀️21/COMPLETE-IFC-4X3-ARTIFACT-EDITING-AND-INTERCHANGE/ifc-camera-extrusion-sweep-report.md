# Camera and extrusion browser sweep audit

R174 sweep 20261229T124204544Z-60424-jlfnlt compared Fit View with the initial load frame. Fit View now calculates bounds while retaining orientation, so the load frame is not its baseline. The ticket-only camera test now establishes a fitted baseline, checks pan, keyboard Home and zoom, and checks that orbit followed by Fit View and Home produces a repeatable frame distinct from the original fitted orientation. The mobile test establishes its fitted baseline before the existing touch pan and pinch checks.

The extrusion test had attempted to use the old model while the replacement confirmation was open after a redone accepted edit. It now confirms replacement explicitly and waits for the newly added IFC entity before inspecting the reloaded document. This tests that the new model actually arrived rather than relying on a synchronous file-input event.

The focused Chromium run against the R175 ordinary package passes both camera tests and the extrusion test (20261229T124713863Z-96454-r72ci5).

The large-preview test likewise no longer treats hidden progress as proof of publication: after Stop it records an independently settled left-camera frame, interrupts a right-camera job with a return to left, waits for a new canvas publication, and compares the resulting full-face frame with the settled reference. Its opaque-pixel and picking checks remain. This revision has not yet been browser-tested.
