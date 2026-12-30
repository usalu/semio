# Local room ledger authority

A managed Firefox run of the previous build reproduced two different room widths at the same revision after concurrent edits on two tabs. Both views treated their localStorage snapshot as saved. Serializing JavaScript callbacks with Web Locks did not ensure the second document read the first document’s latest snapshot. [Reproduction and browser checks](UI.md)

The studio now reads the current checkpoint and revision, checks the expected revision, and appends the event inside one IndexedDB readwrite transaction. The database is `semio-acoustic-room`, the store is `ledger`, and the saved record still follows the room journal schema. Overlapping readwrite transactions on that store are serialized by IndexedDB. A broadcast prompts peers to refresh from the ledger. The broadcast carries only the revision. An older asynchronous refresh cannot overwrite the latest accepted snapshot. When persistent storage is unavailable, the room remains editable in memory and shows its unsaved status. [IndexedDB transaction scheduling](https://www.w3.org/TR/IndexedDB/#transaction-scheduling)

The development build now starts a fresh IndexedDB ledger in browser profiles that used the earlier localStorage journal. Existing portable room JSON still imports. No older browser storage keys are deleted.

The Firefox executable initially failed before loading the page. A dedicated, empty browser app-data home isolated the managed browser from the macOS-protected Firefox profile directory. This scoped setting affected only the test child process. The upstream launch failure is described by Playwright and Mozilla. [Playwright issue 42768](https://github.com/microsoft/playwright/issues/42768) [Mozilla bug 2062988](https://bugzilla.mozilla.org/show_bug.cgi?id=2062988)

Scoped cleanup of the synthetic Firefox profile was denied for .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN/🗑️generated/ff (EACCES).
