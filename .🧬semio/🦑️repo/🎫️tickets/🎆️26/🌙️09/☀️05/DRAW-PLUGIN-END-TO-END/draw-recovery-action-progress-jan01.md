# Draw recovery action progress

The displaced editor offered both recovery controls while the native file chooser was already pending. Repeated clicks opened a second chooser, and opening a copy could compete with a save. The save-state strip now admits one action at a time, disables conflicting controls and announces the active step in English or German. Returning from the chooser, completing the action or declining it restores the controls. The storage and before-unload status still reports the underlying document state throughout.

- The real mounted shell reproduced two picker calls and enabled controls during the first picker in `20270101T045306355Z-28750-0oxbws`. After the fix the twin-document suite passed 26 tests in `20270101T045348119Z-44733-xlffja`.
- The adjacent save-state suite passed 19 tests in `20270101T045430777Z-59965-1d6qia`. The neutral English and German fixture is checked through i18next. It covers double activation, conflicting controls, busy status, and a subsequent action.
- The release source gate passed three tests in `20270101T045348107Z-44732-9kah4h`, including absent and stale save-state source. A bounded Vite compilation recorded the exact modified module and translations in `20270101T045400043Z-48362-4pcv0y`, with unrelated imports stubbed.

The canonical native and frontend builders were both confirmed live in admission at `20270101T045439513Z-64058-usfqcp`. Production browser acceptance and the Pages handoff remain outstanding.
