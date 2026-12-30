# Keyboard stroke before a deferred-touch pinch

When the first touch was still deferred for pinch recognition, a second touch previously called session pointerCancel while a keyboard-started pencil stroke owned the session. That cancelled the keyboard stroke and left the keyboard cursor down. The real-session mounted regression reproduced the missing interruption (red run 20261230T025524848Z-78283-hyva4f).

Pinch initiation now invokes the existing canvas-owner handoff while the first touch is still deferred, settling the keyboard stroke before the touch path is cancelled. If the first touch was already delivered, its normal physical cancellation remains in charge. The neutral fixture is schema validated and SQLite checks the expected release count. The complete renderer pointer suites passed 20 tests (20261230T025613680Z-13124-alc3h4), including the exact keyboard endpoint, one interruption, a pinch move, and both deferred and already-delivered first-touch cases.

The test uses mounted synthetic pointer events over a real session. Real browser and touch-device behavior, durable publication and owner replacement remain unverified. No browser, heavyweight build, store or distribution code was touched.
