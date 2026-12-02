# System clipboard interop in the framework shell

## Design (domain-neutral, TS only, no wasm rebuild)
All logic is in `🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` (renderer engine):
- Copy/cut: when the guest's `clipboardWrite` effect (or the workspace clipboard subscription) retains the fragment, `writeSystemClipboardText` writes its text lane (`dslText`, TSV for xlsx) with `navigator.clipboard.writeText`. Best effort, a refused write keeps the retained copy working. Hooked in `⚡️host-effects` and `🚀️program-dispatch`. Progress/cancel are untouched (the write is after the fragment exists, fire and forget).
- Paste shortcut: `handleAppKeydown` no longer `preventDefault`s a paste chord; `armSystemPaste(document, ...)` lets the browser raise its DOM `paste` event, reads `clipboardData.getData("text/plain")` (no permission prompt) and dispatches `paste` with `args.systemText`. If no event arrives within 250 ms it dispatches without text. `workspacePasteKeybinding` now routes every paste (also with no retained copy).
- Command palette / action invocation: `runShellInput` reads `navigator.clipboard.readText()` only when the `clipboard-read` permission is already granted (never prompts), otherwise the retained fragment is used.
- Routing (`routePasteFragment`, applied in `pasteActionWithRetainedFragment`): an explicit `args.fragment` wins; system text equal to the retained text lane (CRLF and one trailing newline normalised) uses the retained native packet (formulas kept); different text becomes an external fragment `{schema "text.plain", mediaType {text, document}, dslText}` which the xlsx `decode` parses as TSV with typed-entry inference. `systemText` is stripped before the guest sees the args.

## Deviation
Copy sets the clipboard through the async API after the fragment settles, not synchronously inside the DOM `copy`/`cut` event: the fragment is produced asynchronously by the guest, so `clipboardData.setData` inside the event would have nothing to write. The keydown handler still owns copy/cut chords (it dispatches the action); `writeText` runs within the transient user activation. A native browser-menu Copy is not intercepted.

## Tests
- TS unit tests in `🧪️tests/🪪️window-action-panel/🟦️.ts` (3 new + the paste keybinding test adjusted): routing retained vs external (CRLF, empty, absent), injection and stripping of `systemText`, arming with a DOM paste event and the timeout fallback. `repo test-file`: 26 passed.
- `repo typecheck` of the helper: passed.
- e2e `e2e-clipboard.ts` needed no change: it already writes real clipboard content (`navigator.clipboard.writeText` with granted permissions) and presses the real paste shortcut. Result en: `tsv:plain-text-pastes-verbatim` PASS, `tsv:saved-file-oracle` PASS (openpyxl: J1=alpha, K1=1 numeric, K2==1+2 cached 3), the retained copy/paste (`paste:*`) and cut/undo checks still PASS; 29/30, the one failure is the known flaky `picks:drag-extends-rectangle` (selection one row off), unrelated.
