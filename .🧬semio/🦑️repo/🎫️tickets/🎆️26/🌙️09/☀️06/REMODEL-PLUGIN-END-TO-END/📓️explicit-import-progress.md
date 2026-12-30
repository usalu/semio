# Explicit archive import progress

The observed 622-second explicit import is distinct from mounted-folder reopening. Live `importDocumentArchiveOnce` creates a cancellable `documentTransfer` task before reading the picked file, forwards the native `copyAppDocumentArchive` progress, and removes the task in its existing `finally`. The Tasks window could display that task, but the normal shell did not reveal it while the old document stayed visible. The pinned 8fee import similarly creates the task and forwards `loadAppDocumentArchive` status at lines 185–208; its task remains hidden unless Tasks is opened.

Live now identifies explicit archive-import tasks and presents their existing owner in the shell, including cancellation through the same AbortController. File transfer can report its bounded progress; native replay is indeterminate with its observed completed work units, because the total can grow. Late callbacks after abort are ignored and finishing removes the notice. This does not shorten replay or establish a performance pass.

The isolated React component tests passed 2/2 with one Vitest worker, covering transfer, moving replay, the original task abort, removal, unrelated task isolation and German cancellation text. This is not a full application typecheck, an end-to-end import, or a browser test. The pinned renderer was not changed; a pinned implementation must expose its existing task owner through the same visible surface and preserve its own `loadAppDocumentArchive` callback and cleanup.

## Pinned in-memory overlay

`📜️pinned-import-progress-overlay.mjs` exports `sourceOverlay(copyRoot)` and `importProgressPlugin(sources)`. A Vite configuration may add `importProgressPlugin(await sourceOverlay(copy))` to its pre-transform plugins; its four exact source modules are disjoint from the mounted-opening overlay. Before and after hashes are enforced, as are unchanged input at transform time and all four modules being loaded. No pinned file is written.

The overlay exposes the already-owned Tasks entry, keeps the old document visible, and uses the existing task abort and cleanup. Transfer reports its actual byte progress; native `loadAppDocumentArchive` replay reports completed work with an indeterminate bar rather than treating the changing total as final. It ignores late progress after abort. Its dedicated child subscribes to task updates so progress does not rerender the shell.

`🧪️pinned-import-progress-overlay.test.ts` passed two tests and 15 assertions, covering source hash mismatch, parsing all transformed modules, disjointness with the mounted overlay, actual status and cancellation wiring, and Vite transform/missing-module guards. This is not a browser run, a full TypeScript check, or an end-to-end import.
