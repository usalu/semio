# WFC static-local persistence preflight

The older `c8a4…` candidate reached the shell in Chromium and WebKit without any save-state element; its tests did not reach reopen, import or writer takeover. Current source uses `staticLocalStorage` to select the browser document library and `/@browser` data directory. The native browser-site pipeline calls the local distribution owner, which reads the selected contribution's site declaration and routes its environment into the Vite build. This supersedes the older `browserDocuments` flag in the retained audit. It is source evidence, not proof of a packaged shell.

The exhaustive site routing table had not been updated for WFC's new URL, card and inline-drawing fields or optional editor glyph. Consequently `siteShellEnvironmentV1` rejected the actual WFC declaration before the site build. The [actual-declaration fixture](wfc-shell-persistence-route-check.ts) was red on `url`, then passed with independent Ajv validation and the expected browser-storage defines. The routing table now names the owners of those fields.

The complete shell-environment suite also identified 11 other editable static sites lacking an explicit storage choice. Their existing declarations had no release-assets mode, so each now explicitly selects the browser-local storage contract. The [neutral case list](static-site-storage-cases.json) and [fixture](static-site-storage-check.ts) were red, then validated all 11 declarations against Ajv and checked their shell defines. The shell owner suite passed 4/4 (`20261229T125205272Z-28398-xjpfap`).

The five-editor saved/reopen matrix and Grid2D import and two-tab takeover remain unverified on a freshly produced receipt. No browser, resource-heavy build or Pages write was run in this work.
