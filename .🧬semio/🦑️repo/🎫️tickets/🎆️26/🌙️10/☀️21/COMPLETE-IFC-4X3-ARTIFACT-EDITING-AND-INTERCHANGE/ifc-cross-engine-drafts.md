# IFC draft storage and browser verification

The browser first asks IndexedDB to store the original Blob alongside the acknowledged IFC commands. When the browser rejects Blob persistence, the same draft store writes bounded ArrayBuffer chunks and recreates the original Blob and MIME type on load. The fallback writes in one transaction. Cancellation before the replacement keeps the last committed draft.

- Chromium passed the storage fallback, cancellation, limits and existing draft cases with 23 assertions in `20261227T080832205Z-85374-7x6bsr`.
- Playwright WebKit reproduced a Blob preparation refusal while saving the edited IFCZIP (`20261227T080531819Z-68293-ojnpdl)). It passed the exact same preview, edit, draft restore and IFCZIP extraction round trip on the installed r51 Pages files (`20261227T081358573Z-97848-uf2ij0`).
- Chromium passed the independent round trip (`20261227T080355466Z-61004-287wdd`). Playwright Firefox 157.0 exits before loading a page because it cannot find its profile folder on this host. Both default and explicitly created profiles failed, including the default browser-cache Node launcher (`20261227T081124461Z-91267-wvxulw`). Firefox compatibility remains unverified.

An intermediate workspace revision contained the authoring binder without its corresponding form. The exact markup comparison found no other differences from the previously tested HTML (`20261227T081022262Z-90310-12ql3g`). The restored source now checks its declared controls at build time, and the startup binder reports an exact missing ID if a mismatched bundle is served. The markup regression and the frozen Chromium suite passed in `20261227T081125057Z-91277-uvoh98`.
