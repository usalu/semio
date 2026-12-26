# Static persistence settlement

The static route transaction now waits for both its body and IndexedDB transaction completion, rejects request and body errors, and tolerates a transaction already aborted when a body fails. Concurrent reservations remain serialized by IndexedDB and newer epochs supersede earlier ones.

The live static-site route is a separate implementation from the ticket site. Its Chromium regression failed before the fix with an unhandled InvalidStateError after an injected read failure aborted the transaction, then passed after the fix. Its full browser suite passed: 7 tests, including reload and stale-tab coverage. The ticket-site browser regression also passed, including concurrent reservations and an injected failure. Both used the repo tool registry and Google Chrome.

Browser-folder saves use folderRequest and sharedBrowserFolderV1 with semio-browser-documents IndexedDB, rather than either static route for browser folder paths. The folder poll uses that same owner to load archives. This is a source trace, not an end-to-end Flow reload proof.

Blob digest and canonical archive validation were outside this settlement change.
