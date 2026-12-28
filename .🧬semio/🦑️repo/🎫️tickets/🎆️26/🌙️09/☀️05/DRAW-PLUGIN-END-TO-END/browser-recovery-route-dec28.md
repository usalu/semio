# Browser recovery report route

`ShellHost/⚡️host-effects/🛟️document-recovery/🟦️.ts:6` constructs the `/semio-backbone/failed` endpoint and posts it through the recovery fetch port. `static-site/🛰️routes/🟦️.ts:157–162` implements the report as a 204 response, but lines 342–344 only install backbone handling when `site.documentStorage !== application`; lines 350–353 forward an unmatched URL to network. Draw uses application storage, so this report reaches the static server and returns 501. The original archive merge refusal precedes this secondary reporting failure.

Focused existing route coverage is in `static-site/🧪️tests/🌐️browser/🟦️.ts` and `site/🧪️tests/🟦️.ts:865–873`. No source was changed in this investigation.

The document-event owner now selects recovery only for non-browser folder bindings using the store-owned `isBrowserFolderPathV1` predicate. Browser-only failures and cancellations follow the existing local failure handling without a folder HTTP report or reload; genuine folder reports remain unchanged. Two focused tests pass with five assertions, including mixed browser/real folders and distinct failure/cancellation requests; an independent SQLite query confirms mixed-binding selection. The authored Draw linker passes 2,435 modules. A refreshed build remains pending the primary archive fix.
