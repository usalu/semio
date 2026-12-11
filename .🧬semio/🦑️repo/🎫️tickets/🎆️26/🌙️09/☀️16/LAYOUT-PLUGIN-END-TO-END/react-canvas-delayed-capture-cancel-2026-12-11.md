# React Canvas Delayed Capture Cancellation

A delayed `lostpointercapture` for a completed pointer could cancel a subsequent Page Drawing gesture: the recognizer classified an unknown pointer release as a single gesture. The React canvas now ignores up and cancellation events for pointers it does not track, and removes tracked pointers on leave. This also prevents a later event from the departed pointer affecting a fresh gesture.

The mounted ReactDOM test uses the real canvas session and a language-neutral event fixture. It was red before the fix (run `20261210T232820244Z-2481-b7oe5z`) and green after it (`20261210T232931418Z-3963-oh40gl`). It exercises stale capture loss and stale up, live capture loss, leave, pinch cancellation, and a fresh subsequent gesture. The session suite passed 14 tests (`20261210T232952899Z-4466-iqz7qn`).

Source audit: Page Drawing maps a cancelled pointer release to a child shape release with no world point. The Drawing child owner cancels its session for that release, clears the child binding, and retires the active shape; errors also cancel. This actor path was inspected, not executed by the React test. A complete live browser and Hub journey was not run.
