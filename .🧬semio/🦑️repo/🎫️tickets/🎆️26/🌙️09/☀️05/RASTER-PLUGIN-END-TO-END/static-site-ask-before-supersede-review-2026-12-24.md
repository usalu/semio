# Review of `static-site-ask-before-supersede-on-l2n.patch` (`74d27d16…`), raster-colour, by reading

**Verdict: IN WITH ONE REQUIRED CHANGE.** Dry run on l2n is clean; nothing compiled or run.

## Required: choosing an example replaces the document without asking
`set-active-example` (raster) returns `Effect::LoadDocument` with `empty_document_spr` (`🧰️scene-helpers/🦀️.rs:21-24`): the open drawing and its history are replaced. It is reached by the example selector in the navbar, the brand panel's default-example button and the agent's `setExample`; all go through `dispatchActiveExample` / `buildActiveExampleAction` (`🔎️command-bar/🔶️scope/🟦️.tsx:52`, `🪞️agent-shell-state/🪝️port/🟦️.ts:69`), none through the gate. Undo may bring the old document back within the session; after a reload it is gone, which is the case the question is for. Ask the gate there (not in `applyLoadDocumentEffect`, which also serves loads the person already agreed to).

## 1. Other ways past
- Drag and drop: goes through `openNaturalFile`, which asks. Paste: adds layers. Open file / Import Document / new document of the same program: ask.
- `openKeptFile` (`🔶️scope/🟦️.tsx:477`) and `openDocument` (links) do not ask. Whether the static site offers either was not established.
- `spawnProgram` asks only when the current session is the same program; from another focused program it does not.
- Second tab or window: nothing is shared between gates. Whether a second tab changes what a reload of the first brings back was not established.
- Reload while the question or the save is open: nothing has been replaced yet. The save counts as done once the file is handed to the browser; a cancelled browser save dialog cannot be seen.
- After a reload: the question depends on `editCount` of the history projection, which is empty until the program's history has been read. If a restored document's history is not read at boot, nothing is asked. **Check in the browser: draw, reload, pick an example or open a file: it must ask.**

## 2. After Cancel
Unchanged. Each gate is before the first change (before `beginDocumentTransferV1`, `settleProgramRetirements`, `createApp`); a running import goes on. A second request while the question is open is refused.

## 3. The saved file
The patch uses the existing Export Document archive and adds nothing to it; Import Document reads the same pair. Layers, masks and images travel in the document. A failed export keeps the question open and says so. Not established: whether a document near the image budget still exports under the 80 MiB archive limit once its history holds the same pixels; if not, "Save and continue" fails visibly and only "without saving" or "cancel" remain.
"Save and continue" during an import saves the document without the pending photo, and the switch then drops it.

## 4. Nothing to lose
Empty document and unchanged Demo: `editCount` 0, no question. It does ask again after a successful save or right after opening an archive (history has edits). An untouched document with an import still running is replaced without a question, and the import is lost.

## 5. Outside the static site
No change in behaviour: `document()` answers `null`, the dialog renders nothing. The only difference is one extra `await`.

## 6. Types
By reading, `tsc` accepts it: `Promise<boolean>` where `() => Promise<void>` is declared, `label` is `string`, the used helpers and `useId`/`useSyncExternalStore` are imported or exported. Not run.
