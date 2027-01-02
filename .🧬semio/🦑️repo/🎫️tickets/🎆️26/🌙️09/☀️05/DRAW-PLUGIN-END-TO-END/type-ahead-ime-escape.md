# Draw type-ahead IME Escape

Draw text placement arms the browser `Canvas2dHost/🔤️type-ahead/🟦️.tsx` field while its native text editor arrives. The shared canvas host also installs a window-capture Escape handler. During an active composition, some key events omit `isComposing`; the old capture handler then prevented Escape, moved focus to the surface and kept the provisional text instead of leaving Escape to the input method. The textarea local Escape handler had the same missing-state assumption.

The field now records composition start/end, and both capture and local Escape handlers consult that state as well as the native event flag. Closing the buffer resets the state. Other keys and post-composition Escape retain their existing handling.

`type-ahead-ime-check.mjs` extracts the real TypeScript capture handler and JSX textarea composition/key handlers and drives them using independent jsdom DOM events. Before the fix its capture check failed because IME Escape was prevented; after the fix composition start, unflagged Escape, composition end and ordinary Escape passed. Run `repo tools exec --light node -- <ticket>/type-ahead-ime-check.mjs`. The existing mounted React suite `📐️Canvas2dHost/🧪️tests/🔤️type-ahead/🟦️.tsx` now has an IME regression using the shared language-neutral `ime-keys.json` and SQLite as an independent value oracle. That mounted suite was not run; prior managed component admission remained memory-blocked, and no new heavy run was started.

A separate lifecycle concern remains: if the final editor arrives during composition, the existing handoff can focus the final editor and transfer the provisional field before composition ends. This change only fixes the confirmed Escape interruption and does not claim that cross-editor IME handoff is solved.
