# Packed browser-local reopen

`wfc-packed-local-reopen.ts` accepts a real published candidate directory, its exact SHA-256 receipt pin and `chromium` or `webkit`. It verifies the complete receipt and file digests through `readSitePromotionCandidateV1`, the five WFC routes, recovery files and the declared current-generation budget. It opens the actual Grid2D route without an `example` query in a fresh browser context, requires the visible browser `saved` state, exports a baseline via the actual public JSON export, creates a new tile through the public command form, exports the resulting authored snapshot and waits for `saved`. It reloads the same URL in the same context and requires the complete JSON snapshot to equal the edited snapshot with that unique tile. An uncaught page error, missing browser storage, refusal, missing edit or lost/changed content fails the probe. This tests browser-local same-profile reopening; it does not claim cold offline page navigation, multi-user sync or cross-engine shared storage.

Commands, after the canonical package and pin are available:

```text
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-packed-local-reopen.ts' <candidate-directory> <receipt-sha256> chromium
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-packed-local-reopen.ts' <candidate-directory> <receipt-sha256> webkit
```

`packed-local-reopen.json` supplies neutral positive and negative snapshot cases. The AJV and witness test passed alongside the acceptance verdict test, 2/2 with 22 assertions (`20261227T072948041Z-2247-al5q84`); SQLite JSON independently reproduced all five expected results (`20261227T073039158Z-5263-fg3q5a`). The runner resolved its imports and refused a missing candidate (`20261227T072948041Z-2248-u14at4`). No browser was launched against a synthetic or production substitute, and no WFC application result is claimed until the actual candidate runs.

The same packed journey now imports its original exported Grid2D JSON through the user-facing Import Grid file chooser after confirming the edit survived a reload. It requires the complete imported snapshot to appear, waits for the saved indicator, and checks the same content after a second hard reload. This probes typed whole-document import persistence through the real browser library. The latest candidate is still pending.
