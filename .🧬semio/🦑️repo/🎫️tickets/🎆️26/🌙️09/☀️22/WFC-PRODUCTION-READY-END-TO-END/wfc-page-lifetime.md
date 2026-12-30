# WFC page lifetime

WFC uses the shared `onDocumentExit` helper, preserving the editor while a page enters the back-forward cache. A single abort controls page exit and HMR, including an exit before the asynchronous mount completes; boot errors clean up the exit listener.

The existing neutral pagehide fixture passed five assertions. A focused Bun import of the actual WFC entry with a delayed mocked boot verified persisted pagehide and one disposal after final exit during boot. Bun did not exercise the Vite HMR API. No native build was started.
