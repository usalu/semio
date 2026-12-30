# Pending import cancellation

A displayed pending import could remove its thumbnail while leaving the exact transfer running if its captured owner had become stale. The mounted check was red in `20261228T182305839Z-81367-xs2wbe`.

The live cancellation callback still requires that its exact slot exists and is displayed in the relevant document. It now removes the slot and calls the captured transfer's cancellation. That callback aborts its own controller, and its own owner check governs whether it may show a cancellation notice. Another slot or document cannot be cancelled by this callback. The frozen store's older document representation also now refuses callbacks for removed slots, preventing duplicate aborts.

The neutral fixture records current, captured stale-owner and already removed slots, including repeated calls. SQLite independently agreed with all three rows (`20261228T182433763Z-84650-gpj5th`). The live suite passed 27 cases including the mounted button and a stale button from a hidden document (`20261228T182525966Z-86246-fc3s8i`). The frozen suite passed 25 (`20261228T182533486Z-86472-md48s0`). No packed Pages release was created.
