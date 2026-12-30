# Archive picker owner

Import Document captured a focused editor before opening the native file chooser, then resolved the focused editor again after selection. A focus switch while the chooser was open could start a transfer for a different editor. The mounted production buildScopeState and real DOM file-input regression reproduced a transfer for editor B after opening from editor A.

Import is now bound to the initiating editor instance, handle and host session. If any differs after selection, the shell reports the existing localized import-cancelled notice and starts no transfer or supersede check. It checks again after the supersede gate, so a change while that gate is pending also cancels without starting a transfer. The initiating and target state are checked at the handoff; no new abort or retirement action is issued.

The neutral fixture covers unchanged focus, another editor, another instance of the same editor, a changed host session, and a focus change during a held supersede gate. The same-owner case reaches the original editor transfer; the test uses a stub without archive-copy support and does not claim a complete archive import. Ticket archive-picker-owner.vitest.ts via repo tools exec --light vitest passed 9 tests across this mounted suite and adjacent kept-open suite. No release site or native build was run.
