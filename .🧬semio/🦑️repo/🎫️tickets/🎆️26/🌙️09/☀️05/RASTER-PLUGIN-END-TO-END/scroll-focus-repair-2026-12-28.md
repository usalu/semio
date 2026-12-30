# Shared scroll focus repair

`📜️Scrollable/focus.ts` again exports the overflow tab-stop hook used by Scrollable and SharedBorderRow, and defaults focus reveal to enabled when the caller omits its flag. The hook adds a tab stop only for actual overflow in the configured axis, respects supplied tab indices, responds to content and element-size changes, and removes its own tab stop when no longer needed.

The mounted jsdom suite exercises both actual shared components, axis cases from the language-neutral fixture, resize/content changes, an explicit negative and zero tab index, dynamic element replacement, and keyboard Tab using Testing Library user-event. Its initial run failed on the missing export and omitted focus flag (`20261228T170724656Z-56512-b7zfuj`); the final 13 cases pass (`20261228T170839454Z-58392-fnao79`). This is not a full app/browser or archive reopen test. No package or release snapshot was built.

## Concurrent duplicate reconciliation

The combined live file had two exported `useOverflowTabStop` definitions; the later duplicate also referenced an undefined `reactHostPort`. Removed the duplicate and kept the existing mounted React hook, its four-argument signature, attribute ownership and cleanup. The focused mounted suite reproduced the transform failure (`20261228T181934065Z-75014-0hmw56`). The concurrent Bun test's fake hook dispatch could not call a real React hook, so its independent SQLite oracle now verifies the same neutral cases consumed by the mounted React suite. Both pass: 19 mounted cases (`20261228T182035399Z-76601-inyggb`) and six SQLite oracle assertions (`20261228T182035410Z-76600-kcxllt`).
