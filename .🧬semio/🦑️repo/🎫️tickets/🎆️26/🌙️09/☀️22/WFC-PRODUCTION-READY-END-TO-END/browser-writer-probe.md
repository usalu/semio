# Browser writer and IndexedDB probe

`browser-writer-probe-entry.ts` bundles the actual IndexedDB record store, BrowserStore, browser tab/Web Locks authority, and browser document writer. `browser-writer-probe.ts` serves that small entry over loopback and drives two isolated pages in the same browser context. Each run uses a fresh database.

Chromium run `20261227T061700663Z-23137-zd8do7` and WebKit run `20261227T061713677Z-24127-hz2zyg` passed. In both, the first writer acquired epoch 1, the other page was a viewer, release allowed the second editor epoch 2, the stale epoch 1 write returned `follower`, and the epoch 2 write appeared in the first page at revision 2. A separate natural keep using the real IndexedDB store retained the requested name, schema and bytes and released its writer. Its small library adapter delegates rename, remove and purge to the real store.

The probe does not mount ShellHost, render WFC, or prove full UI/startup/multi-device behavior. No production files were changed for this probe. Run with `repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/browser-writer-probe.ts'` and append `webkit` for WebKit.

The browser probe also exercised a pre-attachment startup claim on a fresh document. It wrote the first checkpoint at epoch 1, simulated refused attachment, confirmed that the startup tab released its claim, and observed epoch 2 in the second tab. The actual browser primitives passed in Chromium `20261227T074712459Z-68557-mpc3j5` and WebKit `20261227T074712459Z-68558-r13qv6`. The neutral ownership cases passed seven total writer tests and the independent SQLite evaluation matched all four rollback outcomes.
