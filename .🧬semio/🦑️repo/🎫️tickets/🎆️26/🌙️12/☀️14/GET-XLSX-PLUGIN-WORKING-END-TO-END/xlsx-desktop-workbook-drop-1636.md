# Desktop workbook drop release check

The existing receipt-pinned desktop lifecycle in [site-publisher-1224/journey.ts](site-publisher-1224/journey.ts) now drops an XLSX file into the active grid in real browser DOM events. It checks that the shell intercepts drag-over and drop, that the workbook opens with the correct cells and that the browser export preserves them through the existing openpyxl oracle. The touch journey keeps its existing picker path. The browser check uses a synthetic DataTransfer and does not model OS file-system permissions.

[The neutral fixture](site-publisher-1224/desktop-drop-case.json) is shared by the browser test and the independent workbook check. The TypeScript parsed through Bun, and openpyxl verified the generated 2,065-byte input workbook in run `20261229T163812330Z-52521-6u560q`. The two localized desktop browser executions await a verified site candidate. The earlier UV launcher was cancelled while waiting, and the oracle passed using the workspace's existing Python environment.

If the normal Open with dialog appears because multiple editors claim the extension, the test accepts the preselected editor through its localized accessible button, then waits for the dropped workbook.
